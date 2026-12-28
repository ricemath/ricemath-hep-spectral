#!/usr/bin/env bash
# Gate of the PHP package: generator check, C library build, syntax check, tests and the page example.
set -euo pipefail

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }

cd "$(dirname "${BASH_SOURCE[0]}")/.."

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: version $(php -r 'echo PHP_VERSION;') is older than 8.2" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP: the extension ffi is not loaded" >&2; exit 1; }
echo "PHP $(php -r 'echo PHP_VERSION;')"

python3 tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-hep-spectral-capi
case "$(uname -s)" in
  Darwin) lib_file=libricemath_hep_spectral_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) lib_file=ricemath_hep_spectral_capi.dll ;;
  *) lib_file=libricemath_hep_spectral_capi.so ;;
esac
lib="$PWD/target/release/$lib_file"
test -f "$lib"

# The replay data is tests/fixtures/, in the repository; the Java step reads the same files.
mkdir -p target/php

while IFS= read -r -d '' file; do
  php -l "$file" >/dev/null
done < <(find php/src php/tests -name '*.php' -print0)

for test_name in coverage errors loader replay page; do
  echo "== php/tests/$test_name.php"
  RICEMATH_HEP_SPECTRAL_LIB="$lib" php -d ffi.enable=1 "php/tests/$test_name.php"
done
echo "PHP package tests passed"
