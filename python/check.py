"""Build a wheel offline and test only its extracted package."""

import os
import runpy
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
                assert any(
                    p.endswith("/licenses/" + license_name) for p in wheel.namelist()
                )
        target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
        if not target.is_absolute():
            target = ROOT / target
        library = next(
            (target / "release/deps").glob("libricemath_hep_spectral*.rlib")
        )
        reference = dest / "reference"
        backend["_command"](
            [
                "rustc",
                "--edition=2024",
                "-D",
                "warnings",
                "-O",
                str(HERE / "tests/reference.rs"),
                "--extern",
                "ricemath_hep_spectral=" + str(library),
                "-L",
                "dependency=" + str(target / "release/deps"),
                "-o",
                str(reference),
            ]
        )
        read_fd, write_fd = os.pipe()
        pid = os.posix_spawn(
            str(reference),
            [str(reference)],
            dict(os.environ),
            file_actions=[
                (os.POSIX_SPAWN_DUP2, write_fd, 1),
                (os.POSIX_SPAWN_CLOSE, read_fd),
            ],
        )
        os.close(write_fd)
        with os.fdopen(read_fd) as pipe:
            bits = pipe.read()
        _, status = os.waitpid(pid, 0)
        assert os.waitstatus_to_exitcode(status) == 0
        env = dict(
            os.environ,
            PYTHONPATH=str(dest / "installed"),
            HEP_SPECTRAL_REFERENCE_BITS=bits,
        )
        pid = os.posix_spawn(sys.executable,
                             [sys.executable, "-m", "unittest", "discover", "-s",
                              str(HERE / "tests"), "-v"], env)
        _, status = os.waitpid(pid, 0)
        code = os.waitstatus_to_exitcode(status)
        if code:
            raise SystemExit(code)
    print("PYTHON GREEN")


if __name__ == "__main__":
    main()
