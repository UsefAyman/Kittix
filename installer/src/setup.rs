use super::*;
use std::os::windows::fs::MetadataExt;
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Programs, SHGetKnownFolderPath, KF_FLAG_DEFAULT,
};
const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Kittix";
const FILES: &str = include_str!(concat!(env!("OUT_DIR"), "/installed.txt"));
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(owner: usize, msg: *const u16, title: *const u16, flags: u32) -> i32;
}
pub fn dialog(s: &str, ask: bool) -> bool {
    unsafe {
        MessageBoxW(
            0,
            HSTRING::from(s).as_ptr(),
            HSTRING::from("Kittix Setup").as_ptr(),
            if ask { 0x124 } else { 0x40 },
        ) == 6
    }
}
fn shortcut(desktop: bool) -> Result<PathBuf> {
    unsafe {
        let path = SHGetKnownFolderPath(
            if desktop {
                &FOLDERID_Desktop
            } else {
                &FOLDERID_Programs
            },
            KF_FLAG_DEFAULT,
            None,
        )?;
        let dir = path.to_string();
        CoTaskMemFree(Some(path.0.cast()));
        Ok(PathBuf::from(dir?).join("Kittix.lnk"))
    }
}
pub fn root() -> Result<PathBuf> {
    Ok(
        PathBuf::from(env::var_os("LOCALAPPDATA").context("LOCALAPPDATA unavailable")?)
            .join(r"Programs\Kittix"),
    )
}
pub fn install(desktop: bool, assoc: bool, tools: bool, menu: bool) -> Result<()> {
    let dir = root()?;
    let exe = dir.join("Kittix.exe");
    let uninstall = dir.join("Uninstall.exe");
    let start = shortcut(false)?;
    ensure!(
        !FILES.is_empty(),
        "Setup has no payload. Build with package.ps1."
    );
    ensure!(
        !dir.exists() && !start.exists(),
        "Kittix already exists. Uninstall the previous version or choose the portable ZIP."
    );
    if desktop {
        ensure!(
            !shortcut(true)?.exists(),
            "A desktop shortcut already exists."
        )
    }
    ensure!(
        RegKey::predef(HKEY_CURRENT_USER).open_subkey(KEY).is_err(),
        "Kittix is already registered in Installed apps."
    );
    wizard::dependencies(tools)?;
    extract(&dir)?;
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let entry = user.create_subkey(KEY)?.0;
    entry.set_value(
        "UninstallString",
        &format!("\"{}\" --uninstall", uninstall.display()),
    )?;
    entry.set_value("DisplayName", &"Kittix")?;
    entry.set_value("DisplayVersion", &env!("CARGO_PKG_VERSION"))?;
    entry.set_value("DisplayIcon", &exe.to_string_lossy().as_ref())?;
    entry.set_value("InstallLocation", &dir.to_string_lossy().as_ref())?;
    for flag in ["NoModify", "NoRepair"] {
        entry.set_value(flag, &1u32)?;
    }
    for desk in [false, true] {
        if desk && !desktop {
            continue;
        }
        let dest = shortcut(desk)?;
        shortcuts(&exe, &dest)?;
        entry.set_raw_value(
            if desk { "DesktopLink" } else { "StartLink" },
            &winreg::RegValue {
                vtype: REG_BINARY,
                bytes: fs::read(dest)?.into(),
            },
        )?;
    }
    if menu {
        associations::set_menu(&exe, true)?;
    }
    if assoc {
        associations::register(&exe)?;
    }

    Ok(())
}
fn unregister(user: &RegKey, exe: &Path) -> Result<()> {
    let Ok(classes) = user.open_subkey_with_flags(r"Software\Classes", KEY_READ | KEY_WRITE) else {
        return Ok(());
    };
    for (kind, _, _) in associations::GROUPS {
        let cmd = classes
            .open_subkey(format!(r"Kittix.{kind}\shell\open\command"))
            .and_then(|k| k.get_value::<String, _>(""));
        if cmd.is_ok_and(|v| v != associations::command(exe)) {
            return Ok(());
        }
    }
    let Ok(cap) = user.open_subkey(associations::CAP) else {
        return Ok(());
    };
    if cap.get_value::<String, _>("ApplicationIcon")? != format!("\"{}\",0", exe.display()) {
        return Ok(());
    }
    for (kind, exts, _) in associations::GROUPS {
        let id = format!("Kittix.{kind}");
        for ext in exts {
            if let Ok(k) =
                classes.open_subkey_with_flags(format!(r".{ext}\OpenWithProgids"), KEY_WRITE)
            {
                let _ = k.delete_value(&id);
            }
        }
        let _ = classes.delete_subkey_all(id);
    }
    if let Ok(reg) = user.open_subkey_with_flags(associations::REGISTERED, KEY_READ | KEY_WRITE) {
        if reg
            .get_value::<String, _>("Kittix")
            .is_ok_and(|v| v == associations::CAP)
        {
            reg.delete_value("Kittix")?;
        }
    }
    user.delete_subkey_all(associations::CAP)?;
    Ok(())
}
fn safe(root: &Path, rel: &str) -> Result<PathBuf> {
    let mut path = root.to_owned();
    for c in Path::new(rel).components() {
        ensure!(
            matches!(c, std::path::Component::Normal(_)),
            "Invalid package path"
        );
        path.push(c);
        if let Ok(m) = path.symlink_metadata() {
            ensure!(m.file_attributes() & 0x400 == 0, "Unexpected link")
        }
    }
    Ok(path)
}
pub fn uninstall() -> Result<()> {
    let root = root()?;
    let own = root.join("Uninstall.exe");
    let exe = root.join("Kittix.exe");
    ensure!(
        env::current_exe()? == own
            && !FILES.is_empty()
            && root.symlink_metadata()?.file_attributes() & 0x400 == 0,
        "Invalid uninstall location"
    );
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let entry = user.open_subkey(KEY)?;
    ensure!(
        entry.get_value::<String, _>("InstallLocation")? == root.to_string_lossy(),
        "Installation mismatch"
    );
    if !dialog("Close Kittix first. Remove Kittix and its shortcuts?\n\nYour settings and personal media will stay on this PC.",true){return Ok(())}
    use crate::components::Kind::{Media, Playback};
    let packs = [Media, Playback];
    if packs.iter().any(|k|k.managed()) && dialog("Remove components downloaded by Kittix too?\n\nPortable copies may still use them. External tools remain untouched.",true){
        for k in packs {if k.managed(){crate::components::remove_owned(k)?;}}
    }
    env::set_current_dir(root.parent().unwrap())?;
    let mut dirs = std::collections::BTreeSet::new();
    let paths = FILES
        .lines()
        .map(|line| safe(&root, line))
        .collect::<Result<Vec<_>>>()?;
    for path in paths {
        if path.try_exists()? {
            fs::remove_file(&path).with_context(|| {
                format!("Close Kittix and retry. Cannot remove {}", path.display())
            })?;
        }
        for d in path.ancestors().skip(1).take_while(|d| *d != root) {
            dirs.insert(d.to_owned());
        }
    }
    for d in dirs.iter().rev() {
        let _ = fs::remove_dir(d);
    }
    for (desk, key) in [(false, "StartLink"), (true, "DesktopLink")] {
        if let Ok(link) = entry.get_raw_value(key) {
            let dest = shortcut(desk)?;
            if fs::read(&dest).is_ok_and(|bytes| bytes == link.bytes) {
                fs::remove_file(dest)?
            }
        }
    }
    associations::set_menu(&exe, false)?;
    unregister(&user, &exe)?;
    // A running PE cannot be deleted. Move only this uninstaller into the user's temp directory.
    let temp = env::temp_dir().join(format!(
        "Kittix-uninstall-{}-{}.tmp",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    ensure!(!temp.exists(), "Temporary file conflict");
    fs::rename(&own, temp)?;
    user.delete_subkey_all(KEY)?;
    let _ = fs::remove_dir(root);
    dialog("Kittix has been removed.", false);
    Ok(())
}
#[test]
fn manifest_is_confined() {
    let p = Path::new("test");
    assert!(safe(p, "../unsafe").is_err());
    assert!(safe(p, r"C:\other").is_err());
    assert_eq!(
        safe(p, "vlc/example.dll").unwrap(),
        p.join("vlc/example.dll")
    );
}
