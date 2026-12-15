#!/usr/bin/env bash
# Package a private Linux desktop marketplace from the current release build.
# No source repository, credentials or per-user paths go into the plugin.
set -euo pipefail
umask 077
root="$(cd -- "$(dirname -- "$0")/.." && pwd -P)"
out="${1:?Provide a new, absolute output folder outside the checkout}"
[[ "$out" == /* && ! -e "$out" && ! -L "$out" ]]
out="$(realpath -m -- "$out")"
[[ ! -e "$out" && "$out" != "$root"/* ]]
[[ "$(uname -s)" == Linux ]]
version="$(node -p 'JSON.parse(require("node:fs").readFileSync(process.argv[1],"utf8")).version' "$root/plugins/vaultcenter/plugin.json")"
[[ "$("$root/target/release/vaultcenter" --version)" == "vaultcenter $version" ]]
[[ "$(timeout 5 "$root/target/release/vaultcenter-desktop" --version)" == "vaultcenter-desktop $version" ]]
mkdir -m 700 -- "$out"
plugin="$out/plugins/vaultcenter"
mkdir -p -- "$out/.agents/plugins" "$plugin/bin"
install -m 600 "$root/plugins/vaultcenter"/{mcp,plugin}.json "$root/LICENSE" "$plugin/"
install -m 700 "$root/plugins/vaultcenter/bin/launch-vaultcenter" "$root/target/release"/{vaultcenter,vaultcenter-desktop} "$plugin/bin/"
install -m 600 "$root/plugins/marketplace.json" "$out/.agents/plugins/marketplace.json"
printf '%s\n' "$plugin"
