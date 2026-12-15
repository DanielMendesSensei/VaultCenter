#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod desktop;
fn main() {
    if std::env::args_os()
        .skip(1)
        .eq([std::ffi::OsStr::new("--version")])
    {
        println!("vaultcenter-desktop {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    desktop::start();
}
