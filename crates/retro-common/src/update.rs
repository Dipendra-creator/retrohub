//! Self-update: reading GitHub releases, comparing versions, picking the
//! download for this platform and checking it. The network and the actual
//! install live in the app (`retro-app/src/updater.rs`).

use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::cmp::Ordering;
use std::io::Read;
use std::path::Path;

/// The repository RetroHub's release downloads are published in. It holds only
/// the release zips (no source code), so the token built into release builds
/// can be limited to it and can read nothing else.
pub const DEFAULT_REPO: &str = "Dipendra-creator/retrohub-releases";

/// Where 0.2.0 looked for releases; configs that still name it use
/// [`DEFAULT_REPO`] instead.
pub const LEGACY_REPO: &str = "Dipendra-creator/retrohub";

/// The read-only GitHub token CI built into this copy (see `build.rs`), if any.
pub fn built_in_token() -> Option<String> {
    static DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/update_token.bin"));
    let token = String::from_utf8(crate::scramble::scramble(DATA)).ok()?;
    (!token.trim().is_empty()).then(|| token.trim().to_string())
}

/// `major.minor.patch`, with an optional pre-release tag (`0.3.0-beta.1`), which
/// sorts before the plain version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: String,
}

impl Version {
    /// Parse `"0.2.0"`, `"v0.2.0"` or `"0.3.0-beta.1"`.
    pub fn parse(s: &str) -> Option<Version> {
        let s = s.trim().trim_start_matches(['v', 'V']);
        let (core, pre) = s.split_once('-').unwrap_or((s, ""));
        let mut parts = core.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next().unwrap_or("0").parse().ok()?;
        let patch = parts.next().unwrap_or("0").parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Version { major, minor, patch, pre: pre.to_string() })
    }

    /// This build's version.
    pub fn current() -> Version {
        Version::parse(env!("CARGO_PKG_VERSION")).expect("crate version is semver")
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.pre.is_empty() {
            write!(f, "-{}", self.pre)?;
        }
        Ok(())
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch)).then_with(|| {
            match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            }
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    /// API URL of the asset; fetch with `Accept: application/octet-stream`.
    pub api_url: String,
    pub size: u64,
    /// `sha256:<hex>` when GitHub reports it.
    pub digest: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub tag: String,
    pub version: Version,
    pub name: String,
    pub notes: String,
    pub url: String,
    pub assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    assets: Vec<ApiAsset>,
}

#[derive(Deserialize)]
struct ApiAsset {
    name: String,
    url: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    digest: Option<String>,
}

impl Release {
    /// Parse the JSON of `GET /repos/{owner}/{repo}/releases/latest`.
    pub fn from_github_json(json: &str) -> Result<Release> {
        let r: ApiRelease = serde_json::from_str(json).context("unexpected reply from GitHub")?;
        if r.draft {
            bail!("the latest release is a draft");
        }
        let version = Version::parse(&r.tag_name)
            .with_context(|| format!("release tag {:?} is not a version number", r.tag_name))?;
        Ok(Release {
            name: r.name.filter(|n| !n.is_empty()).unwrap_or_else(|| format!("RetroHub {}", r.tag_name)),
            tag: r.tag_name,
            version,
            notes: r.body.unwrap_or_default(),
            url: r.html_url,
            assets: r
                .assets
                .into_iter()
                .map(|a| Asset { name: a.name, api_url: a.url, size: a.size, digest: a.digest })
                .collect(),
        })
    }

    /// The download for this platform: `RetroHub-<v>-macos-universal.zip` or
    /// `RetroHub-<v>-windows-x64.zip`.
    pub fn asset_for_this_platform(&self) -> Option<&Asset> {
        let want = if cfg!(target_os = "macos") {
            "macos"
        } else if cfg!(windows) {
            "windows"
        } else {
            return None;
        };
        self.assets.iter().find(|a| {
            let n = a.name.to_ascii_lowercase();
            n.contains(want) && n.ends_with(".zip")
        })
    }

    pub fn is_newer_than(&self, v: &Version) -> bool {
        self.version > *v
    }
}

