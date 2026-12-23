"""Offline PEP 517 wheel builder using the standard library, Cargo and a C compiler."""

import base64
import csv
import hashlib
import io
import os
import re
import shlex
import shutil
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
    pid = os.posix_spawn(executable, arguments, dict(os.environ))
    _, status = os.waitpid(pid, 0)
    if os.waitstatus_to_exitcode(status):
        message = f"build tool failed: {arguments[0]} (status {status})"
        raise ChildProcessError(message)


def get_requires_for_build_wheel(config_settings: dict | None = None) -> list[str]:
    """No Python build dependency is required."""
    del config_settings
    return []


def _metadata() -> str:
    return (
        f"Metadata-Version: 2.4\nName: {NAME}\nVersion: {VERSION}\n"
        "Requires-Python: >=3.10\nLicense-Expression: MIT OR Apache-2.0\n"
        "License-File: LICENSE-MIT\nLicense-File: LICENSE-APACHE\n"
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


def build_wheel(
    wheel_directory: str,
    config_settings: dict | None = None,
    metadata_directory: str | None = None,
) -> str:
    """Build the native library and bundle it in a platform wheel."""
    del config_settings, metadata_directory
    cargo_version = re.search(
        r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE
    )[1]
    if cargo_version != VERSION:
        message = "Python and Cargo package versions differ"
        raise ValueError(message)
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
            str(ROOT / "capi/Cargo.toml"),
        ],
    )
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    if not target.is_absolute():
        target = ROOT / target
    archive = target / "release/libricemath_hep_spectral_capi.a"
    build = HERE / "build"
    build.mkdir(exist_ok=True)
    compiler = shlex.split(os.environ.get("CC", "cc"))
    common = [
        "-std=c99",
        "-Wall",
        "-Wextra",
        "-Wpedantic",
        "-Werror",
        "-O2",
        "-fPIC",
        "-I",
        str(ROOT / "capi/include"),
        str(HERE / "callback.c"),
    ]
    if sys.platform == "darwin":
        library = build / "_hepspectral.dylib"
        link = ["-dynamiclib", "-Wl,-force_load," + str(archive)]
    elif sys.platform.startswith("linux"):
        library = build / "_hepspectral.so"
        link = [
            "-shared",
            "-Wl,--whole-archive",
            str(archive),
            "-Wl,--no-whole-archive",
            "-ldl",
            "-lpthread",
            "-lm",
        ]
    else:
        message = "The wheel builder currently supports Linux and macOS"
        raise RuntimeError(message)
    _command([*compiler, *common, *link, "-o", str(library)])
    entries = {
        f"{NAME}/{p.name}": p.read_bytes()
        for p in (HERE / NAME).iterdir()
        if p.suffix == ".py" or p.name == "py.typed"
    }
    entries[f"{NAME}/{library.name}"] = library.read_bytes()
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
