"""Collect the attribution files of dependencies linked into an installer."""
import json
from pathlib import Path
import subprocess
import sys


def cargo(*args):
    return subprocess.check_output(["cargo", *args], text=True)


target = sys.argv[1]
metadata = json.loads(cargo(
    "metadata", "--locked", "--format-version", "1", "--filter-platform", target
))
used = set(cargo(
    "tree", "--locked", "--target", target, "--edges", "normal", "--prefix", "none",
    "--format", "{p}",
).replace(" (*)", "").splitlines())
direct = metadata["resolve"]["root"]
destination = Path(sys.argv[2])
destination.mkdir(parents=True, exist_ok=True)
summary = ["Dipendenze di ProZipHL / ProZipHL dependencies", ""]

for pkg in sorted(metadata["packages"], key=lambda item: (item["name"], item["version"])):
    if pkg["id"] == direct:
        continue
    label = f"{pkg['name']} v{pkg['version']}"
    if label not in used:
        continue
    base = Path(pkg["manifest_path"]).parent
    summary.append(f"{label} — {pkg['license'] or 'see upstream'}")
    patterns = ("LICENSE*", "LICENCE*", "COPYING*", "NOTICE*", "UNLICENSE*",
                "fonts/*license*", "fonts/OFL.txt", "fonts/UFL.txt", "fonts/Hack-Regular.txt")
    files = {path for pattern in patterns for path in base.glob(pattern) if path.is_file()}
    if pkg["license_file"]:
        files.add(base / pkg["license_file"])
    for path in sorted(files):
        if not path.is_file():
            raise SystemExit(f"Attribution file missing: {path}")
        suffix = "-".join(path.relative_to(base).parts)
        filename = f"{pkg['name']}-{pkg['version']}-{suffix}"
        (destination / filename).write_bytes(path.read_bytes())
        summary.append(f"  {filename}")
    if not files and pkg["repository"]:
        summary.append(f"  {pkg['repository']}")
(destination / "README.txt").write_text("\n".join(summary) + "\n", encoding="utf-8")
