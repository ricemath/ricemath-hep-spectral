#!/usr/bin/env bash
# Gate of the Swift package: build the C library, run the XCTest tests, run the example of the page.
set -euo pipefail
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$0")/.."

ROOT="$PWD"
SCRATCH="$ROOT/target/swift"
LIBDIR="$ROOT/target/release"
mkdir -p "$SCRATCH"

echo "== Swift: C library"
cargo build --release --offline --locked -p ricemath-hep-spectral-capi
test -f "$LIBDIR/libricemath_hep_spectral_capi.so" || { echo "Swift: the C library was not built"; exit 1; }

# The replay data is tests/fixtures/, the same files as the Java step. The tests fail when a file is absent.
LINK=(-Xlinker -L"$LIBDIR" -Xlinker -rpath -Xlinker "$LIBDIR")

echo "== Swift: tests"
LOG="$SCRATCH/test.log"
swift test --package-path swift --scratch-path "$SCRATCH" -Xswiftc -warnings-as-errors "${LINK[@]}" 2>&1 | tee "$LOG"
if grep -E "warning:|error:" "$LOG" >/dev/null; then
  echo "Swift: the build or a test gave a warning or an error"
  exit 1
fi
if grep -i "skipped" "$LOG" >/dev/null; then
  echo "Swift: a test was skipped"
  exit 1
fi
COUNT=$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}, with 0 failures.*/\1/p' "$LOG" | tail -1)
if [ -z "$COUNT" ] || [ "$COUNT" -lt 1 ]; then
  echo "Swift: no XCTest test was executed"
  exit 1
fi
echo "Swift: $COUNT XCTest tests passed"

echo "== Swift: example of the page"
python3 -I - "$ROOT" "$SCRATCH" <<'PY'
import pathlib, re, sys
root, scratch = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
page = (root / "swift/README.md").read_text(encoding="utf-8")
code = re.search(r"\n## Example\n.*?```swift\n(.*?)```", page, re.S)
out = re.search(r"Output:\n\n```text\n(.*?)```", page, re.S)
if not code or not out:
    sys.exit("Swift: the page has no example or no output block")
source = (root / "swift/Sources/RiceMathHepSpectralExample/main.swift").read_text(encoding="utf-8")
if code.group(1) != source:
    sys.exit("Swift: the example of the page is not the program swift/Sources/RiceMathHepSpectralExample/main.swift")
(scratch / "expected.txt").write_text(out.group(1), encoding="utf-8")
PY
swift run --package-path swift --scratch-path "$SCRATCH" -Xswiftc -warnings-as-errors "${LINK[@]}" RiceMathHepSpectralExample > "$SCRATCH/example.txt"
diff -u "$SCRATCH/expected.txt" "$SCRATCH/example.txt" || { echo "Swift: the output of the example differs from the page"; exit 1; }
echo "Swift: the example matches the page"
