//! `vice.exe`: asks the few things that matter, prepares the title's shaders
//! once, and starts the engine (`engine\vodka.exe`).
#![windows_subsystem = "windows"]

#[cfg(windows)]
mod art;
#[cfg(windows)]
mod choices;
#[cfg(windows)]
mod engine;
#[cfg(windows)]
mod start;
#[cfg(windows)]
mod system;
#[cfg(windows)]
mod window;

#[cfg(windows)]
fn main() {
    window::open();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("vice.exe is a Windows program");
}
