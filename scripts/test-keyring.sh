#!/usr/bin/env bash
# No caller session bus, keyring, profiles, or user files are inherited.
set -euo pipefail
umask 077
bin=$(realpath "$1")
test_dir=$(mktemp -d /tmp/vaultcenter-keyring.XXXXXXXX)
trap 'rm -rf -- "$test_dir"' EXIT
mkdir -m700 "$test_dir/runtime"
env -i HOME="$test_dir" LANG=C.UTF-8 PATH=/usr/bin:/bin XDG_RUNTIME_DIR="$test_dir/runtime" \
  AWS_EC2_METADATA_DISABLED=true dbus-run-session -- /bin/bash -euc '
    cd "$HOME"
    head -c 32 /dev/urandom | base64 | tr -d "\n" | gnome-keyring-daemon --unlock --components=secrets >/dev/null
    exec /usr/bin/python3 "$1" "$2"
  ' test-keyring "$(realpath "$(dirname "$0")/test-keyring.py")" "$bin"
