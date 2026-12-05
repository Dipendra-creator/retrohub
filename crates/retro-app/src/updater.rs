//! Self-update: download the release for this platform and swap it in.
//!
//! The GitHub calls go through the system's `curl` (built into macOS and
//! Windows 10+), so RetroHub needs no TLS stack of its own. A token, when one
//! is needed for a private repository, is handed to curl on stdin and is only
//! ever sent to `api.github.com`.
//!
//! - macOS: the new `RetroHub.app` is unpacked next to the running one and the
//!   two are swapped (renaming a running bundle is fine); after RetroHub quits,
//!   a tiny shell waiter opens the new one.
//! - Windows: a running `.exe` can't be replaced, so a PowerShell script waits
//!   for RetroHub to exit, copies the new files over and starts it again.

use anyhow::{bail, Context, Result};
use retro_common::update::{verify_download, Asset, Release, Version};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const API: &str = "https://api.github.com/";

/// Where downloads are kept until they are installed.
pub fn download_dir() -> PathBuf {
    std::env::temp_dir().join("retrohub-update")
}

fn user_agent() -> String {
    format!("RetroHub-updater/{}", env!("CARGO_PKG_VERSION"))
}

/// Run curl on an `api.github.com` URL. The token (if any) goes in on stdin.
fn curl(url: &str, accept: &str, token: Option<&str>, out: Option<&Path>) -> Result<Vec<u8>> {
    if !url.starts_with(API) {
        bail!("refusing to contact {url}");
    }
    let mut cmd = Command::new("curl");
    cmd.args(["-fsSL", "--retry", "2", "--connect-timeout", "20", "-A", &user_agent()]).args([
        "-H",
        &format!("Accept: {accept}"),
        "-H",
        "X-GitHub-Api-Version: 2022-11-28",
    ]);
    if token.is_some() {
        // Headers from stdin: the token never shows up in a process list.
        // curl drops it when GitHub redirects the download to another host.
        cmd.args(["-H", "@-"]);
    }
    if let Some(out) = out {
        cmd.arg("-o").arg(out);
    }
    cmd.arg(url)
        .stdin(if token.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = cmd.spawn().context("could not run curl")?;
    if let (Some(token), Some(mut stdin)) = (token, child.stdin.take()) {
        writeln!(stdin, "Authorization: Bearer {}", token.trim())?;
    }
    let output = child.wait_with_output()?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let code = err.split("error: ").nth(1).and_then(|s| s.trim().parse::<u16>().ok());
        bail!(match code {
            Some(404) if token.is_none() => {
                "no release found. The releases are private, and this copy has no token: add one in Settings → Updates."
                    .to_string()
            }
            Some(404) => "no release found, or the token can't read the releases repository.".to_string(),
            Some(401) => "GitHub refused the token (it may have expired or been deleted).".to_string(),
            Some(403) if token.is_none() => {
                "GitHub's hourly limit for requests without a token was reached; try again later.".to_string()
            }
            Some(403) => "GitHub refused the request (rate limit or token permissions); try again later.".to_string(),
            _ if err.contains("resolve host") || err.contains("connect") => {
                "could not reach GitHub. Check your internet connection.".to_string()
            }
            _ => format!("download failed: {}", err.trim()),
        });
    }
    Ok(output.stdout)
}

fn check_repo(repo: &str) -> Result<()> {
    let ok = repo.split('/').count() == 2
        && repo.split('/').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c)));
    if !ok {
        bail!("{repo:?} is not a GitHub repository (owner/name)");
    }
    Ok(())
}

/// The latest published release of `repo`.
pub fn latest_release(repo: &str, token: Option<&str>) -> Result<Release> {
    check_repo(repo)?;
    let body = curl(&format!("{API}repos/{repo}/releases/latest"), "application/vnd.github+json", token, None)?;
    Release::from_github_json(&String::from_utf8_lossy(&body))
}

/// Download `asset` into [`download_dir`] and check it.
pub fn download(asset: &Asset, token: Option<&str>) -> Result<PathBuf> {
    let dir = download_dir();
    std::fs::create_dir_all(&dir)?;
    let name: String =
        asset.name.chars().map(|c| if c.is_ascii_alphanumeric() || "-_.".contains(c) { c } else { '_' }).collect();
    let dest = dir.join(&name);
    let part = partial_path(asset);
    let _ = std::fs::remove_file(&part);
    curl(&asset.api_url, "application/octet-stream", token, Some(&part))?;
    verify_download(&part, asset)?;
    std::fs::rename(&part, &dest)?;
    Ok(dest)
}

