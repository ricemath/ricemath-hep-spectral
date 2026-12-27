#!/usr/bin/env bash
# Visual Basic package: build over the C# assembly, run the tests and the example of the page.
set -euo pipefail
cd "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

cargo build --release --offline --locked -p ricemath-hep-spectral-capi
LIB="$PWD/target/release/libricemath_hep_spectral_capi.so"
test -f "$LIB" || { echo "FAILED: Visual Basic: $LIB was not built"; exit 1; }

OUT=target/vb
rm -rf "$OUT"
mkdir -p "$OUT/nosrc" "$OUT/example"
# The replay data is tests/fixtures/values.tsv (committed; no command writes it).
test -f tests/fixtures/values.tsv || { echo "FAILED: Visual Basic: tests/fixtures/values.tsv is missing"; exit 1; }

# Restore with an empty package source: no network.
for proj in vb/tests/RiceMath.HepSpectral.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet build "$proj" -c Release -warnaserror -p:RestoreSources="$PWD/$OUT/nosrc"
done

echo "-- Visual Basic tests"
RICEMATH_HEP_SPECTRAL_LIB="$LIB" dotnet "$OUT/RiceMath.HepSpectral.Vb.Tests/bin/Release/net10.0/RiceMath.HepSpectral.Vb.Tests.dll"

echo "-- Visual Basic example of vb/README.md"
python3 -I - "$OUT/example" <<'PY'
import pathlib, re, sys
text = pathlib.Path("vb/README.md").read_text(encoding="utf-8")
code = re.search(r"```vb\n(.*?)```", text, re.S)
out = re.search(r"Output:\n\n```text\n(.*?)```", text, re.S)
if not code or not out:
    sys.exit("FAILED: Visual Basic: the page has no example or no output block")
d = pathlib.Path(sys.argv[1])
(d / "Program.vb").write_text(code.group(1), encoding="utf-8")
(d / "expected.txt").write_text(out.group(1), encoding="utf-8")
PY
# Build the example of the page (not the copy in vb/example/) and compare.
cp "$OUT/example/Program.vb" "$OUT/example/Page.vb"
mkdir -p "$OUT/pagebuild"
sed 's#\.\./\.\./csharp#../../../csharp#; s#<AssemblyName>Example#<AssemblyName>PageExample#' vb/example/Example.vbproj > "$OUT/pagebuild/PageExample.vbproj"
cp "$OUT/example/Page.vb" "$OUT/pagebuild/Program.vb"
cp vb/Directory.Build.props "$OUT/pagebuild/Directory.Build.props"
sed -i 's#\$(MSBuildThisFileDirectory)\.\./target/vb#$(MSBuildThisFileDirectory)../#' "$OUT/pagebuild/Directory.Build.props"
dotnet build "$OUT/pagebuild/PageExample.vbproj" -c Release -warnaserror -p:RestoreSources="$PWD/$OUT/nosrc"
RICEMATH_HEP_SPECTRAL_LIB="$LIB" dotnet "$OUT/pagebuild/PageExample/bin/Release/net10.0/PageExample.dll" > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt"
echo "Visual Basic: all checks passed"
