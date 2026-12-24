//! Puts the icon, the version and the manifest (`assets/vice.rc`) into
//! `vice.exe`, with the Windows SDK's resource compiler: the one `RC` names,
//! else the newest one installed.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-env-changed=RC");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets it")).join("vice.res");
    let version = env!("CARGO_PKG_VERSION");
    let numbers = version.replace('.', ",") + ",0";
    let run = Command::new(compiler())
        .args([
            "/nologo",
            "/n",
            "/d",
            &format!("NUMBERS={numbers}"),
            "/d",
            &format!("VERSION={version}"),
            "/fo",
        ])
        .arg(&out)
        .arg("vice.rc")
        .current_dir("assets")
        .output();
    match run {
        Ok(run) if run.status.success() => println!("cargo:rustc-link-arg-bins={}", out.display()),
        Ok(run) => panic!("rc.exe: {}", String::from_utf8_lossy(&run.stdout)),
        Err(error) => panic!("rc.exe of the Windows SDK did not start: {error}. Name it in RC."),
    }
}

fn compiler() -> PathBuf {
    if let Some(named) = std::env::var_os("RC") {
        return named.into();
    }
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let versions = std::fs::read_dir(kits).into_iter().flatten().flatten();
    let found = versions
        .map(|v| v.path().join(r"x64\rc.exe"))
        .filter(|rc| rc.is_file());
    found.max().unwrap_or_else(|| "rc.exe".into())
}
