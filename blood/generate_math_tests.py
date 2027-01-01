"""Generate native boundary tests from the locked libm source, without downloads.

Run from the repository root with python3 -I blood/generate_math_tests.py.
The temporary Rust program only generates test assertions. Blood never links it.
"""

import json
import sys
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NAMES = [
    "k_cos",
    "k_cosf",
    "k_sin",
    "k_sinf",
    "rem_pio2",
    "rem_pio2f",
    "rem_pio2_large",
]
metadata = json.loads(
    subprocess.check_output(
        ["/usr/bin/env", "cargo", "metadata", "--offline", "--format-version", "1"],
        cwd=ROOT,
    )
)
package = next(p for p in metadata["packages"] if p["name"] == "libm")
if package["version"] != "0.2.16":
    message = "review the Blood translation before changing the locked libm version"
    raise SystemExit(message)
source = Path(package["manifest_path"]).parent
work = ROOT / "target/blood-math-reference"
(work / "src").mkdir(parents=True, exist_ok=True)
(work / "Cargo.toml").write_text(
    '[package]\nname = "blood-math-reference"\nversion = "0.0.0"\nedition = "2021"\n'
    "[workspace]\n[dependencies]\nlibm = { path = " + json.dumps(str(source)) + " }\n"
)
rust = (ROOT / "blood/math_reference.rs.in").read_text()
modules = []
for name in NAMES:
    path = json.dumps(str(source / "src/math" / (name + ".rs")))
    modules.extend(
        [f"#[path = {path}] mod source_{name};", f"use source_{name}::{name};"]
    )
rust = rust.replace("// SOURCE_MODULES", "\n".join(modules))
rust += (ROOT / "blood/elementary_reference.rs.in").read_text()
rust = rust.replace("fn main() {", "fn main() {\n    elementary_tests();")

if "--table" in sys.argv:
    rust = rust.replace("fn main() {", "fn boundary_tests() {", 1)
    rust += "\nfn main() { private_table(); }\n"
(work / "src/main.rs").write_text(rust)
output = subprocess.check_output(
    ["/usr/bin/env", "cargo", "run", "--offline", "--quiet"],
    cwd=work,
)
if "--table" in sys.argv:
    sys.stdout.buffer.write(output)
else:
    # Pack generated numeric rows without changing a value or native coverage.
    lines = output.decode().splitlines()
    packed = []
    pending = []
    for line in lines:
        if line.startswith("        ("):
            pending.append(line.strip())
            if len(pending) == 16:
                packed.append("        " + "".join(pending))
                pending = []
        else:
            if pending:
                packed.append("        " + "".join(pending))
                pending = []
            packed.append(line)
    (ROOT / "blood/hep_spectral/math_tests.blood").write_text("\n".join(packed) + "\n")
    print("Generated locked-source native Blood boundary tests")
