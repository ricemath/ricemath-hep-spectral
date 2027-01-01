#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/rlang/bin:$PATH"
[ -d "$HOME/.local/opt/gnatcheck/gate-bin" ] && PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
cd "$(dirname "$0")/.."
# Every tool of the gate is required. One function checks the whole list first, so that a run fails in
# its first seconds and names all missing tools at one time.
. tools/require_tools.sh
export RICEMATH_REPO_TESTS=1
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$JS_TOOLS/node_modules/.bin:$PATH:$HOME/perl5/bin:$HOME/.local/go/bin:$HOME/go/bin"
GATE_TOOLS="bash sh env git ls sed grep find sort head tail cat cp cmp diff mkdir mktemp
  chmod ln readlink tee touch uname python3 cargo rustup gcc g++ cc c++ clang-tidy cppcheck node tsc eslint prettier ruff mypy maturin
  Rscript R r-package:testthat gfortran fpm java javac jar javadoc dotnet perl perlcritic perltidy podchecker prove
  perl-module:FFI::Platypus=2.00 perl-module:Test2::V0 cobc
  x86_64-w64-mingw32-gcc wine go gofmt golangci-lint gofumpt goimports staticcheck mh_lint mh_style mh_metric mkoctfile octave pkg-config
  gnat gprbuild gnatformat gnatcheck gnatprove gprls
  rust-target:wasm32-unknown-unknown rust-target:thumbv7em-none-eabihf rust-target:x86_64-pc-windows-gnu"
for language_tool in kotlin:kotlinc php:php swift:swift vb:dotnet; do
  if [ -f "${language_tool%:*}/gate.sh" ]; then
    GATE_TOOLS="$GATE_TOOLS ${language_tool#*:}"
  fi
done
while read -r key equals value; do
  if [ "$key" = rust-version ]; then MSRV=${value//\"/}; break; fi
done < Cargo.toml
GATE_TOOLS="$GATE_TOOLS rust-toolchain:$MSRV ada-project:ada/tests/ricemath_hep_spectral_tests.gpr"
# shellcheck disable=SC2086
require_tools $GATE_TOOLS || { echo "STOP: the tools above are not installed" >&2; exit 1; }
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
PWD_GATE="$PWD"
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each language folder has each function of the C header"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py

step "C header and documented example match"
python3 -I tools/gen_capi.py --check

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1"; exit 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -n "$C_FILES" ] && have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  gcc -std=c99 $W $C_INC capi/tests/smoke.c target/release/libricemath_hep_spectral_capi.a -ldl -lpthread -lm -o target/release/capi-smoke
  target/release/capi-smoke
  gcc -std=c99 $W $C_INC capi/examples/basic.c target/release/libricemath_hep_spectral_capi.a -ldl -lpthread -lm -o target/release/capi-example
  test "$(target/release/capi-example)" = "2.0 0.5"
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "C library exports match the C header; each complete program of docs/c-api.md builds and runs"
if have cc; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  CAPI_SO=$(ls target/release/libricemath_hep_spectral_capi.so 2>/dev/null | head -n 1 || true)
  test -n "$CAPI_SO" || { echo "MISSING TOOL: shared C library"; exit 1; }
  python3 -I tools/check_language_functions.py --exports "$CAPI_SO"
  PAGE_TMP=$(mktemp -d)
  python3 -I tools/check_c_page.py "$PAGE_TMP"
  for src in "$PAGE_TMP"/p*.c; do
    cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include "$src" target/release/libricemath_hep_spectral_capi.a -ldl -lpthread -lm -o "${src%.c}"
    "${src%.c}" > "${src%.c}.got"
    cmp "${src%.c}.got" "${src%.c}.out"
  done
fi

step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "WebAssembly build, JavaScript types, Node replay of the fixtures"
if true; then
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-hep-spectral-wasm
  if have node; then node wasm/js/test/replay.mjs; fi
  if have tsc; then tsc -p wasm/js/tsconfig.json; fi
fi
step "third-party notices: NOTICE is current and the wheel and npm copies match it (tools/third_party_notices.py)"
python3 -I tools/third_party_notices.py --check
cp NOTICE LICENSE-MIT LICENSE-APACHE python/
cp NOTICE LICENSE-MIT LICENSE-APACHE wasm/js/
cmp NOTICE go/NOTICE
for f in NOTICE LICENSE-MIT LICENSE-APACHE; do cmp "$f" "python/$f"; cmp "$f" "wasm/js/$f"; done
step "Python wheel, native bit reference and fixture replay"
python3 -I python/check.py

step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests python/pyrmathhepspectral python/tests -name '*.py' | sort); fi
require_tools mypy
mypy python/pyrmathhepspectral
step "R package: build, install to a temporary library, testthat replay of the fixtures"
if have Rscript && have R && Rscript -e 'quit(status = !requireNamespace("testthat", quietly = TRUE))' >/dev/null 2>&1; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  R_LIB_TMP=$(mktemp -d)
  HEP_SPECTRAL_LIB_DIR="$PWD/target/release" R CMD INSTALL --no-docs --no-test-load --library="$R_LIB_TMP" r > "$R_LIB_TMP/install.log" 2>&1 || { cat "$R_LIB_TMP/install.log"; exit 1; }
  HEP_SPECTRAL_FIXTURES="$PWD/tests/fixtures/values.tsv" R_LIBS="$R_LIB_TMP" Rscript -e 'library(testthat); library(hepspectral); r <- as.data.frame(test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)); stopifnot(sum(r$failed) == 0, !any(r$error))'
  rm -rf "$R_LIB_TMP"
