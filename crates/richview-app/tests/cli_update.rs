//! CLI entry points for unattended commands and installations managed outside RichView.
use std::process::Command;

#[test]
fn redirected_version_is_offline_and_update_explains_package_manager_installs() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_richview"))
            .args(args)
            .env_remove("CI")
            .env_remove("RICHVIEW_NO_UPDATE_CHECK")
            .env("XDG_STATE_HOME", &state)
            .env("RICHVIEW_UPDATE_TEST_MANIFEST", "invalid")
            .output()
            .unwrap()
    };
    let version = run(&["--version"]);
    assert!(version.status.success());
    assert!(version.stderr.is_empty());
    assert!(
        String::from_utf8_lossy(&version.stdout)
            .starts_with(&format!("richview {} ", env!("CARGO_PKG_VERSION")))
    );
    for args in [
        vec!["update"],
        vec!["update", "--auto", "on"],
        vec!["update", "--rollback"],
    ] {
        let output = run(&args);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("package manager"));
    }
    assert!(!state.exists());
}
