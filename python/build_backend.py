"""Offline PEP 517 wheel builder using the standard library and, when needed, Cargo."""

import base64
import csv
import hashlib
import io
import json
import os
import re
import shutil
import subprocess
import sysconfig
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
NAME = "pyrmathhepspectral"
VERSION = re.findall(
    r'^version = "([^"]+)"', (HERE / "pyproject.toml").read_text(), re.MULTILINE
)[0]
DIST_INFO = f"{NAME}-{VERSION}.dist-info"


def _command(arguments: list[str]) -> None:
    """Run a build tool without a shell, with a checked exit status."""
    executable = shutil.which(arguments[0])
    if executable is None:
        raise FileNotFoundError(arguments[0])
    subprocess.run([executable, *arguments[1:]], check=True)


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
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    if not target.is_absolute():
        target = ROOT / target
    _command(
        [
            "cargo",
            "build",
            "--offline",
            "--locked",
            "--release",
            "-j",
            "2",
            "--manifest-path",
            str(manifest),
            "--target-dir",
            str(target),
        ],
    )
    for name in (
        "libpyrmathhepspectral_native.so",
        "libpyrmathhepspectral_native.dylib",
        "pyrmathhepspectral_native.dll",
    ):
        if (target / "release" / name).is_file():
            return target / "release" / name
    message = "Cargo did not produce the native library"
    raise FileNotFoundError(message)


def get_requires_for_build_wheel(config_settings: dict | None = None) -> list[str]:
    """No Python build dependency is required."""
    del config_settings
    return []


def _metadata() -> str:
    return (
        f"Metadata-Version: 2.4\nName: {NAME}\nVersion: {VERSION}\n"
        "Requires-Python: >=3.10\nLicense-Expression: MIT OR Apache-2.0\n"
        "License-File: LICENSE-MIT\nLicense-File: LICENSE-APACHE\nLicense-File: NOTICE\n"
        "Summary: Typed spectral recipes for particle physics\n"
        "Description-Content-Type: text/markdown\n\n" + (HERE / "README.md").read_text()
    )


def _tag() -> str:
    return "py3-none-" + sysconfig.get_platform().replace("-", "_").replace(".", "_")


def _wheel() -> str:
    return (
        f"Wheel-Version: 1.0\nGenerator: local\nRoot-Is-Purelib: false\nTag: {_tag()}\n"
    )


def prepare_metadata_for_build_wheel(
    metadata_directory: str, config_settings: dict | None = None
) -> str:
    """Write wheel metadata without installing anything."""
    del config_settings
    dest = Path(metadata_directory) / DIST_INFO
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "METADATA").write_text(_metadata())
    (dest / "WHEEL").write_text(_wheel())
    return DIST_INFO


def _package_data() -> list[str]:
    """Read the declared package data from the project configuration."""
    text = (HERE / "pyproject.toml").read_text()
    section = text.split("[tool.hepspectral.package-data]", 1)[1]
    declaration = re.findall(r"^files\s*=\s*(\[[^\]]*\])", section, re.MULTILINE)
    return json.loads(declaration[0])


def build_wheel(
    wheel_directory: str,
    config_settings: dict | None = None,
    metadata_directory: str | None = None,
) -> str:
    """Bundle the native library in a platform wheel."""
    del config_settings, metadata_directory
    shipped = _shipped_libraries()
    if len(shipped) > 1:
        message = "the _lib folder must hold exactly one native library"
        raise RuntimeError(message)
    library = shipped[0] if shipped else _built_library()
    package_data = _package_data()
    entries = {
        f"{NAME}/{p.name}": p.read_bytes()
        for p in (HERE / NAME).iterdir()
        if p.is_file() and (p.suffix in (".py", ".pyi") or p.name in package_data)
    }
    entries[f"{NAME}/_lib/{library.name}"] = library.read_bytes()
    entries[f"{DIST_INFO}/METADATA"] = _metadata().encode()
    entries[f"{DIST_INFO}/WHEEL"] = _wheel().encode()
    for license_name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        path = HERE / license_name
        if not path.is_file():
            path = ROOT / license_name
        entries[f"{DIST_INFO}/licenses/{license_name}"] = path.read_bytes()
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