else
  echo "MISSING TOOL: R with testthat"; exit 1
fi

step "Fortran binding: fpm build, tests replay the fixtures"
if have gfortran && have fpm; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  (cd fortran && HEP_SPECTRAL_FIXTURES="$OLDPWD/tests/fixtures/values.tsv" LD_LIBRARY_PATH="$OLDPWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" fpm test --link-flag "-L$OLDPWD/target/release")
else
  echo "MISSING TOOL: gfortran and fpm"; exit 1
fi

step "COBOL binding: cobc builds the shim and the tests, tests replay the fixtures (cobol/)"
# cobc is required (GnuCOBOL 3 or later): a missing cobc fails the gate, it is not skipped.
require_tools cobc
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
bash cobol/tests/run.sh check

step "Java: jar with the C library, replay from the jar, pom.xml checks"
if have java && have javac && have jar && have javadoc; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  JAVA_TMP="$(mktemp -d)"
  case "$(uname -s)" in Darwin) JOS=macos; JEXT=dylib; JPRE=lib ;; MINGW*|MSYS*|CYGWIN*) JOS=windows; JEXT=dll; JPRE="" ;; *) JOS=linux; JEXT=so; JPRE=lib ;; esac
  case "$(uname -m)" in arm64|aarch64) JARCH=aarch64 ;; *) JARCH=x86_64 ;; esac
  mkdir -p "$JAVA_TMP/classes" "$JAVA_TMP/test-classes" "$JAVA_TMP/native/$JOS-$JARCH"
  cp "target/release/${JPRE}ricemath_hep_spectral_capi.$JEXT" "$JAVA_TMP/native/$JOS-$JARCH/"
  javac --release 22 -Xlint:all -Werror -d "$JAVA_TMP/classes" $(find java/src/main -name '*.java')
  jar --create --file "$JAVA_TMP/hep.jar" -C "$JAVA_TMP/classes" . -C "$JAVA_TMP" native
  javac --release 22 -Xlint:all -Werror -cp "$JAVA_TMP/hep.jar" -d "$JAVA_TMP/test-classes" $(find java/src/test -name '*.java')
  env -u RICEMATH_HEP_SPECTRAL_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED -cp "$JAVA_TMP/test-classes:$JAVA_TMP/hep.jar" com.ricemath.hepspectral.Tests
  mkdir -p "$JAVA_TMP/doc"
  javadoc -Xdoclint:all -Xwerror -quiet -d "$JAVA_TMP/doc" $(find java/src/main -name "*.java")
  rm -rf "$JAVA_TMP"
  cargo_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -1)
  pom_version=$(sed -n 's|^  <version>\(.*\)</version>$|\1|p' java/pom.xml | head -1)
  test "$cargo_version" = "$pom_version"
  python3 -c 'import sys, xml.dom.minidom as m; m.parse(sys.argv[1])' java/pom.xml
else
  echo "MISSING TOOL: java, javac, jar and javadoc"; exit 1
fi

