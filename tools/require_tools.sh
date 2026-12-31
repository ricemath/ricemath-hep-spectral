#!/usr/bin/env bash
# require_tools NAME...: check every NAME at one time and name all that are missing.
# A NAME is a program, or "perl-module:Module", or "rust-target:triple", or "r-package:name".
# It prints one line `MISSING TOOL: NAME` for each missing item and returns 1 when any is missing.
require_tools() {
  local missing=0 item kind name
  for item in "$@"; do
    kind=program; name=$item
    case "$item" in
      perl-module:*) kind=perl; name=${item#perl-module:} ;;
      rust-target:*) kind=target; name=${item#rust-target:} ;;
      r-package:*) kind=rpkg; name=${item#r-package:} ;;
    esac
    case "$kind" in
      program) command -v "$name" >/dev/null 2>&1 || { echo "MISSING TOOL: $name"; missing=1; } ;;
      perl) perl -M"$name" -e1 >/dev/null 2>&1 || { echo "MISSING TOOL: $name"; missing=1; } ;;
      target) rustup target list --installed 2>/dev/null | grep -qx "$name" || { echo "MISSING TOOL: $name"; missing=1; } ;;
      rpkg) Rscript -e "quit(status = !requireNamespace('$name', quietly = TRUE))" >/dev/null 2>&1 || { echo "MISSING TOOL: $name"; missing=1; } ;;
    esac
  done
  return "$missing"
}
