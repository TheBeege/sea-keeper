#!/usr/bin/env python3
"""Write SHA256SUMS and latest.json for a release, from the files the release workflow built.

    python3 tools/release_manifest.py <version> <folder with the release files>

latest.json is what the game's updater reads (crates/game/src/update/manifest.rs): the
version, and for each platform and package a file name, size and SHA-256. The game picks a
file by its key, never by name. Every key must be present, or this fails, so a release never
ships a manifest that leaves a platform behind.

SHA256SUMS is the same checksums in the format `sha256sum -c` reads, for people who download
by hand.
"""

import hashlib
import json
import re
import sys
from pathlib import Path

SCHEMA = 1

# Manifest key -> pattern for the file name (see .github/workflows/release.yml).
KEYS = {
    "windows-x64-msi": r"-windows-x64\.msi$",
    "windows-x64-zip": r"-x86_64-pc-windows-msvc\.zip$",
    "macos-dmg": r"-macos-universal\.dmg$",
    "macos-arm64-tar": r"-aarch64-apple-darwin\.tar\.gz$",
    "macos-x64-tar": r"-x86_64-apple-darwin\.tar\.gz$",
    "linux-x64-tar": r"-x86_64-unknown-linux-gnu\.tar\.gz$",
    "linux-x64-deb": r"_amd64\.deb$",
    "linux-x64-rpm": r"\.x86_64\.rpm$",
}

SKIP = {"SHA256SUMS", "latest.json"}


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    version, folder = sys.argv[1], Path(sys.argv[2])
    if not re.fullmatch(r"\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?", version):
        print(f"bad version {version!r}", file=sys.stderr)
        return 2
    files = sorted(p for p in folder.iterdir() if p.is_file() and p.name not in SKIP)
    sums = {p.name: sha256(p) for p in files}

    entries = {}
    for key, pattern in KEYS.items():
        found = [p for p in files if re.search(pattern, p.name) and version in p.name]
        if len(found) != 1:
            names = ", ".join(p.name for p in found) or "none"
            print(f"{key}: expected one file matching {pattern}, found {names}", file=sys.stderr)
            return 1
        p = found[0]
        entries[key] = {"name": p.name, "size": p.stat().st_size, "sha256": sums[p.name]}

    (folder / "SHA256SUMS").write_text("".join(f"{h}  {n}\n" for n, h in sums.items()))
    manifest = {"schema": SCHEMA, "version": version, "files": entries}
    (folder / "latest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(json.dumps(manifest, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
