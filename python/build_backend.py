"""Offline PEP 517 wheel builder using the standard library and, when needed, Cargo."""

import base64
import csv
import hashlib
import io
import os
import re
import shutil
import subprocess
import sys
import sysconfig
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
NAME = "pyrmathhepspectral"
VERSION = re.search(
    r'^version = "([^"]+)"', (HERE / "pyproject.toml").read_text(), re.MULTILINE
)[1]
DIST_INFO = f"{NAME}-{VERSION}.dist-info"


def _command(arguments: list[str]) -> None:
    """Run a build tool without a shell, with a checked exit status."""
    executable = shutil.which(arguments[0])
    if executable is None:
        raise FileNotFoundError(arguments[0])
    subprocess.run([executable, *arguments[1:]], check=True)  # noqa: S603


_SUFFIXES = (".so", ".dylib", ".dll")


def _shipped_libraries() -> list[Path]:
    """List the native libraries that a workflow put in the _lib folder."""
    folder = HERE / NAME / "_lib"
    if not folder.is_dir():
        return []
    return sorted(p for p in folder.iterdir() if p.suffix in _SUFFIXES)


def _built_library() -> Path:
    """Build python/native with Cargo and return the library file."""
    manifest = HERE / "native/Cargo.toml"
    target = Path(os.environ.get("CARGO_TARGET_DIR", HERE / "native/target"))
    if not target.is_absolute():
        target = HERE / target
    shipped = _shipped_libraries()
    if len(shipped) > 1:
        message = "the _lib folder must hold exactly one native library"
        raise RuntimeError(message)
    library = shipped[0] if shipped else _built_library()
    entries = {
        f"{NAME}/{p.name}": p.read_bytes()
        for p in (HERE / NAME).iterdir()
        if p.is_file() and (p.suffix == ".py" or p.name == "py.typed")
    }
    entries[f"{NAME}/_lib/{library.name}"] = library.read_bytes()
    entries[f"{DIST_INFO}/METADATA"] = _metadata().encode()
    entries[f"{DIST_INFO}/WHEEL"] = _wheel().encode()
    for license_name in ("LICENSE-MIT", "LICENSE-APACHE"):
        entries[f"{DIST_INFO}/licenses/{license_name}"] = (
            HERE / license_name
        ).read_bytes()
    record = io.StringIO(newline="")
    writer = csv.writer(record)
    for path, content in sorted(entries.items()):
        digest = (
            base64.urlsafe_b64encode(hashlib.sha256(content).digest())
            .rstrip(b"=")
            .decode()
        )
        writer.writerow([path, "sha256=" + digest, len(content)])
    record_path = f"{DIST_INFO}/RECORD"
    writer.writerow([record_path, "", ""])
    entries[record_path] = record.getvalue().encode()
    dest = Path(wheel_directory)
    dest.mkdir(parents=True, exist_ok=True)
    filename = f"{NAME}-{VERSION}-{_tag()}.whl"
    with zipfile.ZipFile(dest / filename, "w", zipfile.ZIP_DEFLATED) as wheel:
        for path, content in sorted(entries.items()):
            wheel.writestr(path, content)
    return filename


if __name__ == "__main__":
    print(build_wheel(str(HERE / "dist")))
