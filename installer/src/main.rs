#![windows_subsystem = "windows"]
#[path = "../../src/associations.rs"]
#[allow(dead_code)]
mod associations;
#[path = "../../src/components.rs"]
#[allow(dead_code)]
mod components;
#[path = "../../src/formats.rs"]
#[allow(dead_code)]
mod formats;
#[path = "../../src/glyph.rs"]
mod glyph;
#[path = "../../src/logo.rs"]
mod logo;
#[path = "../../src/pixel.rs"]
mod pixel;
mod setup;
mod wizard;
// A local per-user installer. The portable ZIP follows the executable.
use anyhow::{ensure, Context, Result};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};
use windows::{
    core::{Interface, HSTRING},
    Win32::{
        System::Com::*,
        UI::Shell::{IShellLinkW, ShellLink},
    },
};
use winreg::{enums::*, RegKey};

fn extract(to: &Path) -> Result<()> {
    ensure!(!to.exists(), "Destination already exists: {}", to.display());
    let mut zip = zip::ZipArchive::new(fs::File::open(env::current_exe()?)?)?;
    let parent = to.parent().context("No target parent")?;
    fs::create_dir_all(parent)?;
    let stage = parent.join(format!(".kittix-stage-{}", std::process::id()));
    fs::create_dir(&stage)?;
    let result = unpack(&stage, &mut zip).and_then(|_| {
        ensure!(!to.exists(), "Destination already exists");
        fs::rename(&stage, to)?;
        Ok(())
    });
    if result.is_err() {
        let _ = fs::remove_dir_all(&stage);
    }
    result
}
fn unpack(to: &Path, zip: &mut zip::ZipArchive<fs::File>) -> Result<()> {
    for i in 0..zip.len() {
        let mut f = zip.by_index(i)?;
        let safe = f.enclosed_name().context("Invalid archive path")?;
        ensure!(!f.is_symlink(), "Unexpected link");
        let dst = to.join(safe);
        if f.is_dir() {
            fs::create_dir_all(&dst)?;
            continue;
        }
        fs::create_dir_all(dst.parent().unwrap())?;
        let mut out = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dst)?;
        io::copy(&mut f, &mut out)?;
    }
    // The installer prefix contains the version-specific uninstall manifest.
    // Only Setup installations need this file. Keep portable archives clean.
    let prefix = zip.offset();
    ensure!(prefix > 0, "Missing setup prefix");
    let mut stub = io::Read::take(fs::File::open(env::current_exe()?)?, prefix);
    let mut out = fs::File::create_new(to.join("Uninstall.exe"))?;
    ensure!(
        io::copy(&mut stub, &mut out)? == prefix,
        "Truncated uninstaller"
    );
    drop(out);
    for file in [
        "Kittix.exe",
        "Uninstall.exe",
        "Video.ico",
        "Audio.ico",
        "THIRD-PARTY.txt",
    ] {
        ensure!(to.join(file).is_file(), "Archive missing {file}");
    }
    Ok(())
}
fn shortcuts(exe: &Path, link: &Path) -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let shortcut: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        shortcut.SetPath(&HSTRING::from(exe.as_os_str()))?;
        let file: IPersistFile = shortcut.cast()?;
        file.Save(&HSTRING::from(link.as_os_str()), true)?;
        drop(file);
        drop(shortcut);
        CoUninitialize();
    }
    Ok(())
}
fn run() -> Result<()> {
    match env::args_os().nth(1) {
        Some(a) if a == "--extract-only" => extract(&PathBuf::from(
            env::args_os().nth(2).context("Missing target directory")?,
        )),
        Some(a) if a == "--uninstall" => setup::uninstall(),
        None if env::current_exe()?
            .file_name()
            .is_some_and(|s| s.eq_ignore_ascii_case("Uninstall.exe")) =>
        {
            setup::uninstall()
        }
        None => wizard::run(),
        _ => anyhow::bail!("Unexpected argument"),
    }
}
fn main() {
    if let Err(e) = run() {
        if !env::args_os().any(|a| a == "--extract-only") {
            setup::dialog(&format!("Setup stopped. {e:#}"), false);
        }
        std::process::exit(1)
    }
}
