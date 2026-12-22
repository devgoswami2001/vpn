# VipeeVPN

Experimental IPv4 tunnel for an isolated lab. Do not rely on it for privacy. Read [security limitations](SECURITY.md), [deployment](docs/DEPLOYMENT.md), [VTP](docs/PROTOCOL.md) and [test results](docs/TEST_REPORT.md) first.

The workspace contains the Quinn/Rustls transport, a native Ubuntu TUN server, Windows Wintun service and egui controller. The controller requests service start and stop through Windows Service Control Manager and reads a restricted status file. Packet data never passes through the GUI. The service owns gateway pinning, DNS, split default routes and Windows Firewall rules. The server reserves one lease per connection, validates upstream sources and uses destination addresses for return traffic. A 32-session semaphore limits concurrent handshakes and sessions. QUIC datagram queues are 256 KiB each per connection.

Run `cargo test --locked` from this folder. Windows x64 release artifacts are in target/release. The Linux x64 release executable is vipee-server in this folder. No credentials are bundled.
