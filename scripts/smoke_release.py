"""Start the unpacked service with the released wheel on an isolated chain."""

import asyncio
import sys
from importlib.metadata import version
from pathlib import Path

from hyperv_api.local_engine import LocalEngine


async def check(directory: Path, expected: str) -> None:
    if version("hyperv-api") != expected:
        raise RuntimeError("Installed client version differs from the tag")
    # LocalEngine checks that the service and the HTTP health response
    # identify the same locally deployed contract.
    async with LocalEngine(directory, binary=directory / "hyperv-core"):
        print(f"HyperV {expected} started and passed its health check")


if __name__ == "__main__":
    asyncio.run(check(Path(sys.argv[1]).resolve(), sys.argv[2]))
