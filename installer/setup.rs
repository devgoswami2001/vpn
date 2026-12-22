use std::{fs, path::Path, process::Command};
fn main() -> std::io::Result<()> {
    let dst = Path::new(r"C:\Program Files\VipeeVPN");
    fs::create_dir(dst)?;
    for (name, data) in [
        (
            "vipee.exe",
            &include_bytes!("../target/release/vipee.exe")[..],
        ),
        (
            "vipee-client.exe",
            include_bytes!("../target/release/vipee-client.exe"),
        ),
        ("network.ps1", include_bytes!("../client/network.ps1")),
        (
            "client.toml",
            include_bytes!("../config/client.example.toml"),
        ),
        (
            "wintun.dll",
            include_bytes!("../target/vendor/wintun/bin/amd64/wintun.dll"),
        ),
        (
            "LICENSE.txt",
            include_bytes!("../target/vendor/wintun/LICENSE.txt"),
        ),
        ("setup.ps1", include_bytes!("setup.ps1")),
        ("uninstall.ps1", include_bytes!("uninstall.ps1")),
    ] {
        fs::write(dst.join(name), data)?;
    }
    let result = Command::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe")
        .current_dir(dst)
        .args(["-NoProfile", "-File", "setup.ps1"])
        .status()?;
    if !result.success() {
        return Err(std::io::Error::other(
            "Installation incomplete. Inspect setup.ps1 and service state.",
        ));
    }
    println!("Provision client.der, client-key.der and ca.der before connecting.");
    Ok(())
}
