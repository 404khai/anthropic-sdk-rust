// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The files of profiles and credentials on Unix: their modes, and how they are replaced.

use std::{fs, io::ErrorKind};

use anthropic::{Client, transport::mock::MockHttpClient};

use crate::profiles::fixtures::*;

#[test]
fn a_profile_that_others_can_write_is_refused() {
    let files = Files::new();
    let path = files.write("configs/p.json", r#"{"authentication": {}}"#);
    for mode in [0o664, 0o646] {
        set_mode(&path, mode);
        let error = files.dir().load("p").expect_err("open to others");
        assert_eq!(error.kind(), ErrorKind::PermissionDenied);
        let fix = format!("`chmod go-w {}`", path.display());
        assert!(error.to_string().contains(&fix), "{error}");
    }
    set_mode(&path, 0o755);
    let error = files.dir().load("p").expect_err("no type");
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}

#[test]
fn the_mode_of_a_profile_behind_a_link_is_checked() {
    let files = Files::new();
    let target = files.write("target", r#"{"authentication": {"type": "user_oauth"}}"#);
    let link = files.write("configs/p.json", "");
    fs::remove_file(&link).expect("removed");
    std::os::unix::fs::symlink(&target, &link).expect("a link");
    files.dir().load("p").expect("a profile");
    set_mode(&target, 0o666);
    let error = files.dir().load("p").expect_err("open to others");
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
}

#[test]
fn an_active_profile_that_others_can_choose_is_refused() {
    let files = Files::new();
    let path = files.write("active_config", "p");
    assert_eq!(files.dir().active_profile().expect("a name"), "p");
    set_mode(&path, 0o664);
    let error = files.dir().active_profile().expect_err("open to others");
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
}

#[test]
fn a_directory_is_not_a_profile() {
    let files = Files::new();
    fs::create_dir_all(files.path().join("configs/p.json")).expect("a directory");
    let error = files.dir().load("p").expect_err("not a file");
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}

#[tokio::test]
async fn a_socket_is_not_replaced() {
    use std::os::unix::fs::FileTypeExt as _;

    let files = Files::new();
    let path = files.path().join("socket");
    let _socket = std::os::unix::net::UnixListener::bind(&path).expect("a socket");
    let mock = MockHttpClient::new();
    issue(&mock, "issued");
    mock.push_json(200, "{}");
    let workload = workload().credentials_path(&path);
    ask(&build(Client::builder().credentials(workload), &mock))
        .await
        .expect("an answer");
    assert!(fs::metadata(&path).expect("it").file_type().is_socket());
}

#[cfg(target_os = "linux")]
mod mounts {
    use std::{
        path::{Path, PathBuf},
        process::Command,
    };

    use super::*;
    use crate::common::child::Child;

    /// Returns a child process with mounts of its own, or `None` where the system allows none.
    fn child_with_mounts() -> Option<Child> {
        const UNSHARE: [&str; 4] = ["unshare", "--user", "--map-root-user", "--mount"];
        let mut unshare = Command::new(UNSHARE[0]);
        let allowed = unshare.args(&UNSHARE[1..]).arg("true").status();
        if allowed.is_ok_and(|status| status.success()) {
            return Some(Child::new().through(&UNSHARE));
        }
        eprintln!("skipped: this system does not allow mounts");
        None
    }

    /// Mounts `file` on another, as into a container, and returns the path of that one.
    fn mounted(file: &Path, access: &str) -> PathBuf {
        let target = file.with_extension("mounted");
        fs::write(&target, "").expect("a file");
        let mount = Command::new("mount")
            .args(["--bind", "-o", access])
            .args([file, &target])
            .status();
        assert!(mount.expect("mount").success());
        target
    }

    #[test]
    fn a_private_mounted_file_is_written_in_place() {
        let Some(child) = child_with_mounts() else {
            return;
        };
        child.run(async || {
            let files = Files::new();
            let file = files.write("cache.json", "{}");
            let mounted = mounted(&file, "rw");
            for (mode, token, saved) in [
                (0o644, "first", None),
                (0o600, "a-long-token", Some("a-long-token")),
                (0o600, "t", Some("t")),
            ] {
                set_mode(&file, mode);
                let mock = MockHttpClient::new();
                issue(&mock, token);
                mock.push_json(200, "{}");
                let workload = workload().workspace_id(token).credentials_path(&mounted);
                ask(&build(Client::builder().credentials(workload), &mock))
                    .await
                    .expect("an answer");
                let stored = Tokens::load(&file).ok().map(|it| it.access_token);
                assert_eq!(stored.as_deref(), saved);
            }
        });
    }

    #[test]
    fn a_mounted_login_is_refreshed_if_the_mount_is_writable() {
        let Some(child) = child_with_mounts() else {
            return;
        };
        child.run(async || {
            for (access, is_writable) in [("ro", false), ("rw", true)] {
                let files = Files::new();
                let file = files.path().join("login.json");
                expired_login().save(&file).expect("saved");
                let login = login_profile(mounted(&file, access));
                let mock = MockHttpClient::new();
                issue(&mock, "renewed");
                mock.push_json(200, "{}");
                let client = build(Client::builder().profile_config(login), &mock);
                assert_eq!(ask(&client).await.is_ok(), is_writable);
                assert_eq!(mock.requests().is_empty(), !is_writable);
                let saved = fs::read_to_string(&file).expect("a login");
                assert_eq!(saved.contains("renewed"), is_writable);
            }
        });
    }

    #[test]
    fn a_login_on_a_full_disk_is_not_refreshed() {
        let Some(child) = child_with_mounts() else {
            return;
        };
        child.run(async || {
            let files = Files::new();
            let mount = Command::new("mount")
                .args(["-t", "tmpfs", "-o", "size=64k", "tmpfs"])
                .arg(files.path())
                .status();
            assert!(mount.expect("mount").success());
            let file = files.path().join("login.json");
            expired_login().save(&file).expect("saved");
            fs::write(files.path().join("rest"), [0; 1 << 16]).expect_err("a full disk");
            let mock = MockHttpClient::new();
            issue(&mock, "renewed");
            let client = build(Client::builder().profile_config(login_profile(file)), &mock);
            ask(&client).await.expect_err("no room for a renewed login");
            assert!(mock.requests().is_empty());
        });
    }

    #[test]
    fn a_mounted_login_survives_a_failed_write() {
        let Some(child) = child_with_mounts() else {
            return;
        };
        child.run(async || {
            let (disk, files) = (Files::new(), Files::new());
            let mount = Command::new("mount")
                .args(["-t", "tmpfs", "-o", "size=64k", "tmpfs"])
                .arg(disk.path())
                .status();
            assert!(mount.expect("mount").success());
            let (file, rest) = (disk.path().join("login.json"), disk.path().join("rest"));
            expired_login().save(&file).expect("saved");
            let before = fs::read(&file).expect("a login");
            let target = files.write("login.json", "");
            let mount = Command::new("mount")
                .arg("--bind")
                .args([&file, &target])
                .status();
            assert!(mount.expect("mount").success());
            fs::write(&rest, [0; 1 << 16]).expect_err("a full disk");

            let mock = MockHttpClient::new();
            let token = "t".repeat(6000);
            issue(&mock, &token);
            mock.push_json(200, "{}");
            let login = Client::builder().profile_config(login_profile(target));
            let client = build(login, &mock);
            ask(&client).await.expect_err("no room for a longer login");
            assert_eq!(fs::read(&file).expect("a login"), before);

            fs::remove_file(rest).expect("removed");
            ask(&client).await.expect("the save is retried");
            let saved = fs::read_to_string(&file).expect("a login");
            assert!(saved.contains(&token));
            assert_eq!(mock.requests().len(), 2, "one refresh");
        });
    }
}
