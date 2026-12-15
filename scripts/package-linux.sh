#!/usr/bin/env bash
set -euo pipefail
umask 022
root="$(cd "$(dirname "$0")/.." && pwd -P)"
cd "$root"
out="${1:?Provide an absolute, empty output directory outside the checkout}"
[[ "$out" = /* && -d "$out" && ! -L "$out" ]]
out=$(realpath "$out")
[[ "$out" != "$root"/* && -z "$(find "$out" -mindepth 1 -print -quit)" ]]
version=$(node -p 'require("./package.json").version')
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ && "$(uname -m)" == x86_64 ]]
for tool in vaultcenter vaultcenter-desktop vaultcenter-app vaultcenter-backup vaultcenter-session vaultcenter-rotate; do
  [[ "$(timeout 8 "target/release/$tool" --version)" == "$tool $version" ]]
  if LC_ALL=C grep -aqF -- "$HOME/" "target/release/$tool"; then
    printf 'Home directory embedded in %s. Rebuild with the path mappings in README.md.\n' "$tool" >&2
    exit 1
  fi
done
npm run tauri -- bundle --ci --no-binary-patching --bundles rpm,deb --config src-tauri/tauri.backup.conf.json
install -m 644 "target/release/bundle/deb/VaultCenter_${version}_amd64.deb" "$out/"
install -m 644 "target/release/bundle/rpm/VaultCenter-$version-1.x86_64.rpm" "$out/"
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
name="vaultcenter-$version-linux-x86_64"
folder="$tmp/$name"
mkdir -p "$folder"/{bin,docs,scripts/systemd}
install -m 755 target/release/{vaultcenter,vaultcenter-desktop,vaultcenter-app,vaultcenter-backup,vaultcenter-rotate,vaultcenter-session} "$folder/bin/"
install -m 644 scripts/{install-portable-s3,portable_s3}.py "$folder/scripts/"
install -m 644 scripts/systemd/vaultcenter-s3.{service,path,timer} "$folder/scripts/systemd/"
install -m 644 scripts/systemd/vaultcenter-rotate.{service,timer} "$folder/scripts/systemd/"
install -m 644 docs/{portable-s3,rotation,temporary,providers,aws}.md "$folder/docs/"
install -m 644 LICENSE SECURITY.md "$folder/"
tar --owner=0 --group=0 --numeric-owner --sort=name -czf "$out/$name.tar.gz" -C "$tmp" "$name"
plugin="vaultcenter-plugins-$version"
bash scripts/package-widget.sh "$tmp/$plugin"
tar --owner=0 --group=0 --numeric-owner --sort=name -czf "$out/vaultcenter-widget-$version-linux-x86_64.tar.gz" -C "$tmp" "$plugin"
(cd "$out" && sha256sum -- *.deb *.rpm *.tar.gz > SHA256SUMS && sha256sum --check --strict SHA256SUMS)
