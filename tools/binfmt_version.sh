#!/usr/bin/env bash
# Reads the binfmt major version from the `qemu/v<major>.<minor>` field of
# `docker run --rm --privileged tonistiigi/binfmt --version` and fails below 8.
set -u
version="$(docker run --rm --privileged tonistiigi/binfmt --version 2>&1 || true)"
major="$(printf '%s\n' "$version" | sed -n 's/.*qemu\/v\([0-9][0-9]*\)\..*/\1/p' | head -n 1)"
if [ -z "$major" ]; then echo "no binfmt version found in: $version"; exit 1; fi
if [ "$major" -lt 8 ]; then echo "binfmt major version $major is below 8"; exit 1; fi
echo "binfmt major version $major"
