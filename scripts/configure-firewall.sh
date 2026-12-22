#!/bin/bash
set -euo pipefail
wan=$(ip -4 route show default | awk 'NR==1 {print $5}')
[[ $wan =~ ^[a-zA-Z0-9_.-]+$ ]]
rules=$(mktemp)
trap 'rm -f "$rules"' EXIT
if nft list table ip vipee >/dev/null 2>&1; then
 nft list table ip vipee | grep -q 'comment "VipeeVPN managed"' || exit 1
 echo 'delete table ip vipee' >> "$rules"
fi
cat >> "$rules" <<EOF
table ip vipee {
 comment "VipeeVPN managed"
 chain forward {
 type filter hook forward priority -5; policy accept;
 iifname "vipee0" ip saddr != 10.77.0.0/24 drop
 iifname "vipee0" ip daddr { 0.0.0.0/8, 10.0.0.0/8, 100.64.0.0/10, 127.0.0.0/8, 169.254.0.0/16, 172.16.0.0/12, 192.168.0.0/16, 224.0.0.0/3 } drop
 iifname "vipee0" oifname "$wan" accept
 iifname "vipee0" drop
 oifname "vipee0" ct state established,related accept
 oifname "vipee0" drop
 }
 chain input {
 type filter hook input priority -5; policy accept;
 iifname "vipee0" drop
 }
 chain postrouting {
 type nat hook postrouting priority srcnat; policy accept;
 ip saddr 10.77.0.0/24 oifname "$wan" masquerade
 }
}
EOF
nft -c -f "$rules"
nft -f "$rules"
