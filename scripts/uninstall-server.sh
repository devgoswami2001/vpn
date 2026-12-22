#!/bin/bash
set -euo pipefail
state=/var/lib/vipee-install
[[ $EUID == 0 && -f $state/owned ]]
if [[ -e /etc/systemd/system/vipeevpn.service ]]; then systemctl disable --now vipeevpn; fi
if nft list table ip vipee 2>/dev/null | grep -q 'comment "VipeeVPN managed"'; then nft delete table ip vipee; fi
if [[ $(cat "$state/forward") == 0 ]]; then sysctl -w net.ipv4.ip_forward=0; fi
rm -f /etc/systemd/system/vipeevpn.service /usr/local/bin/vipee-server /usr/local/sbin/vipee-firewall /etc/vipee/{server,ca,server-key}.der
systemctl daemon-reload
if id vipee &>/dev/null; then userdel vipee; fi
rmdir /etc/vipee || true
mv "$state" "/var/lib/vipee-retired-$(date +%s)"
echo 'Private credentials retained in root-only retired directory. Dependencies retained.'
