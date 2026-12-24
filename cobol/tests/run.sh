#!/usr/bin/env bash
# Build the shim and the COBOL tests with cobc (GnuCOBOL 3 or later) and run them.
# Usage: cobol/tests/run.sh [test-name ...]   (default: check)
# The C library must be built first: cargo build --release --manifest-path capi/Cargo.toml
# HEP_SPECTRAL_FIXTURES names the fixture file (default tests/fixtures/values.tsv).
set -euo pipefail
cd "$(dirname "$0")/../.."
command -v cobc >/dev/null 2>&1 || { echo "STOP: cobc (GnuCOBOL 3 or later) is not installed; the COBOL steps cannot run" >&2; exit 1; }
version=$(cobc --version | sed -n '1s/.* \([0-9][0-9]*\)\.[0-9.]*.*/\1/p')
[ "${version:-0}" -ge 3 ] || { echo "STOP: cobc must be GnuCOBOL 3 or later" >&2; exit 1; }
# cobc generates C that includes gmp.h: use the system C compiler, not a toolchain earlier in PATH that lacks the system headers.
if [ -z "${COB_CC:-}" ] && [ -x /usr/bin/gcc ]; then export COB_CC=/usr/bin/gcc; fi
out=target/cobol
mkdir -p "$out"
lib=target/release/libricemath_hep_spectral_capi.a
[ -f "$lib" ] || { echo "STOP: $lib is missing; build capi/ first" >&2; exit 1; }
export HEP_SPECTRAL_FIXTURES="${HEP_SPECTRAL_FIXTURES:-$PWD/tests/fixtures/values.tsv}"
tests=("$@")
[ "${#tests[@]}" -gt 0 ] || tests=(check)
for t in "${tests[@]}"; do
  cobc -x -free -Wall -Icobol/copybooks -Icapi/include -o "$out/$t" "cobol/tests/$t.cob" \
    cobol/tests/callbacks.cob cobol/src/hepspectral_cobol.c "$lib" -ldl -lpthread -lm 2> "$out/$t.log" \
    || { cat "$out/$t.log"; exit 1; }
  "$out/$t"
done
# The example of cobol/README.md: its output must be the text of the page.
cobc -x -free -Wall -Icobol/copybooks -Icapi/include -o "$out/basic" cobol/examples/basic.cob \
  cobol/src/hepspectral_cobol.c "$lib" -ldl -lpthread -lm 2> "$out/basic.log" || { cat "$out/basic.log"; exit 1; }
test "$("$out/basic")" = "2.0 0.5"
