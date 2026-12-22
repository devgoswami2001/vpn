# Disposable lab only

Use an isolated Ubuntu x86-64 VM and Windows x64 VM with console access and snapshots. Review SECURITY.md. These scripts are untested on installed systems. Keep SSH and production websites outside this test. Ensure the endpoint resolves directly to your authorized lab gateway, UDP 443 is reachable, and 10.77.0.0/24 is free. Inspect existing routes, nftables policy, forwarding and UDP sockets before making changes. TCP 443 is independent.

## Ubuntu

Use Ubuntu 24.04 with systemd, /dev/net/tun, iproute2 and a recent stable Rust toolchain. From the project root run

```sh
cargo build --locked --release -p vipee-server
cp target/release/vipee-server ./vipee-server
sudo bash scripts/install-server.sh
sudo systemctl status vipeevpn
sudo ss -lunp 'sport = :443'
sudo nft list table ip vipee
ip addr show vipee0
```

The installer creates a dedicated account and protected keys under /var/lib/vipee-install/keys. The unit applies the scoped firewall and forwarding on start. Check journalctl -u vipeevpn on failure. If the port is busy, leave the existing listener intact. To roll back run `sudo bash scripts/uninstall-server.sh` after confirming the previous forwarding value is still appropriate. Dependencies and root-only retired credentials remain. Check forwarding and previously active services after removal.

## Windows

Use Rust MSVC x64 and Visual Studio C++ build tools. Rebuild with scripts/build-windows.ps1 in PowerShell. Inspect the scripts and run target/release/VipeeVPN-Setup.exe as administrator in the VM. It expects a fresh C:\Program Files\VipeeVPN directory and a policy that permits the reviewed PowerShell scripts. Do not weaken execution policy. Installation registers a manual service. Wintun loads and creates the adapter on connection. Transfer only ca.der, client.der and client-key.der over an authenticated private channel into the installation folder. Verify their ACLs with icacls and restrict access to SYSTEM and Administrators. Review client.toml and retain UDP 443. Launch vipee.exe as administrator and select Connect.

If connections fail, inspect Get-Service VipeeVPN, Get-NetRoute, Get-NetAdapter, Get-DnsClientServerAddress and the status file. Check certificate expiry, hostname, time, signed DLL and PowerShell policy. After a crash use elevated PowerShell from the installation folder

```powershell
Stop-Service VipeeVPN
.\network.ps1 Down
Get-NetFirewallRule -Group VipeeVPN-7b262c53 -ErrorAction SilentlyContinue
Get-NetRoute -DestinationPrefix 0.0.0.0/1,128.0.0.0/1 -ErrorAction SilentlyContinue
```

Compare routes and DNS with the snapshot. Wintun should remove the temporary adapter when its handles close. If it persists, inspect the device identity in Device Manager before removing only the VipeeVPN adapter. Leave other drivers alone. Close the GUI and run .\uninstall.ps1 elevated to unregister and remove binaries. Securely archive or remove retained credentials and the empty installation directory before reinstalling.
