//! Shared, pinned component catalog. Never execute commands supplied by a server.
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{Read, Write},
    os::windows::{fs::MetadataExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicUsize, Ordering},
        OnceLock,
    },
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Playback,
    Media,
    Themes,
}
use Kind::*;
#[derive(Deserialize)]
struct Catalog {
    schema: u32,
    components: Vec<Spec>,
}
#[derive(Deserialize)]
pub struct Spec {
    pub id: String,
    version: String,
    required: bool,
    url: String,
    bytes: u64,
    pub sha256: String,
    prefix: String,
    files: Vec<String>,
}
impl Kind {
    pub fn spec(self) -> &'static Spec {
        static C: OnceLock<Catalog> = OnceLock::new();
        let c = C.get_or_init(|| {
            serde_json::from_str(include_str!("../components/manifest.json"))
                .expect("compiled manifest")
        });
        assert_eq!(c.schema, 1);
        let id = match self {
            Playback => "playback",
            Media => "media",
            Themes => "themes",
        };
        c.components.iter().find(|m| m.id == id).unwrap()
    }
    pub fn dir(self) -> Result<PathBuf> {
        let m = self.spec();
        Ok(store()?.join(format!("{}-{}", m.id, m.version)))
    }
    pub fn managed(self) -> bool {
        self.dir()
            .is_ok_and(|p| owned(&p, self.spec()) && complete(&p, self.spec()))
    }
    pub fn available(self) -> bool {
        self.managed() || self.external().is_some()
    }
    pub fn external(self) -> Option<PathBuf> {
        let local = env::var_os("LOCALAPPDATA").map(PathBuf::from);
        let exe = env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(Path::to_owned));
        match self {
            Playback => [
                env::var_os("KITTIX_VLC").map(PathBuf::from),
                exe.map(|d| d.join("vlc")),
                Some(r"C:\Program Files\VideoLAN\VLC".into()),
            ]
            .into_iter()
            .flatten()
            .find(|d| complete(d, self.spec())),
            Media => [exe, local.map(|d| d.join(r"Microsoft\WinGet\Links"))]
                .into_iter()
                .flatten()
                .find(|p| p.join("ffmpeg.exe").is_file() && p.join("ffprobe.exe").is_file()),
            Themes => None,
        }
    }
    pub fn path(self) -> Option<PathBuf> {
        if self.managed() {
            let dir = self.dir().ok()?;
            Some(if self == Media { dir.join("bin") } else { dir })
        } else {
            self.external()
        }
    }
}
fn store() -> Result<PathBuf> {
    Ok(
        PathBuf::from(env::var_os("LOCALAPPDATA").context("Missing user data folder")?)
            .join(r"Kittix\components"),
    )
}
fn owned(p: &Path, m: &Spec) -> bool {
    fs::read_to_string(p.join(".kittix")).is_ok_and(|v| v == m.sha256)
}
fn complete(p: &Path, m: &Spec) -> bool {
    m.files.iter().all(|f| p.join(f).exists())
}
fn plain(p: &Path) -> Result<()> {
    ensure!(
        p.symlink_metadata()?.file_attributes() & 0x400 == 0,
        "Unexpected link"
    );
    Ok(())
}
fn check(m: &Spec, size: u64, hash: Sha256) -> Result<()> {
    ensure!(
        size == m.bytes && format!("{:x}", hash.finalize()) == m.sha256,
        "Component verification failed"
    );
    Ok(())
}
fn fetch(m: &Spec, dest: &Path, progress: &AtomicUsize) -> Result<()> {
    let curl = PathBuf::from(env::var_os("SystemRoot").context("Missing Windows directory")?)
        .join(r"System32\curl.exe");
    let mut out = fs::File::create_new(dest)?;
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
            "20",
            "--max-time",
            "900",
            "--url",
            &m.url,
        ])
        .creation_flags(0x08000000)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let read = (|| -> Result<()> {
        let mut pipe = child.stdout.take().unwrap();
        let mut buf = [0; 65536];
        let mut count = 0;
        let mut hash = Sha256::new();
        loop {
            let n = pipe.read(&mut buf)?;
            if n == 0 {
                break;
            }
            count += n as u64;
            ensure!(count <= m.bytes, "Oversized download");
            hash.update(&buf[..n]);
            out.write_all(&buf[..n])?;
            progress.store((count * 90 / m.bytes) as usize, Ordering::Relaxed);
        }
        check(m, count, hash)
    })();
    if read.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    ensure!(
        status.success(),
        "Download failed. Check your connection and try again."
    );
    read
}
fn unpack(k: Kind, archive: &Path, stage: &Path, progress: &AtomicUsize) -> Result<()> {
    let m = k.spec();
    if k == Themes {
        fs::rename(archive, stage.join("themes.json"))?;
    } else {
        let mut z = zip::ZipArchive::new(fs::File::open(archive)?)?;
        let len = z.len();
        for i in 0..len {
            let mut f = z.by_index(i)?;
            ensure!(!f.is_symlink(), "Unexpected link");
            let file = f.enclosed_name().context("Unsafe path")?;
            let name = file.strip_prefix(&m.prefix)?;
            if f.is_dir() {
                continue;
            }
            let dest = stage.join(name);
            fs::create_dir_all(dest.parent().unwrap())?;
            let mut target = fs::File::create_new(dest)?;
            std::io::copy(&mut f, &mut target)?;
            progress.store(90 + 9 * (i + 1) / len, Ordering::Relaxed);
        }
    }
    ensure!(complete(stage, m), "Incomplete component");
    fs::write(stage.join(".kittix"), &m.sha256)?;
    Ok(())
}
pub fn install(k: Kind, progress: &AtomicUsize) -> Result<()> {
    progress.store(0, Ordering::Relaxed);
    if k.available() {
        progress.store(100, Ordering::Relaxed);
        return Ok(());
    }
    let root = store()?;
    fs::create_dir_all(&root)?;
    plain(&root)?;
    let dest = k.dir()?;
    ensure!(!dest.exists(), "Component folder already exists");
    let temp = root.join(format!(
        ".{}-{}-{}",
        k.spec().id,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    fs::create_dir(&temp)?;
    let result = (|| -> Result<()> {
        let archive = temp.join("payload");
        let stage = temp.join("verified");
        fs::create_dir(&stage)?;
        fetch(k.spec(), &archive, progress)?;
        unpack(k, &archive, &stage, progress)?;
        fs::rename(stage, dest)?;
        progress.store(100, Ordering::Relaxed);
        Ok(())
    })();
    let _ = fs::remove_dir_all(temp);
    result
}
pub fn remove(k: Kind) -> Result<()> {
    ensure!(!k.spec().required, "Playback is required");
    remove_owned(k)
}
pub(crate) fn remove_owned(k: Kind) -> Result<()> {
    let dir = k.dir()?;
    plain(&store()?)?;
    plain(&dir)?;
    ensure!(
        owned(&dir, k.spec()),
        "External installation left untouched"
    );
    let temp = store()?.join(format!(".removing-{}-{}", k.spec().id, std::process::id()));
    fs::rename(&dir, &temp)?;
    if let Err(e) = fs::remove_dir_all(&temp) {
        let _ = fs::rename(&temp, &dir);
        return Err(e.into());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_integrity() {
        for k in [Playback, Media, Themes] {
            let m = k.spec();
            assert!(m.url.starts_with("https://"));
            assert_eq!(m.sha256.len(), 64);
            assert_eq!(m.required, k == Playback);
            assert!(check(m, m.bytes, Sha256::new()).is_err());
        }
        let bytes = include_bytes!("../components/themes-v1.json");
        check(
            Themes.spec(),
            bytes.len() as _,
            Sha256::new_with_prefix(bytes),
        )
        .unwrap();
        assert!(remove(Playback).is_err());
    }
}
