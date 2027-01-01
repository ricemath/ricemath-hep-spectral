"""Generate native boundary tests from the locked libm source, without downloads.

Run from the repository root with python3 -I blood/generate_math_tests.py.
The temporary Rust program only generates test assertions. Blood never links it.
"""

import json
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
        ["cargo", "metadata", "--offline", "--format-version", "1"],
        cwd=ROOT,
    )
)
package = next(p for p in metadata["packages"] if p["name"] == "libm")
if package["version"] != "0.2.16":
    raise SystemExit(
        "review the Blood translation before changing the locked libm version"
    )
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

(work / "src/main.rs").write_text(rust)
output = subprocess.check_output(
    [
        "cargo",
        "run",
        "--offline",
        "--quiet",
        "--manifest-path",
        str(work / "Cargo.toml"),
    ],
    cwd=ROOT,
)
text = output.decode()
checks = {
    "assert k_cos(x, 0.0).to_bits() == row.1": "math_check_bits(row.0, k_cos(x, 0.0).to_bits(), row.1)",
    "assert k_sin(x, 0.0, 0).to_bits() == row.2": "math_check_bits(row.0, k_sin(x, 0.0, 0).to_bits(), row.2)",
    "assert k_sin(x, tail, 1).to_bits() == row.3": "math_check_bits(row.0, k_sin(x, tail, 1).to_bits(), row.3)",
    "assert k_cosf(x).to_bits() == row.4": "math_check_bits(row.0, k_cosf(x).to_bits().to_u64(), row.4.to_u64())",
    "assert k_sinf(x).to_bits() == row.5": "math_check_bits(row.0, k_sinf(x).to_bits().to_u64(), row.5.to_u64())",
    "assert got.1.to_bits() == row.2": "math_check_bits(row.0, got.1.to_bits(), row.2)",
    "assert got.2.to_bits() == row.3": "math_check_bits(row.0, got.2.to_bits(), row.3)",
}
for old, new in checks.items():
    text = text.replace(old, new)
text = text.replace("math_check_bits(row.0,", "math_check_bits(")
text += """
priv fn math_check_bits(actual: u64, expected: u64) {
    assert actual == expected
}
"""
(ROOT / "blood/hep_spectral/math_tests.blood").write_text(text)
print("Generated locked-source native Blood boundary tests")
