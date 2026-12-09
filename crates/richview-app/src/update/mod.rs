//! Daily release notices and verified updates for the native installer's layout.
mod install;
mod manifest;
mod package;

use crate::output::{errln, outln};
use clap::{Args, ValueEnum};
use fs2::FileExt;
use install::Install;
use manifest::{Release, Source};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{
    cmp::Ordering,
    collections::BTreeSet,
    fs::{self, File},
    io::{self, IsTerminal},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

const TARGET: &str = if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
    "aarch64-apple-darwin"
} else if cfg!(all(
    target_os = "linux",
    target_arch = "x86_64",
    target_env = "gnu"
)) {
    "x86_64-unknown-linux-gnu"
} else if cfg!(all(windows, target_arch = "x86_64", target_env = "msvc")) {
    "x86_64-pc-windows-msvc"
} else {
    "unsupported"
};

#[derive(Clone, Copy, ValueEnum)]
enum Auto {
    On,
    Off,
}

#[derive(Args)]
pub(crate) struct Options {
    /// Restore the previous installation without downloading anything
    #[arg(long, conflicts_with_all = ["allow_downgrade", "auto"])]
    rollback: bool,
    /// Permit a manual update when the latest release is older than this installation
    #[arg(long, conflicts_with = "auto")]
    allow_downgrade: bool,
    /// Install updates silently during the daily check, or return to notifications
    #[arg(long, value_enum)]
    auto: Option<Auto>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct Cache {
    checked: Option<u64>,
    latest: Option<String>,
    auto: BTreeSet<PathBuf>,
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let tmp = tempfile::NamedTempFile::new_in(path.parent().ok_or("Missing state folder")?)?;
    serde_json::to_writer(&tmp, value)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}

impl Cache {
    fn open() -> Result<(Self, PathBuf, File)> {
        let path = crate::storage::xdg_dir("XDG_STATE_HOME", ".local/state", "LOCALAPPDATA")
            .ok_or("Set XDG_STATE_HOME or HOME for RichView update state")?
            .join("richview");
        fs::create_dir_all(&path)?;
        let lock = File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.join("update.lock"))?;
        lock.try_lock_exclusive()
            .map_err(|_| "Another RichView update check is running")?;
        let path = path.join("update.json");
        let cache = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => Cache::default(),
            Err(e) => return Err(e.into()),
        };
        Ok((cache, path, lock))
    }

    fn due(&self, now: u64) -> bool {
        self.checked
            .is_none_or(|last| now < last || now - last >= 86400)
    }
}

fn should_install(current: &Version, wanted: &Version, allow_downgrade: bool) -> Result<bool> {
    match wanted.cmp_precedence(current) {
        Ordering::Less if !allow_downgrade => Err(format!(
            "Refusing downgrade from {current} to {wanted}. Use --allow-downgrade to confirm."
        )
        .into()),
        Ordering::Equal => Ok(false),
        _ => Ok(true),
    }
}

async fn apply(
    root: PathBuf,
    source: &Source,
    release: &Release,
    allow_downgrade: bool,
) -> Result<bool> {
    let mut install = Install::open(root)?;
    // Read the version at the live path under the lock: another process may have upgraded it.
    if !should_install(
        &install::version(&install.root)?,
        &release.version,
        allow_downgrade,
    )? {
        return Ok(false);
    }
    let stage = install.stage()?;
    let download = tempfile::tempdir_in(stage.path().parent().ok_or("Missing backup parent")?)?;
    let archive = download.path().join("archive");
    source.download(release, &archive).await?;
    package::unpack(&archive, stage.path())?;
    if install::version(stage.path())? != release.version {
        return Err("Downloaded CLI version differs from the release manifest".into());
    }
    install.replace(stage)?;
    Ok(true)
}

pub(crate) async fn run(options: Options) -> Result<()> {
    let root = install::root()?;
    if let Some(auto) = options.auto {
        let (mut cache, path, _lock) = Cache::open()?;
        match auto {
            Auto::On => {
                cache.auto.insert(root);
            }
            Auto::Off => {
                cache.auto.remove(&root);
            }
        }
        write_json(&path, &cache)?;
        outln!(
            "Automatic updates {}",
            if matches!(auto, Auto::On) {
                "enabled"
            } else {
                "disabled"
            }
        );
    } else if options.rollback {
        Install::open(root)?.rollback()?;
        outln!("Restored the previous RichView installation");
    } else {
        let source = Source::new(std::env::var("RICHVIEW_UPDATE_TEST_MANIFEST").ok())?;
        let release = source.latest().await?;
        if apply(root, &source, &release, options.allow_downgrade).await? {
            outln!("Updated RichView to {}", release.version);
        } else {
            outln!("RichView {} is up to date", release.version);
        }
    }
    Ok(())
}

pub(crate) async fn daily() {
    if !io::stdout().is_terminal()
        || !io::stderr().is_terminal()
        || std::env::var_os("CI").is_some()
        || std::env::var("RICHVIEW_NO_UPDATE_CHECK").as_deref() == Ok("1")
    {
        return;
    }
    // A check can never change the normal command's exit status or break offline work.
    let _ = check().await;
}

async fn check() -> Result<()> {
    let (mut cache, path, lock) = Cache::open()?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    if !cache.due(now) {
        return Ok(());
    }
    cache.checked = Some(now);
    write_json(&path, &cache)?;
    let source = Source::new(None)?;
    let release = source.latest().await?;
    cache.latest = Some(release.version.to_string());
    write_json(&path, &cache)?;
    drop(lock);
    if release
        .version
        .cmp_precedence(&Version::parse(crate::VERSION)?)
        == Ordering::Greater
    {
        match install::root() {
            Ok(root) if cache.auto.contains(&root) => {
                let cli = root.join(package::CLI);
                if apply(root, &source, &release, false).await? {
                    // Start this command with the CLI that matches the newly installed worker.
                    let mut command = std::process::Command::new(cli);
                    command.args(std::env::args_os().skip(1));
                    #[cfg(unix)]
                    {
                        use std::os::unix::process::CommandExt;
                        return Err(command.exec().into());
                    }
                    #[cfg(not(unix))]
                    std::process::exit(command.status()?.code().unwrap_or(1));
                }
            }
            Ok(_) => errln!(
                "RichView {} available. Run `richview update` to install.",
                release.version
            ),
            Err(_) => errln!(
                "RichView {} available. {}",
                release.version,
                install::EXTERNAL
            ),
        }
    }
    Ok(())
}

#[cfg(test)]
mod policy_tests {
    use super::*;
    #[test]
    fn checks_once_per_day_even_after_an_offline_attempt() {
        let mut cache = Cache::default();
        assert!(cache.due(123));
        cache.checked = Some(123);
        assert!(!cache.due(123 + 86399));
        assert!(cache.due(123 + 86400));
        assert!(cache.due(100));
    }

    #[test]
    fn compares_semantic_precedence_and_requires_downgrade_permission() {
        let current = Version::parse("3.9.9").unwrap();
        let newer = Version::parse("3.10.0").unwrap();
        assert!(should_install(&current, &newer, false).unwrap());
        assert!(should_install(&newer, &current, false).is_err());
        assert!(should_install(&newer, &current, true).unwrap());
        assert!(!should_install(&current, &Version::parse("3.9.9+build").unwrap(), false).unwrap());
    }
}

#[cfg(test)]
mod tests;
