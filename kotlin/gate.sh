#!/usr/bin/env bash
# Kotlin package: build over the Java classes, run the tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "FAILED: Kotlin: javac is not installed"; exit 1; }
command -v java >/dev/null 2>&1 || { echo "FAILED: Kotlin: java is not installed"; exit 1; }
KDIR="$(dirname "$(readlink -f "$(command -v kotlinc)")")"
STDLIB="$KDIR/../lib/kotlin-stdlib.jar"
test -f "$STDLIB" || { echo "FAILED: Kotlin: kotlin-stdlib.jar is not in $KDIR/../lib"; exit 1; }

cargo build --release --offline --locked -p ricemath-hep-spectral-capi
LIB="$PWD/target/release/libricemath_hep_spectral_capi.so"
test -f "$LIB" || { echo "FAILED: Kotlin: $LIB was not built"; exit 1; }

OUT=target/kotlin
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/main" "$OUT/test" "$OUT/example"
# The replay data is in tests/fixtures/ (the Java step reads it from there; no command writes it).
javac --release 22 -d "$OUT/java" $(find java/src/main -name '*.java')
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/main" $(find kotlin/src/main -name '*.kt')
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/main" -d "$OUT/test" $(find kotlin/src/test -name '*.kt')
CP="$OUT/test:$OUT/main:$OUT/java:$STDLIB"
for t in coverage page errors replay; do
  echo "-- Kotlin test: $t"
  java --enable-native-access=ALL-UNNAMED -Dricemath.hep-spectral.lib="$LIB" -cp "$CP" TestMainKt "$t"
done

echo "-- Kotlin example of kotlin/README.md"
python3 -I - "$OUT/example" <<'PY'
import pathlib, re, sys
text = pathlib.Path("kotlin/README.md").read_text(encoding="utf-8")
code = re.search(r"```kotlin\n(.*?)```", text, re.S)
out = re.search(r"Output:\n\n```text\n(.*?)```", text, re.S)
if not code or not out:
    sys.exit("FAILED: Kotlin: the page has no example or no output block")
d = pathlib.Path(sys.argv[1])
(d / "Example.kt").write_text(code.group(1), encoding="utf-8")
(d / "expected.txt").write_text(out.group(1), encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/main" -d "$OUT/example/classes" "$OUT/example/Example.kt"
java --enable-native-access=ALL-UNNAMED -Duser.language=en -Duser.country=US -Dricemath.hep-spectral.lib="$LIB" \
  -cp "$OUT/example/classes:$OUT/main:$OUT/java:$STDLIB" ExampleKt > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt"
echo "Kotlin: all checks passed"
