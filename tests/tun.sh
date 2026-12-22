#!/bin/bash
set -eu
if [[ ${1:-} != inside ]]; then
 exec unshare -Urn bash "$0" inside
fi
ip link set lo up

dir=$(mktemp -d)
bash scripts/generate-certificates.sh "$dir/keys"
cd "$dir/keys"
"$CARGO_TARGET_DIR/release/vipee-server" &
pid=$!
trap 'kill "$pid" || true' EXIT
sleep 0.4
"$CARGO_TARGET_DIR/release/examples/probe"
