#!/usr/bin/env bash
set -euo pipefail
dir=$(realpath "$(dirname "$0")")
exec bwrap --die-with-parent --unshare-all --clearenv \
  --setenv PATH /usr/bin:/bin --setenv LANG C.UTF-8 --setenv HOME /tmp/test \
  --setenv XDG_RUNTIME_DIR /tmp/test/runtime --ro-bind /usr /usr \
  --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
  --ro-bind /etc /etc --proc /proc --dev /dev --tmpfs /tmp \
  --ro-bind "$(realpath "$1")" /opt/vault --ro-bind "$(realpath "$2")" /opt/backup \
  --ro-bind "$dir/portable_s3.py" /opt/portable_s3.py \
  --ro-bind "$dir/test-portable-s3.py" /opt/test.py --chdir /tmp \
  -- /bin/bash --noprofile --norc -euc '
    umask 077
    ulimit -c 0
    mkdir -m700 /tmp/test /tmp/test/runtime
    cd /tmp/test
    exec dbus-run-session -- /bin/bash --noprofile --norc -euc "
      head -c 32 /dev/urandom | base64 | tr -d \"\\n\" | gnome-keyring-daemon --unlock --components=secrets >/dev/null
      exec /usr/bin/python3 -I -B /opt/test.py
    "
  '
