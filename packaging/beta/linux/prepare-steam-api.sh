#!/usr/bin/env bash
# Install the pinned Linux Steamworks link-time runtime locally; not bundled.
set -euo pipefail
cache_arg=${1-}
if [ -n "$cache_arg" ]; then cache_arg=$(realpath -- "$cache_arg"); fi
cd "$(dirname "$0")"
sha=ec4797f76a206eb0af627af0f0788eb5a2eabf5dee38ee0a6affbaa44a645f4e
if [ -e libsteam_api.so ] || [ -L libsteam_api.so ]; then
    printf '%s  %s\n' "$sha" libsteam_api.so | sha256sum -c
    exit
fi
temp=$(mktemp -d .steam-api.XXXXXXXX)
trap 'rm -rf -- "$temp"' EXIT
if [ -n "$cache_arg" ]; then
    cp -- "$cache_arg" "$temp/steamworks.crate"
else
    curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' -o "$temp/steamworks.crate" https://static.crates.io/crates/steamworks-sys/steamworks-sys-0.13.0.crate
fi
printf '%s  %s\n' ae139f051204a4af015d4f0ed3a1f7a51020d03a44c7cf249168c543d88131e9 "$temp/steamworks.crate" | sha256sum -c
tar -xOzf "$temp/steamworks.crate" steamworks-sys-0.13.0/lib/steam/redistributable_bin/linux64/libsteam_api.so > "$temp/libsteam_api.so"
printf '%s  %s\n' "$sha" "$temp/libsteam_api.so" | sha256sum -c
chmod 644 "$temp/libsteam_api.so"
ln -- "$temp/libsteam_api.so" libsteam_api.so
