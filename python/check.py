"""Build a wheel offline and test only its extracted package."""

import os
import runpy
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent


def main() -> None:
    """Build the native reference and replay the Python acceptance tests."""
    backend = runpy.run_path(str(HERE / "build_backend.py"))
    with tempfile.TemporaryDirectory(prefix="hepspectral-python-") as directory:
        dest = Path(directory)
        filename = backend["build_wheel"](str(dest))
        with zipfile.ZipFile(dest / filename) as wheel:
            wheel.extractall(dest / "installed")
            assert "pyrmathhepspectral/py.typed" in wheel.namelist()
            for license_name in ("LICENSE-MIT", "LICENSE-APACHE"):
                assert any(p.endswith("/licenses/" + license_name) for p in wheel.namelist())
        if "--assistant" in sys.argv[1:]:
            env = os.environ | {"PYTHONPATH": str(dest / "installed")}
            subprocess.run(
                [
                    sys.executable,
                    "-m",
                    "unittest",
                    "discover",
                    "-s",
                    str(HERE / "tests"),
                    "-p",
                    "test_assistant.py",
                    "-v",
                ],
                check=True,
                env=env,
            )
            for mode in (["--self-test"], []):
                subprocess.run(
                    [
                        sys.executable,
                        str(ROOT / "tools/check_assistant.py"),
                        "pyrmathhepspectral",
                        *mode,
                    ],
                    check=True,
                    env=env,
                )
            return
        target = HERE / "build/reference"
        backend["_command"](
            [
                "cargo",
                "build",
                "--offline",
                "--release",
                "-j",
                "2",
                "--manifest-path",
                str(ROOT / "Cargo.toml"),
                "--example",
                "python-reference",
                "--locked",
                "--target-dir",
                str(target),
            ]
        )
        reference = target / "release/examples/python-reference"
        if sys.platform == "win32":
            reference = reference.with_suffix(".exe")
        bits = subprocess.run([str(reference)], check=True, capture_output=True, text=True).stdout
        env = os.environ | {
            "PYTHONPATH": str(dest / "installed"),
            "HEP_SPECTRAL_REFERENCE_BITS": bits,
        }
        subprocess.run(
            [
                sys.executable,
                "-c",
                "import sys; import pyrmathhepspectral; assert 'numpy' not in sys.modules",
            ],
            check=True,
            env=env,
        )
        subprocess.run(
            [
                sys.executable,
                "-m",
                "unittest",
                "discover",
                "-s",
                str(HERE / "tests"),
                "-v",
            ],
            check=True,
            env=env,
        )
    print("PYTHON GREEN")


if __name__ == "__main__":
    main()