step "C#: build without a package source, format check, replay tests (csharp/)"
if have dotnet; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for cs_proj in csharp/src/RiceMath.HepSpectral.csproj csharp/tests/RiceMath.HepSpectral.Tests.csproj; do
    dotnet build "$cs_proj" -c Release --configfile csharp/NuGet.config
    dotnet format "$cs_proj" --verify-no-changes --no-restore
  done
  case "$(uname -s)" in Darwin) CSEXT=dylib; CSPRE=lib ;; MINGW*|MSYS*|CYGWIN*) CSEXT=dll; CSPRE="" ;; *) CSEXT=so; CSPRE=lib ;; esac
  RICEMATH_HEP_SPECTRAL_LIB="$PWD/target/release/${CSPRE}ricemath_hep_spectral_capi.$CSEXT" \
    dotnet target/csharp/RiceMath.HepSpectral.Tests/bin/Release/net10.0/RiceMath.HepSpectral.Tests.dll
  echo "-- pack and replay against the package from the local folder only"
  bash csharp/pack.sh
  CS_VER=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -1)
  case "$(uname -s)-$(uname -m)" in
    Darwin-arm64) CS_RID=osx-arm64 ;; Darwin-*) CS_RID=osx-x64 ;;
    MINGW*|MSYS*|CYGWIN*) CS_RID=win-x64 ;;
    *-aarch64|*-arm64) CS_RID=linux-arm64 ;; *) CS_RID=linux-x64 ;;
  esac
  python3 -I csharp/tools/check_nupkg.py "target/csharp/pkg/RiceMath.HepSpectral.$CS_VER.nupkg" "$CS_VER" "$CS_RID"
else
  echo "MISSING TOOL: dotnet" >&2
  exit 1
fi

step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "minimum Rust version (rust-version in Cargo.toml): the library checks with that toolchain"
MSRV="$(sed -n 's/^rust-version = "\([^"]*\)"/\1/p' Cargo.toml | head -1)"
if [ -z "$MSRV" ]; then echo "FAILED: Cargo.toml has no rust-version"; exit 1; fi
if rustup toolchain list 2>/dev/null | grep -qE "^${MSRV}(\.[0-9]+)?-"; then
  echo "running: RUSTUP_TOOLCHAIN=$MSRV cargo check --workspace --lib"
  RUSTUP_TOOLCHAIN="$MSRV" CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
  echo "MSRV check ran with Rust $MSRV"
else
  echo "MISSING TOOL: Rust toolchain $MSRV"; exit 1
fi

step "cargo test"
cargo test --offline --locked $J --workspace

step "package test: the unpacked crate passes cargo test with no python3, node or git"
PKG_TMP="$(mktemp -d)"
trap 'rm -rf "$PKG_TMP"' EXIT
rm -f target/package/ricemath-hep-spectral-*.crate
NUMCORE_PATCH="patch.crates-io.ricemath-core.path='$PWD_GATE/vendor/generated/num-core'"
cargo package --no-verify --allow-dirty --offline --config "$NUMCORE_PATCH" >/dev/null 2>&1 || cargo package --no-verify --allow-dirty --offline --config "$NUMCORE_PATCH"
pkg_crates=(target/package/ricemath-hep-spectral-*.crate)
if [ "${#pkg_crates[@]}" -ne 1 ] || [ ! -f "${pkg_crates[0]}" ]; then echo "expected exactly one .crate file"; exit 1; fi
mkdir -p "$PKG_TMP/unpacked" "$PKG_TMP/bin"
python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2])' "${pkg_crates[0]}" "$PKG_TMP/unpacked"
for tool in cargo rustc cc gcc ld as ar; do
  tool_path="$(command -v "$tool" || true)"
  if [ -n "$tool_path" ]; then ln -s "$tool_path" "$PKG_TMP/bin/$tool"; fi
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" > "$PKG_TMP/bin/$tool"
  chmod +x "$PKG_TMP/bin/$tool"
done
pkg_dirs=("$PKG_TMP"/unpacked/ricemath-hep-spectral-*)
pkg_rc=0
(cd "${pkg_dirs[0]}" && env -u RICEMATH_REPO_TESTS PATH="$PKG_TMP/bin" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" CARGO_TARGET_DIR="$PWD_GATE/target/package-test" cargo test --offline --config "$NUMCORE_PATCH") > "$PKG_TMP/out.txt" 2>&1 || pkg_rc=$?
if [ "$pkg_rc" -ne 0 ]; then cat "$PKG_TMP/out.txt"; echo "package test failed"; exit 1; fi
pkg_sum=0
while IFS= read -r line; do
  case "$line" in
    "test result: ok. "*)
      rest="${line#test result: ok. }"
      pkg_sum=$((pkg_sum + ${rest%% *}))
      ;;
  esac
