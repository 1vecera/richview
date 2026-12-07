use super::{
    Result,
    package::{self, CLI},
    write_json,
};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tempfile::{Builder, TempDir};

pub(super) fn version(root: &Path) -> Result<semver::Version> {
    let output = Command::new(root.join(CLI))
        .arg("--version")
        .stdin(Stdio::null())
        .output()?;
    let text = std::str::from_utf8(&output.stdout)?;
    let reported = text
        .strip_prefix("richview ")
        .and_then(|s| s.split_ascii_whitespace().next())
        .ok_or("CLI did not report its version")?;
    if !output.status.success() {
        return Err("Cannot read the installed CLI version".into());
    }
    Ok(semver::Version::parse(reported)?)
}

pub(super) const EXTERNAL: &str = "Update this copy with its package manager or rebuild it from source. For the native installer, see https://richview.ai/docs/install.";

pub(super) fn root() -> Result<PathBuf> {
    let exe = std::env::current_exe()?.canonicalize()?;
    let root = exe.parent().and_then(Path::parent).ok_or(EXTERNAL)?;
    if root.join(CLI) != exe || !root.join(".richview-install").is_file() {
        return Err(EXTERNAL.into());
    }
    package::identity(root)?;
    Ok(root.to_owned())
}

#[derive(Default, Deserialize, Serialize)]
struct History {
    previous: Option<String>,
    pending: Option<Pending>,
}

#[derive(Deserialize, Serialize)]
struct Pending {
    slot: String,
    from: String,
    to: String,
}

pub(super) struct Install {
    pub root: PathBuf,
    storage: PathBuf,
    history: History,
    _lock: File,
}

impl Install {
    pub fn open(root: PathBuf) -> Result<Self> {
        let parent = root.parent().ok_or("Missing installation parent")?;
        let mut name = root
            .file_name()
            .ok_or("Missing installation name")?
            .to_owned();
        name.push(".richview-update");
        let storage = parent.join(name);
        if !storage.exists() {
            let new = tempfile::tempdir_in(parent)?;
            fs::write(new.path().join("owner"), b"richview-update-v1\n")?;
            if let Err(e) = fs::rename(new.path(), &storage)
                && !storage.exists()
            {
                return Err(e.into());
            }
        }
        if !fs::symlink_metadata(&storage)?.is_dir()
            || fs::read(storage.join("owner"))? != b"richview-update-v1\n"
        {
            return Err("Backup folder is not owned by the RichView updater".into());
        }
        let lock = File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(storage.join("lock"))?;
        lock.try_lock_exclusive()
            .map_err(|_| "Another RichView update is in progress")?;
        let history = match fs::read(storage.join("history.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => History::default(),
            Err(e) => return Err(e.into()),
        };
        let mut install = Self {
            root,
            storage,
            history,
            _lock: lock,
        };
        install.recover()?;
        Ok(install)
    }

    pub fn stage(&self) -> Result<TempDir> {
        Ok(Builder::new()
            .prefix("package-")
            .tempdir_in(&self.storage)?)
    }

    fn slot(&self, name: &str) -> Result<PathBuf> {
        if !name.starts_with("package-")
            || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        {
            return Err("Invalid update history".into());
        }
        Ok(self.storage.join(name))
    }

    fn save(&self) -> Result<()> {
        write_json(&self.storage.join("history.json"), &self.history)
    }

    // Once exchanged, the pending slot contains the exact old package even if the process
    // stopped before committing the history file. Keep the last good rollback until this point.
    fn recover(&mut self) -> Result<()> {
        let Some(pending) = &self.history.pending else {
            return Ok(());
        };
        let slot = self.slot(&pending.slot)?;
        #[cfg(windows)]
        recover_windows_move(&self.root, &slot)?;
        let current = package::identity(&self.root)?;
        let other = package::identity(&slot)?;
        let obsolete = if current == pending.to && other == pending.from {
            self.history
                .previous
                .replace(pending.slot.clone())
                .filter(|old| old != &pending.slot)
        } else if current == pending.from && other == pending.to {
            (self.history.previous.as_ref() != Some(&pending.slot)).then(|| pending.slot.clone())
        } else {
            return Err(
                "Update was interrupted. Inspect the installation and its backup before retrying"
                    .into(),
            );
        };
        self.history.pending = None;
        self.save()?;
        if let Some(old) = obsolete {
            let path = self.slot(&old)?;
            // Never remove a retained installation that someone has edited.
            if package::verify(&path).is_ok() {
                // An older Windows process may still hold this executable open.
                let _ = fs::remove_dir_all(path);
            }
        }
        Ok(())
    }

    pub fn replace(&mut self, stage: TempDir) -> Result<()> {
        self.prepare(stage.path())?;
        self.switch(&stage.keep())
    }

    fn prepare(&mut self, slot: &Path) -> Result<()> {
        let from = package::verify(&self.root)?;
        let to = package::verify(slot)?;
        let name = slot
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("Invalid package slot")?
            .to_owned();
        if self.slot(&name)? != slot {
            return Err("Invalid package slot".into());
        }
        self.history.pending = Some(Pending {
            slot: name,
            from,
            to,
        });
        self.save()
    }

    fn switch(&mut self, slot: &Path) -> Result<()> {
        exchange(&self.root, slot)?;
        self.recover()
    }

    pub fn rollback(&mut self) -> Result<()> {
        let name = self
            .history
            .previous
            .as_ref()
            .ok_or("No previous installation saved")?;
        let slot = self.slot(name)?;
        self.prepare(&slot)?;
        self.switch(&slot)
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn exchange(live: &Path, slot: &Path) -> Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let live = CString::new(live.as_os_str().as_bytes())?;
    let slot = CString::new(slot.as_os_str().as_bytes())?;
    // Both names are on the install filesystem. Readers see a complete old or new package.
    #[cfg(target_os = "macos")]
    let result = unsafe {
        libc::renameatx_np(
            libc::AT_FDCWD,
            live.as_ptr(),
            libc::AT_FDCWD,
            slot.as_ptr(),
            libc::RENAME_SWAP,
        )
    };
    #[cfg(target_os = "linux")]
    let result = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            live.as_ptr(),
            libc::AT_FDCWD,
            slot.as_ptr(),
            libc::RENAME_EXCHANGE,
        )
    };
    if result != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(())
}