/// Check a downloaded file against the asset's size and SHA-256 (when known).
pub fn verify_download(path: &Path, asset: &Asset) -> Result<()> {
    let len = std::fs::metadata(path)?.len();
    if asset.size > 0 && len != asset.size {
        bail!("the download is incomplete ({len} of {} bytes)", asset.size);
    }
    if let Some(want) = asset.digest.as_deref().and_then(|d| d.strip_prefix("sha256:")) {
        let got = sha256_file(path)?;
        if !got.eq_ignore_ascii_case(want) {
            bail!("the download is damaged (SHA-256 mismatch)");
        }
    }
    Ok(())
}

pub fn sha256_file(path: &Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare() {
        let v = |s| Version::parse(s).unwrap();
        assert!(v("v0.2.0") > v("0.1.0"));
        assert!(v("0.10.0") > v("0.9.9"));
        assert!(v("1.0.0") > v("1.0.0-beta.2"));
        assert!(v("1.0.0-beta.2") > v("1.0.0-beta.1"));
        assert_eq!(v("0.2"), v("0.2.0"));
        assert_eq!(v("v1.2.3").to_string(), "1.2.3");
        assert!(Version::parse("latest").is_none());
        assert!(Version::parse("1.2.3.4").is_none());
        assert!(Version::current() >= v("0.1.0"));
    }

    #[test]
    fn parses_github_release() {
        let json = r#"{
            "tag_name": "v0.3.0", "name": "", "body": "Fixes", "draft": false,
            "html_url": "https://github.com/o/r/releases/tag/v0.3.0",
            "assets": [
                {"name": "RetroHub-0.3.0-macos-universal.zip", "url": "https://api.github.com/repos/o/r/releases/assets/1", "size": 10, "digest": "sha256:ab"},
                {"name": "RetroHub-0.3.0-windows-x64.zip", "url": "https://api.github.com/repos/o/r/releases/assets/2", "size": 20}
            ]
        }"#;
        let r = Release::from_github_json(json).unwrap();
        assert_eq!(r.version, Version::parse("0.3.0").unwrap());
        assert_eq!(r.name, "RetroHub v0.3.0");
        assert!(r.is_newer_than(&Version::parse("0.2.9").unwrap()));
        let a = r.asset_for_this_platform().expect("asset for this platform");
        if cfg!(target_os = "macos") {
            assert!(a.name.contains("macos"));
            assert_eq!(a.digest.as_deref(), Some("sha256:ab"));
        } else {
            assert!(a.name.contains("windows"));
        }
        assert!(Release::from_github_json(r#"{"tag_name":"v1.0.0","draft":true}"#).is_err());
        assert!(Release::from_github_json(r#"{"message":"Not Found"}"#).is_err());
    }

    #[test]
    fn scrambling_round_trips() {
        let token = b"github_pat_0123456789abcdefABCDEF_xyz";
        let scrambled = crate::scramble::scramble(token);
        assert_ne!(&scrambled[..], &token[..]);
        assert!(!String::from_utf8_lossy(&scrambled).contains("github_pat_"));
        assert_eq!(crate::scramble::scramble(&scrambled), token);
        // Local and test builds have none (CI sets RETROHUB_UPDATE_TOKEN only when packaging).
        match std::env::var("RETROHUB_UPDATE_TOKEN") {
            Ok(t) if !t.trim().is_empty() => assert_eq!(built_in_token().as_deref(), Some(t.trim())),
            _ => assert!(built_in_token().is_none()),
        }
    }

    #[test]
    fn verifies_downloads() {
        let p = std::env::temp_dir().join(format!("retrohub-verify-{}", std::process::id()));
        std::fs::write(&p, b"abc").unwrap();
        let sha = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let mut a =
            Asset { name: "x.zip".into(), api_url: String::new(), size: 3, digest: Some(format!("sha256:{sha}")) };
        verify_download(&p, &a).unwrap();
        a.size = 4;
        assert!(verify_download(&p, &a).is_err());
        a.size = 3;
        a.digest = Some("sha256:00".into());
        assert!(verify_download(&p, &a).is_err());
        let _ = std::fs::remove_file(&p);
    }
}
