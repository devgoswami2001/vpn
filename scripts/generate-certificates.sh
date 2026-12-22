#!/usr/bin/env bash
set -euo pipefail
umask 077
mkdir "${1:?provide a new private directory}"
cd "$1"
openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -keyout ca.key -out ca.pem -days 1825 -subj /CN=VipeeRoot -addext basicConstraints=critical,CA:TRUE -addext keyUsage=critical,keyCertSign
openssl x509 -in ca.pem -outform DER -out ca.der
issue(){
 openssl req -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -keyout "$1.key" -out "$1.csr" -subj "/CN=$1"
 openssl pkcs8 -topk8 -nocrypt -in "$1.key" -outform DER -out "$1-key.der"
 printf 'basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\nextendedKeyUsage=%sAuth\nsubjectAltName=DNS:%s\n' "$1" "$2" > "$1.ext"
 openssl x509 -req -in "$1.csr" -CA ca.pem -CAkey ca.key -CAcreateserial -days 90 -extfile "$1.ext" -outform DER -out "$1.der"
}
issue server vpn.vipee.network
issue client device.local
