#[cfg(target_os = "linux")]
mod gateway;
#[cfg(target_os = "linux")]
fn main() -> anyhow::Result<()> {
    gateway::run()
}
#[cfg(not(target_os = "linux"))]
fn main() {
    panic!("Requires Linux TUN")
}
