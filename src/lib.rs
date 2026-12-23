//! DiskReclaimer core: find regenerable build/dependency folders, measure them in
//! parallel, and (only on explicit request) delete them.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::BufRead;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use rayon::prelude::*;

/// Folder names that can be rebuilt and are therefore safe to reclaim.
pub const TARGETS: [&str; 8] = [
    "node_modules",
    "build",
    ".gradle",
    "DerivedData",
    "Pods",
    ".next",
    "dist",
    ".dart_tool",
];

pub const ABOUT: &str = "\n  DiskReclaimer v1.0\n  Author:  Sudarshan Chaudhari\n  Company: SudarshanTechLabs\n  \u{a9} 2026 SudarshanTechLabs. All rights reserved.\n  sunny.sudarshan@gmail.com\n";

pub const W: &str = "\x1b[0m";
pub const B: &str = "\x1b[1m";
pub const DIM: &str = "\x1b[90m";
pub const G: &str = "\x1b[32m";
pub const Y: &str = "\x1b[33m";
pub const R: &str = "\x1b[31m";

fn is_target(name: &str) -> bool {
    TARGETS.contains(&name)
}

/// Find target folders under `root`, walking subfolders in parallel. A found folder is
/// recorded and not descended into. Symlinks are never followed or recorded.
pub fn find_targets(root: &Path) -> Vec<PathBuf> {
    let mut hits = walk(root);
    hits.sort();
    hits
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut hits = Vec::new();
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let Ok(ft) = entry.file_type() else { continue };
        if !ft.is_dir() {
            continue; // files and symlinks (ft.is_dir() is false for a symlink)
        }
        if is_target(&entry.file_name().to_string_lossy()) {
            hits.push(entry.path());
        } else {
            subdirs.push(entry.path());
        }
    }
    let nested: Vec<PathBuf> = subdirs.par_iter().flat_map(|d| walk(d)).collect();
    hits.extend(nested);
    hits
}

/// Disk usage of a folder in KB (allocated blocks, like `du -sk`), measured in parallel.
/// Hard-linked files are counted once.
pub fn dir_size_kb(path: &Path) -> u64 {
    let seen = Mutex::new(HashSet::new());
    size_bytes(path, &seen) / 1024
}

fn size_bytes(path: &Path, seen: &Mutex<HashSet<(u64, u64)>>) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    let mut total = meta.blocks() * 512;
    if meta.is_dir() {
        let Ok(entries) = fs::read_dir(path) else {
            return total;
        };
        let children: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        total += children
            .par_iter()
            .map(|c| size_bytes(c, seen))
            .sum::<u64>();
    } else if meta.nlink() > 1 {
        let first = seen
            .lock()
            .map(|mut s| s.insert((meta.dev(), meta.ino())))
            .unwrap_or(true);
        if !first {
            return 0;
        }
    }
    total
}