/// Where [`download`] writes while downloading (for progress).
pub fn partial_path(asset: &Asset) -> PathBuf {
    download_dir().join("download.part").with_extension(format!("{}.part", asset.size))
}

/// Remove what an earlier update left behind.
pub fn cleanup() {
    let _ = std::fs::remove_dir_all(download_dir());
    if let Some(bundle) = mac_bundle() {
        if let Some(parent) = bundle.parent() {
            let _ = std::fs::remove_dir_all(parent.join(".RetroHub-old.app"));
            let _ = std::fs::remove_dir_all(parent.join(".RetroHub-update"));
        }
    }
}

/// The running `RetroHub.app` (macOS), if RetroHub runs from a bundle.
fn mac_bundle() -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let bundle = contents.parent()?;
    (macos.ends_with("MacOS") && contents.ends_with("Contents") && bundle.extension().is_some_and(|e| e == "app"))
        .then(|| bundle.to_path_buf())
}

/// Can this copy of RetroHub update itself? (Not a development build run
/// with `cargo run`, and in a folder it can write to.)
pub fn can_self_update() -> Result<()> {
    // tools/ui-snapshot shows the Updates page as the installed app sees it
    // (debug builds only; release builds ignore the variable).
    if cfg!(debug_assertions) && std::env::var_os("RETROHUB_SNAPSHOT_INSTALLED").is_some() {
        return Ok(());
    }
    if cfg!(target_os = "macos") {
        let bundle = mac_bundle().context("updates work in the installed RetroHub.app, not in a development build")?;
        writable(bundle.parent().context("no parent folder")?)
    } else if cfg!(windows) {
        let exe = std::env::current_exe()?;
        writable(exe.parent().context("no parent folder")?)
    } else {
        bail!("self-update is available on macOS and Windows")
    }
}

fn writable(dir: &Path) -> Result<()> {
    let probe = dir.join(format!(".retrohub-write-test-{}", std::process::id()));
    std::fs::write(&probe, b"").with_context(|| {
        format!("RetroHub can't write to {}; move it to a folder you own to update it", dir.display())
    })?;
    let _ = std::fs::remove_file(probe);
    Ok(())
}

/// Install a downloaded release. With `restart`, RetroHub starts again once
/// this process exits; the caller should quit right after.
pub fn install(zip: &Path, restart: bool) -> Result<()> {
    can_self_update()?;
    #[cfg(target_os = "macos")]
    return install_macos(zip, restart);
    #[cfg(windows)]
    return install_windows(zip, restart);
    #[allow(unreachable_code)]
    {
        let _ = (zip, restart);
        bail!("self-update is available on macOS and Windows")
    }
}

