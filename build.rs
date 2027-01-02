#[path = "src/mark.rs"]
mod logo;
use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=src/mark.rs");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "windows" {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let sizes = [16u32, 20, 24, 32, 40, 48, 64, 128, 256];
    let mut ico = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut data = Vec::new();
    for n in sizes {
        let mask = n.div_ceil(32) * 4 * n;
        let len = n * n * 4 + mask;
        let offset = 6 + 16 * sizes.len() as u32 + data.len() as u32;
        // In an ICO directory the byte 0 denotes a 256-pixel side.
        ico.extend_from_slice(&[n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        ico.extend_from_slice(&(40 + len).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        for x in [40, n, n * 2, 0x00200001, 0, len, 0, 0, 0, 0] {
            data.extend_from_slice(&x.to_le_bytes());
        }
        for line in logo::mark(n as usize).chunks_exact(n as usize * 4).rev() {
            for c in line.chunks_exact(4) {
                data.extend_from_slice(&[c[2], c[1], c[0], c[3]]);
            }
        }
        data.resize(data.len() + mask as usize, 0);
    }
    ico.extend_from_slice(&data);
    fs::write(out.join("app.ico"), ico).unwrap();
    fs::write(
        out.join("app.rc"),
        r#"
1 ICON "app.ico"
1 VERSIONINFO
 FILEVERSION 0,6,0,0
 PRODUCTVERSION 0,6,0,0
 FILETYPE 1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "FileDescription", "WinTapo - Tapo Cameras for Windows\0"
      VALUE "ProductName", "WinTapo\0"
      VALUE "FileVersion", "0.6.0\0"
      VALUE "ProductVersion", "0.6.0\0"
      VALUE "InternalName", "WinTapo\0"
      VALUE "OriginalFilename", "WinTapo.exe\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#,
    )
    .unwrap();
    if env::var("TARGET").unwrap().ends_with("-msvc") {
        let res = Command::new("rc.exe")
            .current_dir(&out)
            .args(["/nologo", "/fo", "app.res", "app.rc"])
            .status();
        if res.is_ok_and(|v| v.success()) {
            println!("cargo:rustc-link-arg={}", out.join("app.res").display());
        }
    } else {
        let res = Command::new("windres")
            .current_dir(&out)
            .args(["-i", "app.rc", "-o", "app.o"])
            .status();
        if res.is_ok_and(|v| v.success()) {
            println!("cargo:rustc-link-arg={}", out.join("app.o").display());
        }
        if env::var("TARGET").unwrap().ends_with("gnullvm") {
            println!("cargo:rerun-if-env-changed=WINTAPO_MINGW");
            println!("cargo:rerun-if-env-changed=SOROT_MINGW");
            if let Some(root) = env::var_os("WINTAPO_MINGW").or_else(|| env::var_os("SOROT_MINGW"))
            {
                let libs = PathBuf::from(root).join("x86_64-w64-mingw32/lib");
                // Prefer static LLVM runtime archives even when cc requests -lc++.
                for name in ["libc++.a", "libunwind.a"] {
                    fs::copy(libs.join(name), out.join(name)).unwrap();
                }
                println!("cargo:rustc-link-search=native={}", out.display());
                println!("cargo:rustc-link-arg=-lunwind");
            }
            println!("cargo:rustc-link-arg=-static");
        }
    }
}
