//! Only stable releases from the project's own GitHub repository.
use super::*;
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{Cursor, Read, Write},
    os::windows::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    thread::JoinHandle,
};
use winreg::{enums::*, RegKey};

const CURRENT: &str = env!("CARGO_PKG_VERSION");
const API: &str = "https://api.github.com/repos/usefayman/Kittix/releases/latest";
const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Kittix";
const LIMIT: usize = 64 * 1024 * 1024;
#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    size: usize,
    digest: Option<String>,
}
#[derive(Clone)]
struct Offer {
    version: String,
    name: String,
    size: usize,
    hash: String,
    installed: bool,
}
fn version(s: &str) -> Result<[u32; 3]> {
    let mut parts = s.split('.');
    let mut nums = [0; 3];
    for n in &mut nums {
        let part = parts.next().context("Missing version")?;
        *n = part.parse()?;
        ensure!(part == n.to_string(), "Invalid release version");
    }
    ensure!(parts.next().is_none(), "Invalid release version");
    Ok(nums)
}
fn installed(exe: &Path) -> bool {
    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(UNINSTALL)
        .and_then(|key| key.get_value::<String, _>("InstallLocation"))
        .is_ok_and(|dir| {
            Path::new(&dir).join("Kittix.exe") == exe
                && exe.with_file_name("Uninstall.exe").is_file()
        })
}
fn select(r: Release, installed: bool, current: &str) -> Result<Option<Offer>> {
    ensure!(!r.draft && !r.prerelease, "Expected a stable release");
    let ver = r.tag_name.strip_prefix('v').context("Invalid tag")?;
    if version(ver)? <= version(current)? {
        return Ok(Option::None);
    }
    let suffix = if installed {
        "Setup.exe"
    } else {
        "portable.zip"
    };
    let name = format!("Kittix-{ver}-{suffix}");
    let asset = r
        .assets
        .into_iter()
        .find(|a| a.name == name)
        .context("Release package missing")?;
    let digest = asset.digest.context("Release has no hash")?;
    let hash = digest.strip_prefix("sha256:").context("Missing SHA-256")?;
    ensure!(
        hash.len() == 64
            && hash.bytes().all(|b| b.is_ascii_hexdigit())
            && (1..=LIMIT).contains(&asset.size),
        "Invalid release metadata"
    );
    Ok(Some(Offer {
        version: ver.into(),
        name,
        size: asset.size,
        hash: hash.into(),
        installed,
    }))
}
fn get(url: &str, limit: usize, progress: &AtomicUsize) -> Result<Vec<u8>> {
    let curl = PathBuf::from(env::var_os("SystemRoot").context("Windows folder missing")?)
        .join(r"System32\curl.exe");
    let mut child = Command::new(curl)
        .args([
            "-q",
            "--fail",
            "--silent",
            "--location",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--connect-timeout",
            "10",
            "--max-time",
            "120",
            "--user-agent",
            "Kittix-Updater",
            "--url",
            url,
        ])
        .creation_flags(0x08000000)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut data = Vec::new();
    let read = (|| -> Result<()> {
        let mut pipe = child.stdout.take().unwrap();
        let mut buf = [0; 32768];
        loop {
            let n = pipe.read(&mut buf)?;
            if n == 0 {
                break;
            }
            ensure!(data.len() + n <= limit, "Download exceeded expected size");
            data.extend_from_slice(&buf[..n]);
            progress.store(data.len() * 100 / limit, Ordering::Relaxed);
        }
        Ok(())
    })();
    if read.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    read?;
    ensure!(status.success(), "Cannot reach GitHub. Try again later.");
    Ok(data)
}
fn check() -> Result<Option<Offer>> {
    let data = get(API, 1024 * 1024, &AtomicUsize::default())?;
    select(
        serde_json::from_slice(&data)?,
        installed(&env::current_exe()?),
        CURRENT,
    )
}
type Files = Vec<(&'static str, Vec<u8>)>;
fn unpack(offer: &Offer, data: &[u8]) -> Result<Files> {
    ensure!(
        data.len() == offer.size && format!("{:x}", Sha256::digest(data)) == offer.hash,
        "Update verification failed"
    );
    let mut zip = zip::ZipArchive::new(Cursor::new(data))?;
    let mut files = vec![];
    if offer.installed {
        let offset = zip.offset() as usize;
        ensure!(
            offset > 0 && offset < data.len() && data.starts_with(b"MZ"),
            "Missing Setup stub"
        );
        files.push(("Uninstall.exe", data[..offset].to_vec()));
    }
    // Never use paths or commands from release notes or archive entries.
    let mut remaining = LIMIT;
    for name in ["THIRD-PARTY.txt", "COPYRIGHT-library.html", "Kittix.exe"] {
        let file = zip.by_name(name)?;
        ensure!(
            !file.is_symlink() && file.size() > 0 && file.size() <= remaining as u64,
            "Invalid update file"
        );
        let mut bytes = Vec::new();
        file.take(remaining as u64 + 1).read_to_end(&mut bytes)?;
        ensure!(
            bytes.len() <= remaining && (name != "Kittix.exe" || bytes.starts_with(b"MZ")),
            "Bad player file"
        );
        remaining -= bytes.len();
        files.push((name, bytes));
    }
    Ok(files)
}
fn download(offer: &Offer, progress: &AtomicUsize) -> Result<Files> {
    let url = format!(
        "https://github.com/usefayman/Kittix/releases/download/v{}/{}",
        offer.version, offer.name
    );
    unpack(offer, &get(&url, offer.size, progress)?)
}

fn swap(exe: &Path, files: &Files, launch: impl FnOnce() -> Result<()>) -> Result<()> {
    let dir = exe.parent().context("Player folder missing")?;
    ensure!(
        exe.file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("Kittix.exe")),
        "Keep the player named Kittix.exe"
    );
    let stage = dir.join(format!(".kittix-update-{}", std::process::id()));
    fs::create_dir(&stage).context("Cannot stage update. Check folder permissions.")?;
    let mut moved = Vec::new();
    let result = (|| -> Result<()> {
        for (name, bytes) in files {
            let mut f = fs::File::create_new(stage.join(name))?;
            f.write_all(bytes)?;
            f.sync_all()?;
        }
        for (name, _) in files {
            let target = dir.join(name);
            let backup = stage.join(format!("{name}.old"));
            let existed = target.try_exists()?;
            if existed {
                ensure!(
                    target.symlink_metadata()?.is_file(),
                    "Unexpected update destination"
                );
                fs::rename(&target, &backup).context("Close other copies of Kittix and retry.")?;
            }
            moved.push((target.clone(), backup, existed));
            fs::rename(stage.join(name), target)?;
        }
        launch()
    })();
    if result.is_err() {
        for (target, backup, existed) in moved.into_iter().rev() {
            if existed {
                fs::rename(backup, target).context("Recovery files remain in the update folder")?;
            } else if target.exists() {
                fs::remove_file(target)?;
            }
        }
    }
    for (name, _) in files {
        let _ = fs::remove_file(stage.join(name));
        let _ = fs::remove_file(stage.join(format!("{name}.old")));
    }
    let _ = fs::remove_dir(stage);
    result
}
fn restart(offer: &Offer, files: &Files) -> Result<()> {
    let exe = env::current_exe()?;
    ensure!(
        installed(&exe) == offer.installed,
        "Installation changed. Recheck updates."
    );
    swap(&exe, files, || {
        Command::new(&exe)
            .env("KITTIX_PREVIOUS_PID", std::process::id().to_string())
            .spawn()?;
        Ok(())
    })?;
    if offer.installed {
        if let Ok(k) =
            RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(UNINSTALL, KEY_SET_VALUE)
        {
            let _ = k.set_value("DisplayVersion", &offer.version);
        }
    }
    Ok(())
}
pub fn cleanup() {
    let Some(pid) = env::var("KITTIX_PREVIOUS_PID")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
    else {
        return;
    };
    env::remove_var("KITTIX_PREVIOUS_PID");
    let Ok(exe) = env::current_exe() else { return };
    let stage = exe.with_file_name(format!(".kittix-update-{pid}"));
    if !stage.symlink_metadata().is_ok_and(|m| {
        m.is_dir() && std::os::windows::fs::MetadataExt::file_attributes(&m) & 0x400 == 0
    }) {
        return;
    }
    std::thread::spawn(move || {
        for _ in 0..60 {
            if fs::remove_file(stage.join("Kittix.exe.old")).is_ok()
                || !stage.join("Kittix.exe.old").exists()
            {
                let _ = fs::remove_dir(&stage);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    });
}

#[derive(Clone, Copy)]
pub enum Action {
    Check,
    Download,
    Restart,
    Toggle,
    AutoDownload,
}
enum Reply {
    Checked(Option<Offer>),
    Ready(Files),
}
#[derive(Default)]
pub struct Updates {
    job: Option<JoinHandle<Result<Reply>>>,
    offer: Option<Offer>,
    files: Option<Files>,
    progress: Arc<AtomicUsize>,
    status: String,
    pub restarting: bool,
}
impl Updates {
    pub fn available(&self) -> bool {
        self.offer.is_some()
    }
    fn check(&mut self) {
        self.status = "Checking GitHub for stable releases...".into();
        self.job = Some(std::thread::spawn(|| check().map(Reply::Checked)));
    }
    fn download(&mut self) {
        let Some(o) = self.offer.clone() else { return };
        self.progress = Arc::default();
        let progress = self.progress.clone();
        self.job = Some(std::thread::spawn(move || {
            download(&o, &progress).map(Reply::Ready)
        }));
        self.status = "Downloading and verifying...".into();
    }
    pub fn progress(&self) -> Option<usize> {
        (self.job.is_some() && self.offer.is_some()).then(|| self.progress.load(Ordering::Relaxed))
    }
}
fn show_news(previous: &str, welcomed: bool) -> bool {
    if previous.is_empty() {
        welcomed
    } else {
        version(previous).is_ok_and(|p| p < version(CURRENT).unwrap())
    }
}
impl App {
    pub unsafe fn startup_updates(&mut self) {
        if self.smoke {
            return;
        }
        cleanup();
        if !self.settings.no_updates {
            self.updates.check();
        }
        let previous = &self.settings.seen_version;
        let changed = show_news(previous, self.settings.library.welcomed);
        if changed && self.queue.is_empty() {
            self.page(Page::News);
        }
        if (!self.settings.library.welcomed && self.settings.seen_version.is_empty())
            || (changed && self.panel.page == Page::News)
        {
            self.settings.seen_version = CURRENT.into();
            self.settings.save();
        }
    }
    pub fn update_page(&mut self, page: Page) {
        use panel::Cmd::{Empty, Go, Update};
        let p = &mut self.panel;
        if page == Page::News {
            p.caption = format!("What's new in Kittix {CURRENT}");
            for line in include_str!("../WHATSNEW.txt").lines() {
                p.push(line, "", Empty, false)
            }
            p.push("Continue", "Esc", Go(Dismiss), false);
            p.pos = p.rows.len() - 1;
            p.foot = "Reopen from Help > What's new.".into();
            return;
        }
        p.caption = "Kittix updates".into();
        p.push("Current version", CURRENT, Empty, false);
        let u = &self.updates;
        if let Some(o) = &u.offer {
            p.push("Latest stable release", &o.version, Empty, false);
            if u.job.is_none() {
                if u.files.is_some() {
                    p.push(
                        "Restart and update",
                        "Verified",
                        Update(Action::Restart),
                        false,
                    );
                } else {
                    p.push(
                        "Download update",
                        format!("{:.1} MB", o.size as f64 / 1e6),
                        Update(Action::Download),
                        false,
                    );
                }
            }
        } else if u.job.is_none() {
            p.push("Check for updates", "GitHub", Update(Action::Check), false)
        }
        p.pos = p.rows.len() - 1;
        p.push(
            "Check automatically at startup",
            if self.settings.no_updates {
                "OFF"
            } else {
                "ON"
            },
            Update(Action::Toggle),
            !self.settings.no_updates,
        );
        p.push(
            "Download updates automatically",
            if self.settings.auto_download {
                "ON"
            } else {
                "OFF"
            },
            Update(Action::AutoDownload),
            self.settings.auto_download,
        );
        p.push("Close", "Esc", Go(Dismiss), false);
        p.foot = if u.status.is_empty() {
            "Updates come from usefayman/Kittix on GitHub.".into()
        } else {
            u.status.clone()
        };
    }
    pub unsafe fn update_action(&mut self, action: Action) {
        use Action::*;
        if self.smoke && !matches!(action, Toggle | AutoDownload) {
            return;
        }
        match action {
            Toggle => {
                self.settings.no_updates = !self.settings.no_updates;
                if self.settings.no_updates {
                    self.settings.auto_download = false;
                }
                if !self.smoke {
                    self.settings.save()
                }
            }
            Check if self.updates.job.is_none() => self.updates.check(),
            Download if self.updates.job.is_none() => self.updates.download(),
            AutoDownload => {
                self.settings.auto_download = !self.settings.auto_download;
                if self.settings.auto_download {
                    self.settings.no_updates = false
                }
                if !self.smoke {
                    self.settings.save()
                }
            }
            Restart => {
                self.checkpoint();
                if self.capture.busy()
                    || self.editor.open
                    || self.editor.worker.is_some()
                    || self.addons.job.is_some()
                {
                    self.updates.status =
                        "Close Quick Edit and finish active jobs before restarting.".into();
                } else if let (Some(o), Some(files)) = (&self.updates.offer, &self.updates.files) {
                    match restart(o, files) {
                        Ok(()) => {
                            self.updates.restarting = true;
                            PostMessageW(self.win, WM_CLOSE, 0, 0);
                            return;
                        }
                        Err(e) => self.updates.status = format!("Could not apply update: {e}"),
                    }
                }
            }
            _ => return,
        }
        self.page(Page::Updates);
    }
    pub unsafe fn poll_updates(&mut self) {
        let u = &mut self.updates;
        if !u.job.as_ref().is_some_and(|j| j.is_finished()) {
            if self.panel.page == Page::Updates {
                if let Some(p) = u.progress() {
                    self.panel.foot = format!("Downloading update   {p}%");
                }
            }
            return;
        }
        let result = u
            .job
            .take()
            .unwrap()
            .join()
            .unwrap_or_else(|_| Err(anyhow::anyhow!("Check interrupted")));
        let auto = matches!(&result, Ok(Reply::Checked(Some(_)))) && self.settings.auto_download;
        u.status = match result {
            Ok(Reply::Checked(offer)) => {
                u.offer = offer;
                if u.available() {
                    "A new version is available."
                } else {
                    "Kittix is up to date."
                }
                .into()
            }
            Ok(Reply::Ready(files)) => {
                u.files = Some(files);
                "Restart closes playback and discards unsaved edits.".into()
            }
            Err(e) => format!("Update failed: {e}"),
        };
        if auto {
            u.download();
        }
        if self.panel.page == Page::Updates {
            self.page(Page::Updates)
        } else if self.updates.available() {
            self.note("Kittix update available under Help")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn news_once() {
        assert!(!show_news("", false));
        assert!(show_news("", true));
        assert!(show_news("0.7.3", true));
        assert!(!show_news(CURRENT, true));
        assert!(!show_news("50.0.0", true));
    }
    #[test]
    fn stable_only() {
        let release = |tag: &str| Release {
            tag_name: tag.into(),
            draft: false,
            prerelease: false,
            assets: vec![Asset {
                name: "Kittix-0.10.0-portable.zip".into(),
                size: 5,
                digest: Some(format!("sha256:{}", "0".repeat(64))),
            }],
        };
        assert!(select(release("v0.10.0"), false, "0.9.9")
            .unwrap()
            .is_some());
        assert!(select(release("v0.10.0"), false, "0.10.0")
            .unwrap()
            .is_none());
        assert!(select(release("v0.10.0"), false, "1.0.0")
            .unwrap()
            .is_none());
        assert!(select(release("v0.10.0"), true, "0.9.9").is_err());
        for bad in ["0.10.0", "v1.2", "v1.2.3-beta", "v0.0.0/../file", "v01.0.0"] {
            assert!(select(release(bad), false, "0.9.9").is_err());
        }
        let mut r = release("v0.10.0");
        r.prerelease = true;
        assert!(select(r, false, "0.9.9").is_err());
        let mut r = release("v0.10.0");
        r.assets[0].digest = Option::None;
        assert!(select(r, false, "0.9.9").is_err());
        let offer = select(release("v0.10.0"), false, "0.9.9").unwrap().unwrap();
        assert!(unpack(&offer, b"wrong").is_err());
    }
    #[test]
    fn running_replacement_and_rollback() -> Result<()> {
        // Run only in a private copy of this test binary, never in the real player.
        let exe = env::current_exe()?;
        if env::var_os("KITTIX_SWAP_TEST").is_some()
            && exe.file_name().unwrap() == "Kittix.exe"
            && exe
                .parent()
                .unwrap()
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("kittix-swap-test-")
        {
            let original = fs::read(&exe)?;
            let notice = exe.with_file_name("THIRD-PARTY.txt");
            fs::write(&notice, b"before")?;
            let files = vec![
                ("THIRD-PARTY.txt", b"after".to_vec()),
                ("Kittix.exe", original.clone()),
            ];
            assert!(swap(&exe, &files, || anyhow::bail!("simulated launch error")).is_err());
            ensure!(
                fs::read(&exe)? == original && fs::read(&notice)? == b"before",
                "rollback failed"
            );
            swap(&exe, &files, || {
                let status = Command::new(&exe)
                    .arg("--list")
                    .stdout(Stdio::null())
                    .status()?;
                ensure!(status.success(), "restart failed");
                Ok(())
            })?;
            return Ok(());
        }
        let dir = env::temp_dir().join(format!("kittix-swap-test-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let player = dir.join("Kittix.exe");
        fs::copy(&exe, &player)?;
        let run = Command::new(&player)
            .env("KITTIX_SWAP_TEST", "1")
            .args([
                "--exact",
                "updates::tests::running_replacement_and_rollback",
            ])
            .output()?;
        ensure!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stdout)
        );
        ensure!(fs::read(&player)? == fs::read(&exe)?, "player changed");
        ensure!(
            fs::read(dir.join("THIRD-PARTY.txt"))? == b"after",
            "notice not replaced"
        );
        fs::remove_file(player)?;
        fs::remove_file(dir.join("THIRD-PARTY.txt"))?;
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            if entry
                .file_name()
                .to_string_lossy()
                .starts_with(".kittix-update-")
            {
                fs::remove_file(entry.path().join("Kittix.exe.old"))?;
                fs::remove_dir(entry.path())?;
            }
        }
        fs::remove_dir(dir)?;
        Ok(())
    }
    #[test]
    fn published_packages() -> Result<()> {
        if env::var_os("KITTIX_LIVE_RELEASE_TEST").is_none() {
            return Ok(());
        }
        let body = get(API, 1024 * 1024, &AtomicUsize::default())?;
        for installed in [true, false] {
            let offer = select(serde_json::from_slice(&body)?, installed, "0.0.0")?.unwrap();
            let files = download(&offer, &AtomicUsize::default())?;
            assert_eq!(files.iter().any(|(f, _)| *f == "Uninstall.exe"), installed);
            assert!(files.iter().any(|(f, _)| *f == "Kittix.exe"));
        }
        Ok(())
    }
}
