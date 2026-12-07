use super::{Result, TARGET};
use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io,
    path::{Component, Path},
};

const OWNER: &str = ".richview-install";
const FILES: &str = ".richview-files";
pub(super) const CLI: &str = if cfg!(windows) {
    "bin/richview.exe"
} else {
    "bin/richview"
};
const WORKER: &str = if cfg!(windows) {
    "bin/richview-sql-worker.exe"
} else {
    "bin/richview-sql-worker"
};

fn digest(path: &Path) -> Result<String> {
    let mut sha = Sha256::new();
    io::copy(&mut File::open(path)?, &mut sha)?;
    Ok(format!("{:x}", sha.finalize()))
}

fn regular(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    metadata.is_dir() || metadata.is_file()
}

fn record(root: &Path) -> Result<String> {
    Ok(format!(
        "richview-install-v1 {} {}\n",
        digest(&root.join("SHA256SUMS"))?,
        digest(&root.join(FILES))?
    ))
}

pub(super) fn identity(root: &Path) -> Result<String> {
    let dir = fs::symlink_metadata(root)?;
    if !dir.is_dir() || !regular(&dir) {
        return Err("The installation folder is not a regular directory".into());
    }
    for name in [OWNER, FILES, "SHA256SUMS", CLI] {
        let metadata = fs::symlink_metadata(root.join(name))?;
        if !regular(&metadata) || !metadata.is_file() {
            return Err("Invalid RichView installer record".into());
        }
    }
    let id = record(root)?;
    if fs::read(root.join(OWNER))? != id.as_bytes() {
        return Err("RichView installer records changed".into());
    }
    Ok(id)
}

fn inventory(root: &Path) -> Result<(String, BTreeSet<String>)> {
    let mut dirs = vec![String::new()];
    let mut entries = BTreeSet::new();
    let mut files = BTreeSet::new();
    if !cfg!(windows) {
        entries.insert(".".to_owned());
    }
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(root.join(&dir))? {
            let entry = entry?;
            let component = entry
                .file_name()
                .into_string()
                .map_err(|_| "Invalid installation file name")?;
            let name = if dir.is_empty() {
                component
            } else {
                format!("{dir}/{component}")
            };
            let metadata = fs::symlink_metadata(entry.path())?;
            if !regular(&metadata) {
                return Err(format!("Installation contains a link or special file: {name}").into());
            }
            if matches!(name.as_str(), OWNER | FILES) {
                continue;
            }
            entries.insert(format!("./{name}"));
            if metadata.is_dir() {
                dirs.push(name);
            } else if name != "SHA256SUMS" {
                files.insert(name);
            }
        }
    }
    Ok((entries.into_iter().map(|name| name + "\n").collect(), files))
}

fn check_payload(root: &Path, files: &BTreeSet<String>) -> Result<()> {
    let mut sums = BTreeMap::new();
    for line in fs::read_to_string(root.join("SHA256SUMS"))?.lines() {
        let (hash, name) = line.split_once("  ").ok_or("Malformed SHA256SUMS entry")?;
        if !files.contains(name) || sums.insert(name.to_owned(), hash.to_owned()).is_some() {
            return Err(format!("Unexpected installation file in SHA256SUMS: {name}").into());
        }
    }
    if sums.len() != files.len()
        || !files.contains(CLI)
        || !files.contains(WORKER)
        || !files.contains(if cfg!(windows) {
            "uninstall.ps1"
        } else {
            "uninstall.sh"
        })
    {
        return Err("Installation contains missing or additional files".into());
    }
    for (name, hash) in sums {
        if digest(&root.join(&name))? != hash {
            return Err(format!("Installation checksum mismatch: {name}").into());
        }
    }
    let build = fs::read_to_string(root.join("BUILD"))?;
    if !build
        .lines()
        .any(|line| line.strip_prefix("platform=") == Some(TARGET))
    {
        return Err("Installation is for another platform".into());
    }
    Ok(())
}

pub(super) fn verify(root: &Path) -> Result<String> {
    let id = identity(root)?;
    let (entries, files) = inventory(root)?;
    if entries != fs::read_to_string(root.join(FILES))? {
        return Err("Installation inventory changed".into());
    }
    check_payload(root, &files)?;
    Ok(id)
}

pub(super) fn unpack(archive: &Path, dest: &Path) -> Result<()> {
    let mut archive = tar::Archive::new(GzDecoder::new(File::open(archive)?));
    let mut expanded = 0u64;
    let mut count = 0;
    for entry in archive.entries()? {
        let mut entry = entry?;
        count += 1;
        let name = entry.path()?.into_owned();
        if name.components().any(|part| match part {
            Component::CurDir => false,
            Component::Normal(name) => !name.to_str().is_some_and(|s| {
                s.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
            }),
            _ => true,
        }) || [OWNER, FILES]
            .iter()
            .any(|reserved| name.ends_with(reserved))
        {
            return Err("Unsafe path in release archive".into());
        }
        let path = dest.join(name);
        let kind = entry.header().entry_type();
        expanded = expanded
            .checked_add(entry.size())
            .ok_or("Release archive is too large")?;
        if expanded > 2 * 1024 * 1024 * 1024 || count > 32768 {
            return Err("Release archive is too large".into());
        }
        if kind.is_dir() {
            fs::create_dir_all(path)?;
        } else if kind.is_file() {
            fs::create_dir_all(path.parent().ok_or("Invalid archive path")?)?;
            let mut out = File::create_new(&path)?;
            io::copy(&mut entry, &mut out)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let executable = entry.header().mode()? & 0o111 != 0;
                out.set_permissions(fs::Permissions::from_mode(if executable {
                    0o755
                } else {
                    0o644
                }))?;
            }
        } else {
            return Err("Release archive contains a link or special file".into());
        }
    }
    let (entries, files) = inventory(dest)?;
    check_payload(dest, &files)?;
    fs::write(dest.join(FILES), entries)?;
    fs::write(dest.join(OWNER), record(dest)?)?;
    Ok(())
}
