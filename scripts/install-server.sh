#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
source /etc/os-release
[[ $EUID == 0 && $ID == ubuntu && ${VERSION_ID%%.*} -ge 22 && -c /dev/net/tun && $(uname -m) == x86_64 ]]
state=/var/lib/vipee-install
if [[ ! -f $state/owned ]]; then
 for file in /etc/vipee /etc/systemd/system/vipeevpn.service /usr/local/bin/vipee-server /usr/local/sbin/vipee-firewall "$state"; do [[ ! -e $file ]] || exit 1; done
 if id vipee &>/dev/null || ip link show vipee0 &>/dev/null || [[ -n $(ip route show 10.77.0.0/24) ]]; then exit 1; fi
 if [[ -n $(ss -Hlun 'sport = :443') ]]; then echo 'UDP 443 busy'; exit 1; fi
 install -d -m 700 "$state"
 sysctl -n net.ipv4.ip_forward > "$state/forward"
 touch "$state/owned"
fi
if [[ -n $(ss -Hlun 'sport = :443') ]] && ! systemctl is-active --quiet vipeevpn; then exit 1; fi
if ! command -v nft >/dev/null || ! command -v openssl >/dev/null; then
 apt-get update
 apt-get install -y --no-upgrade --no-install-recommends iproute2 nftables openssl
fi
id vipee &>/dev/null || useradd --system --user-group --no-create-home --shell /usr/sbin/nologin vipee
install -d -o root -g vipee -m 750 /etc/vipee
if [[ ! -d $state/keys ]]; then bash scripts/generate-certificates.sh "$state/keys"; fi
install -m 640 -o root -g vipee "$state"/keys/{ca,server,server-key}.der /etc/vipee/
install -m 755 vipee-server /usr/local/bin/vipee-server
install -m 755 scripts/configure-firewall.sh /usr/local/sbin/vipee-firewall
install -m 644 deployment/vipeevpn.service /etc/systemd/system/
systemctl daemon-reload
systemctl enable vipeevpn
systemctl restart vipeevpn
for i in {1..20}; do
 if ss -Hlunp 'sport = :443' | grep -q vipee-server && ip link show vipee0 >/dev/null; then
 echo "vpn.vipee.network UDP 443. Transfer ca.der, client.der and client-key.der privately from $state/keys."
 exit 0
 fi
 sleep 1
done
echo 'Startup failed. Inspect journalctl -u vipeevpn and run uninstall-server.sh to roll back.'
exit 1
