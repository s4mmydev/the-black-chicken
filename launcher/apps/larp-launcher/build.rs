use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const MANIFEST_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0" xmlns:asmv3="urn:schemas-microsoft-com:asm.v3">
  <assemblyIdentity version="0.8.1.0" processorArchitecture="amd64" name="TheBlackChicken.Launcher" type="win32"/>
  <description>The Black Chicken Launcher</description>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <asmv3:application>
    <asmv3:windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2, PerMonitor</dpiAwareness>
    </asmv3:windowsSettings>
  </asmv3:application>
</assembly>
"#;

const RC_SOURCE: &str = r#"1 24 "lmb-launcher.manifest"
1 ICON "lmb-launcher.ico"

1 VERSIONINFO
FILEVERSION 0,8,1,0
PRODUCTVERSION 0,8,1,0
FILEFLAGSMASK 0x3f
FILEFLAGS 0x0
FILEOS 0x40004
FILETYPE 0x1
FILESUBTYPE 0x0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "The Black Chicken\0"
      VALUE "FileDescription", "The Black Chicken Launcher\0"
      VALUE "FileVersion", "0.8.1.0\0"
      VALUE "InternalName", "larp-launcher\0"
      VALUE "OriginalFilename", "larp-launcher.exe\0"
      VALUE "ProductName", "The Black Chicken\0"
      VALUE "ProductVersion", "0.8.1\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#;

fn compile_rc(out_dir: &Path, rc_path: &Path, res_path: &Path) -> Option<PathBuf> {
    // Try the newest Windows SDK rc.exe, llvm-rc (Linux cross-compile via xwin) or rc.exe on PATH.
    let mut tools: Vec<(std::ffi::OsString, bool)> = vec![
        ("llvm-rc".into(), true),
        ("rc.exe".into(), false),
    ];
    #[cfg(windows)]
    {
        let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
        let mut found: Vec<PathBuf> = fs::read_dir(kits)
            .into_iter()
            .flatten()
            .flatten()
            .map(|version| version.path().join("x64").join("rc.exe"))
            .filter(|exe| exe.is_file())
            .collect();
        found.sort();
        if let Some(newest) = found.pop() {
            tools.insert(0, (newest.into_os_string(), false));
        }
    }
    for (tool, llvm) in tools {
        let args = if llvm {
            vec![
                "/FO".to_string(),
                res_path.to_string_lossy().into_owned(),
                rc_path.to_string_lossy().into_owned(),
            ]
        } else {
            vec![
                "/nologo".to_string(),
                "/fo".to_string(),
                res_path.to_string_lossy().into_owned(),
                rc_path.to_string_lossy().into_owned(),
            ]
        };
        let ok = Command::new(&tool)
            .current_dir(out_dir)
            .args(&args)
            .status()
            .is_ok_and(|s| s.success());
        if ok && res_path.is_file() {
            return Some(res_path.to_path_buf());
        }
    }
    None
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=app-icon.ico");
    // Nothing in the parked supervisor may eagerly import the GUI graphics stack.
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg=delayimp.lib");
        for name in ["dxgi", "d3d12", "xinput1_4"] {
            println!("cargo:rustc-link-arg=/DELAYLOAD:{name}.dll");
        }
        if let Ok(out_dir) = env::var("OUT_DIR").map(PathBuf::from) {
            let manifest_path = out_dir.join("lmb-launcher.manifest");
            let ico_path = out_dir.join("lmb-launcher.ico");
            let rc_path = out_dir.join("lmb-launcher.rc");
            let res_path = out_dir.join("lmb-launcher.res");
            let _ = fs::write(&manifest_path, MANIFEST_XML);
            let _ = fs::write(&ico_path, include_bytes!("app-icon.ico"));
            let _ = fs::write(&rc_path, RC_SOURCE);
            if let Some(res) = compile_rc(&out_dir, &rc_path, &res_path) {
                println!("cargo:rustc-link-arg={}", res.display());
            }
        }
    }
}
