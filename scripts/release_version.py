"""Check the stable release tag against both package manifests."""

import argparse
import re
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def project_version() -> tuple[str, str]:
    with (ROOT / "Cargo.toml").open("rb") as cargo:
        rust = tomllib.load(cargo)["workspace"]["package"]["version"]
    with (ROOT / "python/pyproject.toml").open("rb") as pyproject:
        client = tomllib.load(pyproject)["project"]["version"]
    return rust, client


def release_tag(rust: str, client: str, tag: str | None = None) -> str:
    if not re.fullmatch(r"(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}", rust):
        raise ValueError(f"Expected a stable MAJOR.MINOR.PATCH version, got {rust!r}")
    if rust != client:
        raise ValueError(f"Rust version {rust!r} differs from Python version {client!r}")
    expected = f"v{rust}"
    if tag is not None and tag != expected:
        raise ValueError(f"Expected tag {expected!r}, got {tag!r}")
    return expected


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tag", nargs="?")
    args = parser.parse_args()
    try:
        print(release_tag(*project_version(), args.tag))
    except ValueError as error:
        parser.error(str(error))
