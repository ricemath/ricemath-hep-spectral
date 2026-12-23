"""Check a NuGet package: metadata fields, version and the native file of one platform."""

import sys
import zipfile

path, version, rid = sys.argv[1:4]
with zipfile.ZipFile(path) as z:
    names = z.namelist()
    spec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()
for field in (
    "<id>RiceMath.HepSpectral</id>",
    f"<version>{version}</version>",
    '<license type="expression">MIT OR Apache-2.0</license>',
    "<readme>README.md</readme>",
    "<projectUrl>https://ricemath.com/</projectUrl>",
    "<repository ",
):
    assert field in spec, field
assert "<dependency " not in spec, "the package has a dependency"
assert "README.md" in names
assert any(n.startswith(f"runtimes/{rid}/native/") for n in names), names
assert any(n.endswith("RiceMath.HepSpectral.xml") for n in names), "no XML documentation"
print("nupkg ok", rid)