/// True if git tracks any file under `path` (a committed build/ or dist/ is not
/// regenerable). Fails closed: if git cannot run or exits non-zero, answer true so
/// nothing is deleted. Only a clear "not a git repository" counts as untracked.
/// Git runs hardened so a hostile `.git/config` in a scanned folder cannot run commands.
pub fn is_tracked(path: &Path) -> bool {
    let result = Command::new("git")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args([
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .arg("-C")
        .arg(path)
        .args(["ls-files", "--", "."])
        .output();
    tracked_from(result)
}

/// Decide "tracked" from the result of `git ls-files`. Anything unexpected is tracked.
pub fn tracked_from(result: std::io::Result<std::process::Output>) -> bool {
    match result {
        Ok(out) if out.status.success() => !String::from_utf8_lossy(&out.stdout).trim().is_empty(),
        Ok(out) => !String::from_utf8_lossy(&out.stderr).contains("not a git repository"),
        Err(_) => true,
    }
}

pub fn human(kb: u64) -> String {
    if kb >= 1024 * 1024 {
        format!("{:.1} GB", kb as f64 / 1024.0 / 1024.0)
    } else if kb >= 1024 {
        format!("{:.0} MB", kb as f64 / 1024.0)
    } else {
        format!("{kb} KB")
    }
}

/// Folder name -> (count, total KB).
pub fn by_type(sized: &[(PathBuf, u64)]) -> BTreeMap<String, (u64, u64)> {
    let mut map: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    for (p, kb) in sized {
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let e = map.entry(name).or_insert((0, 0));
        e.0 += 1;
        e.1 += kb;
    }
    map
}

/// Scan `root`, print the report, and return the sized folders (largest first).
pub fn scan_and_report(root: &Path, top: usize) -> Vec<(PathBuf, u64)> {
    let root_name = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    println!("\n{B}  DiskReclaimer \u{2014} scanning {root_name}\u{2026}{W}");
    let hits = find_targets(root);
    let mut sized: Vec<(PathBuf, u64)> = hits
        .par_iter()
        .map(|p| (p.clone(), dir_size_kb(p)))
        .collect();
    sized.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let total: u64 = sized.iter().map(|x| x.1).sum();

    println!(
        "  {B}{} dirs \u{b7} {} reclaimable{W}\n",
        hits.len(),
        human(total)
    );
    println!("  {B}By type{W}");
    let mut types: Vec<(String, (u64, u64))> = by_type(&sized).into_iter().collect();
    types.sort_by(|a, b| (b.1).1.cmp(&(a.1).1).then_with(|| a.0.cmp(&b.0)));
    for (name, (cnt, kb)) in types {
        println!("    {name:<14} {cnt:>4} dirs   {:>10}", human(kb));
    }
    println!("\n  {B}Largest{W}");
    for (p, kb) in sized.iter().take(top) {
        let rel = p.strip_prefix(root).unwrap_or(p).display();
        println!("    {:>10}  {DIM}{rel}{W}", human(*kb));
    }
    sized
}

/// Keep only folders with no git-tracked files; print a skip line for the others.
pub fn select_deletable(sized: &[(PathBuf, u64)]) -> Vec<(PathBuf, u64)> {
    let flags: Vec<bool> = sized.par_iter().map(|(p, _)| is_tracked(p)).collect();
    let mut doomed = Vec::new();
    for ((p, kb), tracked) in sized.iter().zip(flags) {
        if tracked {
            println!("    {Y}skip (git-tracked files): {}{W}", p.display());
        } else {
            doomed.push((p.clone(), *kb));
        }
    }
    doomed
}

/// Read one answer line; only the exact text `yes` (after trimming) confirms.
pub fn confirm(prompt: &str, input: &mut impl BufRead) -> bool {
    use std::io::Write;
    print!("{prompt}");
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    match input.read_line(&mut line) {
        Ok(_) => line.trim() == "yes",
        Err(_) => false,
    }
}

/// Delete the folders. Symlinks are refused. Returns (freed KB, error lines).
pub fn delete_dirs(doomed: &[(PathBuf, u64)]) -> (u64, Vec<String>) {
    let mut freed = 0;
    let mut errors = Vec::new();
    for (p, kb) in doomed {
        match fs::symlink_metadata(p) {
            Ok(m) if m.is_dir() => match fs::remove_dir_all(p) {
                Ok(()) => freed += kb,
                Err(e) => errors.push(format!("{}: {e}", p.display())),
            },
            Ok(_) => errors.push(format!("{}: not a real directory, skipped", p.display())),
            Err(e) => errors.push(format!("{}: {e}", p.display())),
        }
    }
    (freed, errors)
}

/// Full purge flow: skip tracked folders, ask for `yes` unless `assume_yes`, then delete.
pub fn purge(sized: &[(PathBuf, u64)], assume_yes: bool, input: &mut impl BufRead) {
    let doomed = select_deletable(sized);
    if !assume_yes {
        let total: u64 = doomed.iter().map(|x| x.1).sum();
        let prompt = format!(
            "\n  Delete {} dirs ({})? Type 'yes': ",
            doomed.len(),
            human(total)
        );
        if !confirm(&prompt, input) {
            println!("  Aborted \u{2014} nothing deleted.\n");
            return;
        }
    }
    println!("\n  Purging {} dirs\u{2026}", doomed.len());
    let (freed, errors) = delete_dirs(&doomed);
    for e in errors {
        println!("    {R}\u{2717} {e}{W}");
    }
    println!("  {G}Freed {}.{W}\n", human(freed));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use tempfile::tempdir;

    fn make(root: &Path, rel: &str, bytes: usize) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, vec![b'x'; bytes]).unwrap();
    }

    #[test]
    fn human_formats_units() {
        assert_eq!(human(512), "512 KB");
        assert_eq!(human(2048), "2 MB");
        assert_eq!(human(3 * 1024 * 1024), "3.0 GB");
    }

    #[test]
    fn finds_targets_without_descending_into_them() {
        let d = tempdir().unwrap();
        make(d.path(), "app/node_modules/pkg/node_modules/x.js", 10);
        make(d.path(), "app/src/main.rs", 10);
        make(d.path(), "other/dist/a.js", 10);
        let hits = find_targets(d.path());
        assert_eq!(
            hits,
            vec![
                d.path().join("app/node_modules"),
                d.path().join("other/dist")
            ]
        );
    }

    #[test]
    fn symlinked_dirs_are_not_targets() {
        let d = tempdir().unwrap();
        fs::create_dir_all(d.path().join("real")).unwrap();
        std::os::unix::fs::symlink(d.path().join("real"), d.path().join("node_modules")).unwrap();
        assert!(find_targets(d.path()).is_empty());
    }

    #[test]
    fn size_counts_file_contents() {
        let d = tempdir().unwrap();
        make(d.path(), "build/big.bin", 200 * 1024);
        assert!(dir_size_kb(&d.path().join("build")) >= 200);
    }

    #[test]
    fn groups_by_type() {
        let sized = vec![
            (PathBuf::from("/a/node_modules"), 10),
            (PathBuf::from("/b/node_modules"), 5),
            (PathBuf::from("/b/dist"), 1),
        ];
        let m = by_type(&sized);
        assert_eq!(m["node_modules"], (2, 15));
        assert_eq!(m["dist"], (1, 1));
    }

    #[test]
    fn confirm_needs_exact_yes() {
        assert!(confirm("", &mut Cursor::new("yes\n")));
        assert!(!confirm("", &mut Cursor::new("y\n")));
        assert!(!confirm("", &mut Cursor::new("")));
    }

    #[test]
    fn declined_purge_deletes_nothing() {
        let d = tempdir().unwrap();
        make(d.path(), "dist/a.js", 10);
        let sized = vec![(d.path().join("dist"), 1)];
        purge(&sized, false, &mut Cursor::new("no\n"));
        assert!(d.path().join("dist/a.js").exists());
    }

    #[test]
    fn confirmed_purge_deletes() {
        let d = tempdir().unwrap();
        make(d.path(), "dist/a.js", 10);
        let sized = vec![(d.path().join("dist"), 1)];
        purge(&sized, false, &mut Cursor::new("yes\n"));
        assert!(!d.path().join("dist").exists());
    }

    #[test]
    fn purge_skips_git_tracked_folders() {
        let d = tempdir().unwrap();
        make(d.path(), "dist/a.js", 10);
        let git = |args: &[&str]| {
            let o = Command::new("git")
                .arg("-C")
                .arg(d.path())
                .args(args)
                .output()
                .unwrap();
            assert!(
                o.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&o.stderr)
            );
        };
        git(&["init", "-q"]);
        git(&["add", "-f", "dist/a.js"]);
        let sized = vec![(d.path().join("dist"), 1)];
        assert!(is_tracked(&d.path().join("dist")));
        purge(&sized, true, &mut Cursor::new(""));
        assert!(d.path().join("dist/a.js").exists());
    }

    fn output(code: i32, stdout: &str, stderr: &str) -> std::io::Result<std::process::Output> {
        use std::os::unix::process::ExitStatusExt;
        Ok(std::process::Output {
            status: std::process::ExitStatus::from_raw(code << 8),
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
        })
    }

    #[test]
    fn git_check_fails_closed() {
        // spawn error
        assert!(tracked_from(Err(std::io::Error::from(
            std::io::ErrorKind::NotFound
        ))));
        // non-zero exit with empty stdout (e.g. broken repo) must count as tracked
        assert!(tracked_from(output(128, "", "fatal: bad object HEAD")));
        // clean success with no files is untracked; with files is tracked
        assert!(!tracked_from(output(0, "", "")));
        assert!(tracked_from(output(0, "dist/a.js\n", "")));
        // only a clear "not a git repository" is untracked
        assert!(!tracked_from(output(
            128,
            "",
            "fatal: not a git repository (or any parent)"
        )));
    }

    #[test]
    fn plain_folder_outside_git_is_untracked() {
        let d = tempdir().unwrap();
        make(d.path(), "dist/a.js", 10);
        // tempdirs live under no repository, so this exercises the real git call
        assert!(!is_tracked(&d.path().join("dist")));
    }

    #[test]
    fn delete_refuses_symlinks() {
        let d = tempdir().unwrap();
        make(d.path(), "real/keep.txt", 10);
        std::os::unix::fs::symlink(d.path().join("real"), d.path().join("link")).unwrap();
        let (freed, errors) = delete_dirs(&[(d.path().join("link"), 1)]);
        assert_eq!(freed, 0);
        assert_eq!(errors.len(), 1);
        assert!(d.path().join("real/keep.txt").exists());
    }
}
