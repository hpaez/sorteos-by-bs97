"""Writes latest.json, the file installed apps read to find a new version.

Tauri's own action can't write it here: it keeps one .msi per platform, and each release has one
per language. This writes one entry per language, named as app/src-tauri/src/updates.rs asks for
them. It fails if an installer isn't signed with the key whose public half the app carries, since
installed apps would refuse that update.
"""

from __future__ import annotations

import argparse
import base64
import json
import re
from datetime import datetime, timezone
from pathlib import Path

LANGUAGES = ("en-US", "es-ES")
PULL_REQUEST_LINK = re.compile(r"\s*\(\[#\d+\]\([^)]*\)\)")


def key_id(encoded: str) -> bytes:
    """The key number in a minisign public key or signature, as Tauri stores them (base64)."""
    payload = base64.b64decode(encoded).decode().splitlines()[1]
    return base64.b64decode(payload)[2:10]


def plain(notes: str) -> str:
    """Changelog lines without Markdown, as the app shows them."""
    lines = (PULL_REQUEST_LINK.sub("", line).rstrip() for line in notes.splitlines())
    lines = (re.sub(r"^#+ .*", "", line) for line in lines)
    return "\n".join(re.sub(r"^- ", "• ", line) for line in lines if line)


def manifest(version: str, notes: str, repo: str, pubkey: str, installers: Path) -> dict:
    platforms = {}
    for language in LANGUAGES:
        [signature] = installers.glob(f"*_{version}_x64_{language}.msi.sig")
        signed = signature.read_text().strip()
        if key_id(signed) != key_id(pubkey):
            raise SystemExit(f"{signature.name} isn't signed with the key in tauri.conf.json")
        # GitHub turns the spaces of an asset's name into dots.
        asset = signature.name.removesuffix(".sig").replace(" ", ".")
        url = f"https://github.com/{repo}/releases/download/v{version}/{asset}"
        platforms[f"windows-x86_64-{language}"] = {"signature": signed, "url": url}
    return {
        "version": version,
        "notes": plain(notes),
        "pub_date": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "platforms": platforms,
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("version", "notes", "repo"):
        parser.add_argument(f"--{name}", required=True)
    for name in ("config", "installers", "output"):
        parser.add_argument(f"--{name}", required=True, type=Path)
    args = parser.parse_args()
    config = json.loads(args.config.read_text(encoding="utf-8"))
    pubkey = config["plugins"]["updater"]["pubkey"]
    content = manifest(args.version, args.notes, args.repo, pubkey, args.installers)
    args.output.write_text(json.dumps(content, indent=2, ensure_ascii=False), encoding="utf-8")


if __name__ == "__main__":
    main()
