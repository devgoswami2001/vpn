#![windows_subsystem = "windows"]
#[cfg(windows)]
mod app;
#[cfg(windows)]
fn main() -> eframe::Result {
    app::launch()
}
#[cfg(not(windows))]
fn main() {}
