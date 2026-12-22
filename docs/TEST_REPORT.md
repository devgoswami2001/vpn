# Validation and performance

Windows x64 cargo test --locked passed four tests. The authenticated test used real UDP loopback, mTLS, lease and MTU negotiation and one IPv4 datagram. Wrong hostname and foreign client cases returned errors. Negative tests do not assert specific TLS alerts. Parser checks include spoofed source, truncation, invalid TTL and a deterministic 50,000-input corpus. No coverage-guided fuzzing performed.

Ubuntu 24.04 WSL2 passed the three network tests and generated certificates. The release server answered 1,000 sequential 28-byte ICMP echo requests through actual TUN in an isolated network namespace. Lease 10.77.0.2, MTU 1150, session setup 2.764 ms, mean RTT 140.668 microseconds. Single local run, no WAN, forwarding or NAT. Reproduce from Linux project root

```sh
export CARGO_TARGET_DIR="$HOME/vipee-target"
cargo build --locked --release -p vipee-server
cargo build --locked --release --example probe
bash tests/tun.sh
```

Windows release build and installer compilation passed. PowerShell and Bash syntax checks passed. No installer execution or live network changes. Earlier build errors were corrected. No outstanding failed automated tests.

## Pending acceptance tests

1. In disposable VMs follow DEPLOYMENT.md. Compare public IPv4 from a browser and curl.exe -4 against an independently controlled IP echo endpoint before, during and after. Verify server egress. Test ping, HTTPS, WebSockets, DNS over UDP and TCP, streaming and a large download with verified checksum.
2. Capture every physical interface with Wireshark. After bootstrap only encrypted gateway traffic should appear for test applications. Run Resolve-DnsName with unique test names, curl.exe -6 and direct UDP probes. Fail on physical DNS, IPv6 or other bypass traffic. Repeat with a second adapter and pre-existing TCP connections.
3. Keep probes running through server shutdown, adapter removal, Wi-Fi change, sleep, resume and forced service termination. Check for leaks throughout and fresh authenticated sessions on recovery. Compare route, DNS, firewall and adapter snapshots after explicit disconnect, crash recovery, reboot and uninstall.
4. Run ping.exe -4 -f -l 1122 against a controlled reachable host and repeat with 1123. Verify MTU handling and no hangs. Test simultaneous devices, expired certificates, absent certificates, repeated malformed control exchanges and sustained parser fuzzing.
5. Run iperf3 against a controlled host through the tunnel for 60 seconds each direction with TCP and UDP. Compare with baseline. Sample process working sets and CPU in Performance Monitor at idle and under load. Repeat for 24 hours, tracking reconnects, latency percentiles, memory growth and loss. No throughput, CPU, RAM, stability or WAN performance targets verified.