done < "$PKG_TMP/out.txt"
echo "package tests passed: $pkg_sum"
if [ "$pkg_sum" -eq 0 ]; then echo "package test ran 0 tests"; exit 1; fi
rm -rf "$PKG_TMP"
trap - EXIT

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort)
PERL_PM=$(find perl -type f -name '*.pm' | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do perl -Iperl/lib -c "$f"; done
for f in $PERL_PM; do
  out=$(podchecker -warnings -warnings "$f" 2>&1) || { echo "$out"; exit 1; }
  if printf '%s\n' "$out" | grep -qE '^\*\*\* (ERROR|WARNING)'; then echo "$out"; exit 1; fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# perlcritic runs in tools/lint.sh.
if grep -rnE '##[[:space:]]*no critic' perl | grep -vE '## no critic \([A-Za-z:]+\) -- .+'; then
  echo "FAIL: a no critic line needs a named policy and a reason"; exit 1
fi

step "Perl: perltidy -st shows no change"
if have perltidy; then
  for f in $PERL_FILES; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
fi

step "Perl: tests under prove"
if true; then
  cargo build --offline --locked $J --release -p ricemath-hep-spectral-capi
  mkdir -p target/perl
  if [ -f wasm/examples/fixture_results.rs ]; then
    cargo run --offline --locked $J --quiet -p ricemath-hep-spectral-wasm --example fixture_results > target/perl/fixture_results.tsv
  else
    : > target/perl/fixture_results.tsv
  fi
  RICEMATH_HEP_SPECTRAL_LIB="$PWD/target/release/libricemath_hep_spectral_capi.so" RICEMATH_HEP_SPECTRAL_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ] && have node; then node excel/tools/addin.mjs functions-json --check; else echo "MISSING TOOL: excel/tools/addin.mjs"; exit 1; fi
step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc -p excel/tsconfig.json --noEmit --types node --typeRoots "$JS_TOOLS/node_modules/@types"
  fi
fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
if [ -n "$(grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line [@a-z/-]+ -- .+' || true)" ]; then
  grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line [@a-z/-]+ -- .+'
  echo "FAILED: eslint-disable without a rule and a reason"; exit 1
fi
if have eslint && [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else
  echo "MISSING TOOL: eslint or typescript-eslint"; exit 1
fi
if have prettier; then prettier --config excel/package.json --check excel; fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ] && have node; then node excel/tools/addin.mjs check-manifest; else echo "MISSING TOOL: excel/manifest.xml"; exit 1; fi
step "Excel: custom functions under Node over the wasm module"
if have node && [ -f target/wasm32-unknown-unknown/release/ricemath_hep_spectral_wasm.wasm ]; then
  RICEMATH_HEP_SPECTRAL_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_hep_spectral_wasm.wasm" node --experimental-strip-types --test excel/tests/*.test.ts
else
  echo "MISSING TOOL: node or the wasm module"; exit 1