#[cfg(target_os = "macos")]
fn install_macos(zip: &Path, restart: bool) -> Result<()> {
    let bundle = mac_bundle().context("not running from RetroHub.app")?;
    let parent = bundle.parent().context("no parent folder")?;
    // Unpack next to the app, so the swap is a rename on the same disk.
    let staging = parent.join(".RetroHub-update");
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging)?;
    let status = Command::new("ditto").arg("-x").arg("-k").arg(zip).arg(&staging).status()?;
    if !status.success() {
        bail!("could not unpack the update");
    }
    let new_app = std::fs::read_dir(&staging)?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "app") && p.join("Contents/MacOS").is_dir())
        .context("the update has no RetroHub.app")?;
    let signed = Command::new("codesign").args(["--verify", "--deep", "--strict"]).arg(&new_app).status()?;
    if !signed.success() {
        let _ = std::fs::remove_dir_all(&staging);
        bail!("the update's code signature is not valid");
    }

    let old = parent.join(".RetroHub-old.app");
    let _ = std::fs::remove_dir_all(&old);
    std::fs::rename(&bundle, &old).context("could not move the current app aside")?;
    if let Err(e) = std::fs::rename(&new_app, &bundle) {
        let _ = std::fs::rename(&old, &bundle);
        return Err(e).context("could not put the new app in place");
    }
    let _ = std::fs::remove_dir_all(&staging);
    // `.RetroHub-old.app` is removed at the next start (the running process
    // may still read from it).
    log::info!("update installed in {}", bundle.display());

    if restart {
        Command::new("/bin/sh")
            .args(["-c", r#"while kill -0 "$1" 2>/dev/null; do sleep 0.2; done; open "$2""#, "retrohub-restart"])
            .arg(std::process::id().to_string())
            .arg(&bundle)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("could not schedule the restart")?;
    }
    Ok(())
}

#[cfg(windows)]
fn install_windows(zip: &Path, restart: bool) -> Result<()> {
    use std::os::windows::process::CommandExt;
    let exe = std::env::current_exe()?;
    let dir = exe.parent().context("no parent folder")?;
    let staging = std::env::temp_dir().join("retrohub-update-files");
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging)?;
    // Windows 10+ ships bsdtar, which reads zip files.
    let status = Command::new("tar")
        .arg("-xf")
        .arg(zip)
        .arg("-C")
        .arg(&staging)
        .creation_flags(0x0800_0000)
        .status()
        .context("could not run tar")?;
    if !status.success() {
        bail!("could not unpack the update");
    }
    // The zip holds one folder, RetroHub-<version>-windows-x64.
    let src = if staging.join("RetroHub.exe").exists() {
        staging.clone()
    } else {
        std::fs::read_dir(&staging)?
            .flatten()
            .map(|e| e.path())
            .find(|p| p.join("RetroHub.exe").exists())
            .context("the update has no RetroHub.exe")?
    };
    let script = staging.join("install-update.ps1");
    std::fs::write(
        &script,
        r#"param([int]$ProcId, [string]$Src, [string]$Dst, [string]$Exe, [int]$Restart)
$ErrorActionPreference = 'Continue'
Wait-Process -Id $ProcId -Timeout 120 -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 400
for ($i = 0; $i -lt 10; $i++) {
  try { Copy-Item -Path (Join-Path $Src '*') -Destination $Dst -Recurse -Force -ErrorAction Stop; break }
  catch { Start-Sleep -Milliseconds 500 }
}
if ($Restart -eq 1) { Start-Process -FilePath $Exe }
"#,
    )?;
    let new_exe = dir.join(exe.file_name().unwrap_or_else(|| "RetroHub.exe".as_ref()));
    Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File"])
        .arg(&script)
        .arg("-ProcId")
        .arg(std::process::id().to_string())
        .arg("-Src")
        .arg(&src)
        .arg("-Dst")
        .arg(dir)
        .arg("-Exe")
        .arg(&new_exe)
        .arg("-Restart")
        .arg(if restart { "1" } else { "0" })
        .creation_flags(0x0800_0000 | 0x0000_0008) // CREATE_NO_WINDOW | DETACHED_PROCESS
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("could not start the installer")?;
    Ok(())
}

/// `retrohub --check-update` / `retrohub --update [--force] [--no-restart]`.
/// `--force` installs the latest release even when it isn't newer (a repair).
pub fn cli(config: &retro_common::Config, args: &[String]) -> i32 {
    let flag = |f: &str| args.iter().any(|a| a == f);
    let run = || -> Result<()> {
        let token = config.updates.token_with_source();
        let source = match token.as_ref().map(|(_, s)| *s) {
            Some(retro_common::config::TokenSource::Environment) => "token from RETROHUB_GITHUB_TOKEN",
            Some(retro_common::config::TokenSource::Config) => "token from config.toml",
            Some(retro_common::config::TokenSource::BuiltIn) => "built-in token",
            None => "no token",
        };
        let token = token.map(|(t, _)| t);
        let repo = config.updates.effective_repo();
        let current = Version::current();
        println!("source:    github.com/{repo} ({source})");
        let release = latest_release(repo, token.as_deref())?;
        println!("installed: {current}\nlatest:    {} ({})", release.version, release.url);
        let force = flag("--update") && flag("--force");
        if !release.is_newer_than(&current) && !force {
            println!("RetroHub is up to date.");
            return Ok(());
        }
        if !flag("--update") {
            println!("Run with --update to install it.");
            return Ok(());
        }
        let asset = release.asset_for_this_platform().context("the release has no download for this platform")?;
        println!("downloading {} ({:.1} MB)…", asset.name, asset.size as f64 / 1e6);
        let zip = download(asset, token.as_deref())?;
        let restart = !flag("--no-restart");
        install(&zip, restart)?;
        println!("installed {}{}", release.version, if restart { "; restarting" } else { "" });
        Ok(())
    };
    match run() {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("update: {e:#}");
            1
        }
    }
}
