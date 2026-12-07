use super::{Result, TARGET};
use reqwest::{Client, Url, redirect::Policy};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs::File, io::Write, path::Path, time::Duration};

const LATEST: &str = "https://richview.ai/releases/latest.json";
const REPOSITORY: &str = "https://github.com/1vecera/richview/releases";
const MAX_ARCHIVE: u64 = 512 * 1024 * 1024;

#[derive(Deserialize)]
struct Manifest {
    schema: u32,
    version: String,
    released_at: String,
    notes_url: String,
    targets: BTreeMap<String, Asset>,
}

#[derive(Deserialize)]
pub(super) struct Asset {
    url: String,
    size: u64,
    sha256: String,
}

pub(super) struct Release {
    pub version: Version,
    asset: Asset,
}

pub(super) struct Source {
    url: Url,
    client: Client,
    local: bool,
}

impl Source {
    pub fn new(local_manifest: Option<String>) -> Result<Self> {
        let local = local_manifest.is_some();
        let url = Url::parse(local_manifest.as_deref().unwrap_or(LATEST))?;
        if local
            && !(url.scheme() == "http"
                && matches!(url.host_str(), Some("127.0.0.1" | "[::1]"))
                && url.username().is_empty()
                && url.password().is_none())
        {
            return Err("The test manifest must use a loopback HTTP address".into());
        }
        let mut builder = Client::builder()
            .user_agent("RichView")
            .referer(false)
            .connect_timeout(Duration::from_secs(2));
        if local {
            builder = builder.no_proxy().redirect(Policy::none());
        } else {
            builder = builder.https_only(true).redirect(Policy::custom(|attempt| {
                let allowed = matches!(
                    attempt.url().host_str(),
                    Some(
                        "github.com"
                            | "release-assets.githubusercontent.com"
                            | "objects.githubusercontent.com"
                    )
                );
                if allowed && attempt.url().scheme() == "https" && attempt.previous().len() < 5 {
                    attempt.follow()
                } else {
                    attempt.error("Unexpected release redirect")
                }
            }));
        }
        Ok(Self {
            url,
            client: builder.build()?,
            local,
        })
    }

    pub async fn latest(&self) -> Result<Release> {
        let mut response = self
            .client
            .get(self.url.clone())
            .timeout(Duration::from_secs(2))
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(format!("Release manifest returned {}", response.status()).into());
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await? {
            if bytes.len() + chunk.len() > 64 * 1024 {
                return Err("Release manifest is too large".into());
            }
            bytes.extend_from_slice(&chunk);
        }
        self.parse(&bytes)
    }

    pub(super) fn parse(&self, bytes: &[u8]) -> Result<Release> {
        let mut manifest: Manifest = serde_json::from_slice(bytes)?;
        if manifest.schema != 1 {
            return Err("Unsupported update manifest schema".into());
        }
        let version = Version::parse(&manifest.version)?;
        manifest.released_at.parse::<jiff::Timestamp>()?;
        if manifest.notes_url != format!("{REPOSITORY}/tag/v{version}") {
            return Err("Unexpected release notes URL".into());
        }
        let asset = manifest
            .targets
            .remove(TARGET)
            .ok_or("No release for this platform")?;
        let url = Url::parse(&asset.url)?;
        let valid_url = if self.local {
            url.origin() == self.url.origin()
                && url.username().is_empty()
                && url.password().is_none()
        } else {
            asset.url == format!("{REPOSITORY}/download/v{version}/richview-{TARGET}.tar.gz")
        };
        if !valid_url
            || !(1..=MAX_ARCHIVE).contains(&asset.size)
            || asset.sha256.len() != 64
            || !asset
                .sha256
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            return Err("Invalid release asset URL, size or SHA-256".into());
        }
        Ok(Release { version, asset })
    }

    pub async fn download(&self, release: &Release, path: &Path) -> Result<()> {
        let asset = &release.asset;
        let mut response = self
            .client
            .get(&asset.url)
            .timeout(Duration::from_secs(180))
            .send()
            .await?
            .error_for_status()?;
        let mut file = File::create_new(path)?;
        let mut written = 0;
        let mut hash = Sha256::new();
        while let Some(chunk) = response.chunk().await? {
            written += chunk.len() as u64;
            if written > asset.size {
                return Err("Release archive exceeds its declared size".into());
            }
            hash.update(&chunk);
            file.write_all(&chunk)?;
        }
        if written != asset.size || format!("{:x}", hash.finalize()) != asset.sha256 {
            return Err("Release archive size or SHA-256 mismatch".into());
        }
        Ok(())
    }
}
