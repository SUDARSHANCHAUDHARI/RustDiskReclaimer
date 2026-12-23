use std::io;
use std::path::PathBuf;

use clap::Parser;

use diskreclaimer::{purge, scan_and_report, ABOUT, DIM, W};

/// DiskReclaimer: find (and optionally purge) regenerable build dirs.
#[derive(Parser)]
#[command(
    name = "diskreclaimer",
    version,
    about = "DiskReclaimer \u{2014} purge regenerable build dirs"
)]
struct Args {
    /// Folder to scan
    #[arg(long, default_value_os_t = default_root())]
    root: PathBuf,
    /// Delete the found dirs (asks for 'yes' unless --yes)
    #[arg(long)]
    purge: bool,
    /// Skip the purge confirmation prompt
    #[arg(long)]
    yes: bool,
    /// How many of the largest dirs to list
    #[arg(long, default_value_t = 20)]
    top: usize,
    /// Show author info and exit
    #[arg(long)]
    about: bool,
}

fn default_root() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    home.join("SUDARSHAN_CODE").join("sudarshan_repos")
}

fn main() {
    // Restore the default SIGPIPE action so `diskreclaimer | head` exits quietly
    // instead of panicking on a closed stdout.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
    let a = Args::parse();
    if a.about {
        println!("{ABOUT}");
        return;
    }
    if !a.root.is_dir() {
        eprintln!(
            "error: --root {} is not a readable directory",
            a.root.display()
        );
        std::process::exit(2);
    }
    let sized = scan_and_report(&a.root, a.top);
    if !a.purge {
        println!("\n  {DIM}Dry-run. Re-run with --purge to delete (all regenerable).{W}\n");
        return;
    }
    purge(&sized, a.yes, &mut io::stdin().lock());
}
