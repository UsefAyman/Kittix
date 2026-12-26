use std::{env, fs, path::PathBuf, process::Command};
include!("src/logo.rs");
fn dib(n: u32, kind: usize) -> Vec<u8> {
    let mut out = vec![];
    for v in [40, n, 2 * n, 0x00200001, 0, n * n * 4, 0, 0, 0, 0] {
        out.extend(v.to_le_bytes())
    }
    let stride = n.div_ceil(32) * 4;
    let mut mask = vec![0; (stride * n) as usize];
    for y in 0..n {
        for x in 0..n {
            let (u, v) = ((x * 16 / n) as usize, ((n - 1 - y) * 16 / n) as usize);
            let mut c = PIXELS[v].as_bytes()[u];
            if kind != 0 && u >= 7 && v >= 7 {
                let badge = if kind == 1 {
                    [
                        ".#######.",
                        "#bbbbbbb#",
                        "#bbwbbbb#",
                        "#bbwwbbb#",
                        "#bbwwwwb#",
                        "#bbwwbbb#",
                        "#bbwbbbb#",
                        "#bbbbbbb#",
                        ".#######.",
                    ]
                } else {
                    [
                        ".#######.",
                        "#ppppppp#",
                        "#ppwwwwp#",
                        "#ppwppwp#",
                        "#ppwppwp#",
                        "#pwwpwwp#",
                        "#pwwpwwp#",
                        "#ppppppp#",
                        ".#######.",
                    ]
                };
                let ink = badge[v - 7].as_bytes()[u - 7];
                if ink != b'.' {
                    c = ink
                }
            }
            let argb: u32 = match c {
                b'#' => 0xff191929,
                b'g' => 0xffffba68,
                b'w' => 0xffffe7ad,
                b'o' => 0xffd27346,
                b't' => 0xff183538,
                b'm' => 0xff91f1ce,
                b'b' => 0xff23648c,
                b'p' if kind == 2 => 0xff9f3863,
                b'p' => 0xffff9b87,
                _ => {
                    mask[(y * stride + x / 8) as usize] |= 128 >> (x % 8);
                    0
                }
            };
            out.extend(argb.to_le_bytes());
        }
    }
    out.extend(mask);
    out
}
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let folder = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!(
        "cargo:rerun-if-changed={}/src/logo.rs",
        if env!("CARGO_PKG_NAME") == "moonreel" {
            "."
        } else {
            ".."
        }
    );
    println!("cargo:rerun-if-env-changed=MOONREEL_MANIFEST");
    if env!("CARGO_PKG_NAME") != "moonreel" {
        println!("cargo:rerun-if-changed=../build.rs");
        let files = env::var_os("MOONREEL_MANIFEST")
            .map(|p| fs::read_to_string(p).unwrap())
            .unwrap_or_default();
        fs::write(folder.join("installed.txt"), files).unwrap();
    }
    for (kind, file) in ["Moonreel.ico", "Video.ico", "Audio.ico"]
        .iter()
        .enumerate()
    {
        let ico = folder.join(file);
        let mut head = vec![0, 0, 1, 0, 5, 0];
        let mut data = vec![];
        for n in [16, 32, 48, 64, 256] {
            let bytes = dib(n, kind);
            head.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
            head.extend((bytes.len() as u32).to_le_bytes());
            head.extend((86 + data.len() as u32).to_le_bytes());
            data.extend(bytes)
        }
        head.extend(data);
        fs::write(&ico, head).unwrap();
    }
    let rc = folder.join("moon.rc");
    let res = folder.join("moon.res");
    let version = env!("CARGO_PKG_VERSION");
    let numbers = version.replace('.', ",");
    let product = if env!("CARGO_PKG_NAME") == "moonreel" {
        "Moonreel"
    } else {
        "Moonreel Setup"
    };
    fs::write(
        &rc,
        format!(
            r#"1 ICON "{0}/Moonreel.ico"
2 ICON "{0}/Video.ico"
3 ICON "{0}/Audio.ico"
1 VERSIONINFO
FILEVERSION {numbers},0
PRODUCTVERSION {numbers},0
FILEOS 0x40004
FILETYPE 1
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904B0"
  BEGIN
   VALUE "FileDescription", "{product}\0"
   VALUE "ProductName", "Moonreel\0"
   VALUE "ProductVersion", "{version}\0"
   VALUE "FileVersion", "{version}\0"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
"#,
            folder.display().to_string().replace('\\', "/")
        ),
    )
    .unwrap();
    let base =
        PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap()).join(r"Windows Kits\10\bin");
    let tool = fs::read_dir(base)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join(r"x64\rc.exe"))
        .filter(|f| f.exists())
        .max()
        .unwrap_or_else(|| "rc.exe".into());
    assert!(Command::new(tool)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res)
        .arg(rc)
        .status()
        .unwrap()
        .success());
    println!("cargo:rustc-link-arg={}", res.display());
}
