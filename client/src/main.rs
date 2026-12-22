#[cfg(windows)]
mod service;
#[cfg(windows)]
fn main() -> anyhow::Result<()> {
    service::dispatch()
}
#[cfg(not(windows))]
fn main() {
    panic!("Requires Windows")
}
