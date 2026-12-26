use std::fs;
use std::process::{Command, Stdio};

use tempfile::tempdir;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_diskreclaimer"))
}

#[test]
fn missing_root_is_an_error() {
    let out = bin()
        .args(["--root", "/definitely/not/here"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("not a readable directory"));
}

#[test]
fn file_root_is_an_error() {
    let d = tempdir().unwrap();
    let f = d.path().join("file.txt");
    fs::write(&f, "x").unwrap();
    let out = bin().arg("--root").arg(&f).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn version_flag_prints_version() {
    let out = bin().arg("--version").output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn closed_stdout_does_not_panic() {
    let d = tempdir().unwrap();
    for i in 0..50 {
        fs::create_dir_all(d.path().join(format!("p{i}/node_modules"))).unwrap();
    }
    let mut child = bin()
        .arg("--root")
        .arg(d.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take()); // close the read end before the tool prints
    let out = child.wait_with_output().unwrap();
    assert!(!String::from_utf8_lossy(&out.stderr).contains("panicked"));
}

#[test]
fn purge_never_touches_symlink_targets() {
    let d = tempdir().unwrap();
    fs::create_dir_all(d.path().join("keep")).unwrap();
    fs::write(d.path().join("keep/precious.txt"), "k").unwrap();
    fs::create_dir_all(d.path().join("app/dist")).unwrap();
    fs::write(d.path().join("app/dist/o.js"), "o").unwrap();
    std::os::unix::fs::symlink(d.path().join("keep"), d.path().join("app/node_modules")).unwrap();
    let out = bin()
        .arg("--root")
        .arg(d.path())
        .args(["--purge", "--yes"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(!d.path().join("app/dist").exists());
    assert!(d.path().join("keep/precious.txt").exists());
    assert!(d.path().join("app/node_modules").symlink_metadata().is_ok());
}

#[test]
fn default_root_is_the_current_folder() {
    let d = tempdir().unwrap();
    fs::create_dir_all(d.path().join("app/node_modules")).unwrap();
    let out = bin().current_dir(d.path()).output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("app/node_modules"));
    assert!(d.path().join("app/node_modules").exists());
}