#[cfg(windows)]
fn exchange(live: &Path, slot: &Path) -> Result<()> {
    // Windows permits a same-volume rename of a running .exe. Move it out first so the
    // containing directory can move too. Keep each move reversible until the new CLI is live.
    let scratch = slot.with_file_name("exchange");
    fs::create_dir(&scratch)?;
    let moves = windows_moves(live, slot);
    for (index, (src, dst)) in moves.iter().enumerate() {
        if let Err(error) = fs::rename(src, dst) {
            for (src, dst) in moves[..index].iter().rev() {
                if fs::rename(dst, src).is_err() {
                    return Err(format!(
                        "Update interrupted: recover retained files at {} ({error})",
                        scratch.display()
                    )
                    .into());
                }
            }
            fs::remove_dir(&scratch)?;
            return Err(format!("Cannot switch installation: {error}. Close programs using the installation and retry.").into());
        }
    }
    fs::remove_dir(scratch)?;
    Ok(())
}

#[cfg(any(windows, test))]
fn windows_moves(live: &Path, slot: &Path) -> [(PathBuf, PathBuf); 5] {
    let scratch = slot.with_file_name("exchange");
    let running = scratch.join("running.exe");
    let old = scratch.join("old");
    [
        (live.join(CLI), running.clone()),
        (live.to_owned(), old.clone()),
        (running, old.join(CLI)),
        (slot.to_owned(), live.to_owned()),
        (old, slot.to_owned()),
    ]
}

// The pending history record identifies the slot. The three names below identify exactly
// which Windows rename completed, even when the process lost power between two moves.
#[cfg(any(windows, test))]
fn recover_windows_move(live: &Path, slot: &Path) -> Result<()> {
    let scratch = slot.with_file_name("exchange");
    if !scratch.try_exists()? {
        return Ok(());
    }
    let old = scratch.join("old");
    let running = scratch.join("running.exe");
    if old.try_exists()? {
        if live.try_exists()? {
            fs::rename(old, slot)?;
        } else {
            if running.try_exists()? {
                fs::rename(running, old.join(CLI))?;
            }
            fs::rename(old, live)?;
        }
    } else if running.try_exists()? {
        fs::rename(running, live.join(CLI))?;
    }
    fs::remove_dir(scratch)?;
    Ok(())
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn exchange(_: &Path, _: &Path) -> Result<()> {
    Err("Unsupported update platform".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_move_recovers_every_interruption_boundary() {
        for completed in 0..=5 {
            let dir = tempfile::tempdir().unwrap();
            let live = dir.path().join("live");
            let slot = dir.path().join("package-target");
            let scratch = dir.path().join("exchange");
            fs::create_dir(&scratch).unwrap();
            for (root, content) in [(&live, "old"), (&slot, "new")] {
                fs::create_dir_all(root.join("bin")).unwrap();
                fs::write(root.join(CLI), content).unwrap();
            }
            let moves = windows_moves(&live, &slot);
            for (from, to) in &moves[..completed] {
                fs::rename(from, to).unwrap();
            }
            recover_windows_move(&live, &slot).unwrap();
            let (current, other) = if completed >= 4 {
                ("new", "old")
            } else {
                ("old", "new")
            };
            assert_eq!(fs::read_to_string(live.join(CLI)).unwrap(), current);
            assert_eq!(fs::read_to_string(slot.join(CLI)).unwrap(), other);
            assert!(!scratch.exists());
        }
    }
}