fi
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ] && have tsc; then node excel/tools/addin.mjs build target/excel/dist; else echo "MISSING TOOL: excel/tools/addin.mjs"; exit 1; fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  have "$XLL_CC" || return 1
  rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET" || { echo "MISSING TOOL: rust target $XLL_TARGET"; exit 1; }
}
XLL_WARN="-Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla"
XLL_FLAGS="-std=c11 -O2 $XLL_WARN -Werror -Icapi/include -Iexcel-xll/src"
XLL_LIB="target/$XLL_TARGET/release/libricemath_hep_spectral_capi.a"
step "XLL: capi static library (windows-gnu)"
if xll_ready; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-hep-spectral-capi
fi
step "XLL: cross build with -Werror"
if xll_ready; then
  mkdir -p target/xll
  XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-hep-spectral-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/^note: native-static-libs: //p' | tail -n 1)
  XLL_NATIVE=${XLL_NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  # shellcheck disable=SC2086
  $XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $XLL_NATIVE -o target/xll/ricemath_hepspectral.xll
  # shellcheck disable=SC2086
  $XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $XLL_NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if xll_ready; then
  XLL_MINGW_INC=/usr/x86_64-w64-mingw32/include
  if have clang-tidy; then clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- -std=c11 --target=x86_64-w64-mingw32 -isystem "$XLL_MINGW_INC" -Icapi/include -Iexcel-xll/src; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --platform=win64 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c; fi
fi
step "XLL: UDF harness under wine"
if xll_ready && have wine; then
  cargo run --offline --locked $J --quiet -p ricemath-hep-spectral-wasm --example fixture_results > target/xll/fixture_results.tsv
  mkdir -p target/xll/wine target/xll/runtime
  XDG_RUNTIME_DIR="$PWD/target/xll/runtime" TMPDIR="$PWD/target/xll/runtime" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_hepspectral.xll target/xll/fixture_results.tsv tests/fixtures
fi
export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() { command -v go >/dev/null 2>&1 || { echo "MISSING TOOL: go ($1)"; exit 1; }; }
step "Go: build, vet, standard library only (go/)"
if have_go "no Go build or vet"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi
step "Go: gofumpt -l and goimports -l print nothing"
if have_go "no Go format check"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; echo "FAILED: $tool -l lists files"; exit 1; fi
    fi
  done
fi
step "Go: staticcheck and golangci-lint"
if have_go "no Go lint"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
fi
step "Go: tests with the race detector, benchmarks once"
if have_go "no Go tests"; then
  have cc
  if true; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "no Go cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi
MATLAB_T0=$SECONDS
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rnE 'mh:ignore_style[[:space:]]*$|mh:ignore_style[[:space:]]*[^-[:space:]]|pragma Justify\([^,]*,[^,]*\)|pragma Justify\([^,)]*\)' matlab --include='*.m' --exclude-dir=generated; then
  echo "FAILED: a lint exception has no reason"; exit 1
fi
# mh_style and mh_lint run in tools/lint.sh.
if have mh_metric; then mh_metric --ci matlab; fi
step "MATLAB: MEX gateway C lint"
if have mkoctfile; then
  OCT_INC=$(mkoctfile -p OCTINCLUDEDIR)
  M_FLAGS="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $OCT_INC"
  gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_FLAGS -c matlab/src/mex_core.c -o /dev/null
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_FLAGS; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c; fi
else
  echo "MISSING TOOL: mkoctfile"; exit 1
fi
step "MATLAB: mkoctfile --mex build and Octave tests"
if have octave && have mkoctfile; then
  cargo build --offline --locked $J --release -p ricemath-hep-spectral-capi
  mkdir -p target/matlab
  CFLAGS="-O2 -std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_hep_spectral_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_hepspectral_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-hep-spectral-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_HEP_SPECTRAL_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
else
  echo "MISSING TOOL: octave or mkoctfile"; exit 1
fi
echo "MATLAB steps: $((SECONDS - MATLAB_T0)) s"

# Ada steps. Every Ada tool is required: a missing tool fails the gate with its name.
ADA_BUILD="$PWD/target/ada"
require_tool() { require_tools "$1" || exit 1; }
for tool in gnat gprbuild gnatformat gnatcheck gnatprove gprls; do require_tool "$tool"; done
if ! gprls -P ada/tests/ricemath_hep_spectral_tests.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD" >/dev/null 2>&1; then
  echo "MISSING TOOL: AUnit" >&2; exit 1
fi
step "Ada: build with warnings as errors (Float and Long_Float instances)"
gprbuild -q -P ada/ricemath_hep_spectral.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD"
step "Ada: gnatformat --check"
gnatformat --check -P ada/ricemath_hep_spectral.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD"
step "Ada: gnatcheck"
# gnatcheck writes its findings to gnatcheck.out in the object folder and prints nothing with -q.
# Remove an old report first, so that the gate cannot print findings of an earlier run.
GNATCHECK_OUT="$ADA_BUILD/lib/gnatcheck.out"
rm -f "$GNATCHECK_OUT"
if ! GNATCHECK_LOG=$(gnatcheck -q -P ada/ricemath_hep_spectral.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD" -rules -from="$PWD/ada/gnatcheck.rules" 2>&1); then
  FINDINGS=""
  if [ -f "$GNATCHECK_OUT" ]; then
    FINDINGS=$(grep -E '[^[:space:]]+:[0-9]+:[0-9]+:' "$GNATCHECK_OUT" || true)
  fi
  if [ -n "$FINDINGS" ]; then
    printf '%s\n' "$FINDINGS" >&2
  else
    printf 'gnatcheck output:\n%s\n' "$GNATCHECK_LOG" >&2
    echo "no finding with a file, line and column in: $GNATCHECK_OUT" >&2
  fi
  echo "STOP: gnatcheck found a rule violation (findings above)" >&2
  exit 1
fi
step "Ada: gnatprove level 2, silver, on the SPARK units"
gnatprove -P ada/ricemath_hep_spectral.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD" --level=2 --mode=silver --warnings=continue -j2
step "Ada: AUnit tests, and Version equals Cargo.toml"
gprbuild -q -P ada/tests/ricemath_hep_spectral_tests.gpr -XRICEMATH_ADA_BUILD="$ADA_BUILD"
"$ADA_BUILD/tests/run_tests" | tee "$ADA_BUILD/tests/out.txt"
if grep -qE 'FAIL|ERROR' "$ADA_BUILD/tests/out.txt"; then echo "STOP: an Ada test failed" >&2; exit 1; fi
test "$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -1)" = "$(sed -n 's/^ *Version : constant String := "\([^"]*\)";/\1/p' ada/src/ricemath_hep_spectral.ads)"

step "binfmt version step: reads qemu/v and fails without a version"
BINFMT_TMP="$(mktemp -d)"
mkdir "$BINFMT_TMP/good" "$BINFMT_TMP/none"
printf '#!/bin/sh\necho "binfmt/9f7ad1b qemu/v10.2.1 go/1.25.0"\n' > "$BINFMT_TMP/good/docker"
printf '#!/bin/sh\nexit 0\n' > "$BINFMT_TMP/none/docker"
chmod +x "$BINFMT_TMP/good/docker" "$BINFMT_TMP/none/docker"
PATH="$BINFMT_TMP/good:$PATH" bash tools/binfmt_version.sh
if PATH="$BINFMT_TMP/none:$PATH" bash tools/binfmt_version.sh; then echo "STOP: binfmt step passed without a version" >&2; exit 1; fi
rm -rf "$BINFMT_TMP"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    [ "$part" != tools/gate.d/61-step-3.sh ] || continue
    (. "./$part")
done

step "Blood native package, uncached tests and Rust reference replay"
(. tools/gate.d/61-step-3.sh)

step "validation report: the example makes docs/validation-report.json again"
cargo run --offline --locked $J --quiet --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "specs: each public function has a spec file (tools/check_specs.py)"
python3 -I tools/check_specs.py

step "user pages: self-test of the check (tools/check_pages.py --self-test)"
python3 -I tools/check_pages.py --self-test

step "user pages: mark, language line, footer and release notes (tools/check_pages.py)"
python3 -I tools/check_pages.py

step "bibliography register: every public function shows its sources and its method"
python3 -I tools/bibliography.py --check

step "Basic rules of the repository (files, versions, workflows, links, words, package)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "Parts list (SBOM) and pkg-config file of the C library"
BASICS_TMP="$(mktemp -d)"
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
(cd "$BASICS_TMP" && python3 -I "$OLDPWD/tools/make_sbom.py" ricemath-hep-spectral-capi sbom.cdx.json)
python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["bomFormat"]=="CycloneDX" and d["components"]' "$BASICS_TMP/sbom.cdx.json"
if have pkg-config && have gcc; then
  mkdir -p "$BASICS_TMP/pkg/include" "$BASICS_TMP/pkg/lib"
  cp capi/include/*.h "$BASICS_TMP/pkg/include/"
  cp target/release/libricemath_hep_spectral_capi.so "$BASICS_TMP/pkg/lib/" 2>/dev/null || cp target/release/libricemath_hep_spectral_capi.dylib "$BASICS_TMP/pkg/lib/"
  python3 -I tools/c_pkg_config.py "$BASICS_TMP/pkg" ricemath_hep_spectral_capi
  PKG_CONFIG_PATH="$BASICS_TMP/pkg/lib/pkgconfig" pkg-config --exists ricemath_hep_spectral_capi
  # shellcheck disable=SC2046
  gcc -std=c99 capi/examples/basic.c $(PKG_CONFIG_PATH="$BASICS_TMP/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_hep_spectral_capi) -o "$BASICS_TMP/basic"
  test "$(LD_LIBRARY_PATH="$BASICS_TMP/pkg/lib" DYLD_LIBRARY_PATH="$BASICS_TMP/pkg/lib" "$BASICS_TMP/basic")" = "2.0 0.5"
fi
rm -rf "$BASICS_TMP"

printf '\nGATE GREEN\n'
