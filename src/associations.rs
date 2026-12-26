//! Per-user capabilities. Windows owns UserChoice.
use crate::formats::{AUDIO, VIDEO};
use std::{io, path::Path};
use winreg::{enums::*, RegKey};
pub const CAP: &str = r"Software\Kittix\Capabilities";
pub const REGISTERED: &str = r"Software\RegisteredApplications";
pub const GROUPS: [(&str, &[&str], i32); 2] = [("Video", VIDEO, 2), ("Audio", AUDIO, 3)];
pub const FORMAT_COUNT: usize = VIDEO.len() + AUDIO.len();
pub fn default_label() -> String {
    "Choose default video and audio formats".into()
}
pub fn command(exe: &Path) -> String {
    format!("\"{}\" \"%1\"", exe.display())
}
#[allow(dead_code)]
pub fn register(exe: &Path) -> io::Result<()> {
    register_selection(exe, &[true; FORMAT_COUNT])
}
pub fn register_selection(exe: &Path, selected: &[bool; FORMAT_COUNT]) -> io::Result<()> {
    if !selected.contains(&true) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut flags = selected.iter();
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let cap = user.create_subkey(CAP)?.0;
    cap.set_value("ApplicationName", &"Kittix")?;
    cap.set_value(
        "ApplicationDescription",
        &"Play local movies, episodes and audio in Kittix.",
    )?;
    cap.set_value("ApplicationIcon", &format!("\"{}\",0", exe.display()))?;
    let types = cap.create_subkey("FileAssociations")?.0;
    let classes = user.create_subkey(r"Software\Classes")?.0;
    for (kind, extensions, icon) in GROUPS {
        let id = format!("Kittix.{kind}");
        let group = flags.as_slice()[..extensions.len()].contains(&true);
        if group {
            let class = classes.create_subkey(&id)?.0;
            class.set_value("", &format!("Kittix {kind}"))?;
            class
                .create_subkey("DefaultIcon")?
                .0
                .set_value("", &format!("\"{}\",-{icon}", exe.display()))?;
            class
                .create_subkey(r"shell\open\command")?
                .0
                .set_value("", &command(exe))?;
        }
        for ext in extensions {
            let suffix = format!(".{ext}");
            if !*flags.next().unwrap() {
                // Filter only Kittix's own capabilities. Keep existing Open With entries
                // and all Windows user choices intact.
                if types.get_value::<String, _>(&suffix).is_ok_and(|v| v == id) {
                    types.delete_value(&suffix)?;
                }
                continue;
            }
            types.set_value(&suffix, &id)?;
            classes
                .create_subkey(format!(r"{suffix}\OpenWithProgids"))?
                .0
                .set_value(&id, &"")?;
        }
    }
    user.create_subkey(REGISTERED)?
        .0
        .set_value("Kittix", &CAP)?;
    unsafe { SHChangeNotify(0x08000000, 0, 0, 0) }
    Ok(())
}
#[link(name = "shell32")]
extern "system" {
    fn SHChangeNotify(event: i32, flags: u32, item1: usize, item2: usize);
}
pub fn choose(exe: &Path) -> io::Result<()> {
    std::process::Command::new(exe)
        .arg("--choose-defaults")
        .spawn()?;
    Ok(())
}
#[test]
fn unique_formats() {
    let mut seen = std::collections::HashSet::new();
    for (_, exts, _) in GROUPS {
        for ext in exts {
            assert!(crate::formats::supported(ext) && seen.insert(ext));
        }
    }
    assert_eq!(seen.len(), FORMAT_COUNT);
    assert_eq!(
        command(Path::new("Path with spaces")),
        r#""Path with spaces" "%1""#
    );
}
