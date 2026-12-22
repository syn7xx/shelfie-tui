//! Regression test: the TUI must not keep spinning when its terminal goes away.
//!
//! When the controlling pty is closed (the terminal or session that spawned the
//! app died), crossterm's input poller can spin forever on the dead fd and burn
//! a full CPU core. The app installs a watchdog that notices the hang-up and
//! exits, and terminal cleanup on the way out must not turn that into an error.

#![cfg(unix)]

use std::os::fd::{FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_shelfie-tui"))
}

/// Allocate a pty pair. Returns `(master, slave)`.
fn open_pty() -> (OwnedFd, OwnedFd) {
    let mut master: libc::c_int = -1;
    let mut slave: libc::c_int = -1;
    let rc = unsafe {
        libc::openpty(
            &mut master,
            &mut slave,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    assert_eq!(rc, 0, "openpty failed: {}", std::io::Error::last_os_error());
    // openpty() leaves both ends inheritable; make sure the child does not
    // inherit the master side (that would keep the pty alive after we close
    // our copy and the hang-up would never happen).
    for fd in [master, slave] {
        let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
        assert!(flags >= 0);
        let rc = unsafe { libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) };
        assert_eq!(rc, 0);
    }
    unsafe { (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave)) }
}

#[test]
fn exits_when_pty_is_closed() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("shelfie.db");
    let (master, slave) = open_pty();

    let mut cmd = bin();
    cmd.args(["--db", db.to_str().unwrap()])
        .env("TERM", "xterm-256color")
        .env("HOME", dir.path())
        .stdin(Stdio::from(slave.try_clone().unwrap()))
        .stdout(Stdio::from(slave.try_clone().unwrap()))
        .stderr(Stdio::from(slave))
        .process_group(0);
    let mut child = cmd.spawn().expect("spawn shelfie-tui");
    // `Command` keeps its stdio handles alive until dropped; release the
    // slave side so closing the master actually hangs up the pty.
    drop(cmd);
    // Give the app time to enter its UI loop and render the first frame.
    std::thread::sleep(Duration::from_millis(1000));

    // Closing the master side hangs up the pty, like closing the terminal.
    drop(master);

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match child.try_wait().unwrap() {
            Some(status) => {
                assert!(
                    status.success(),
                    "app should exit cleanly on terminal hangup, got {status}"
                );
                break;
            }
            None if Instant::now() >= deadline => {
                let _ = child.kill();
                panic!("app kept running after its pty was closed");
            }
            None => std::thread::sleep(Duration::from_millis(50)),
        }
    }

    // The hang-up must be logged, and the log must stay writable (the dead
    // pty shouldn't be used for logging).
    let log_dir = dir.path().join("logs");
    let log = std::fs::read_dir(&log_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| std::fs::read_to_string(e.path()).unwrap())
        .collect::<String>();
    assert!(
        log.contains("input terminal was closed"),
        "hangup should be logged, log was: {log}"
    );
}
