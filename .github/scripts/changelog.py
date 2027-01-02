"""Turns the commits between two points into the news of a version.

Usage: python3 .github/scripts/changelog.py FROM TO VERSION [--write]
Prints them for the release or, with --write, adds them to CHANGELOG.md, so both always agree.

Each commit on main is the title of a pull request, "Area: what changes (#12)". The areas in
INTERNAL don't change the app, so they are left out.
"""

import re
import subprocess
import sys
from pathlib import Path

CHANGELOG = Path(__file__).parents[2] / "CHANGELOG.md"
REPO = "https://github.com/hpaez/sorteos-by-bs97"
INTERNAL = {"Changelog", "CI", "Dependencies", "Docs", "Internal", "Release", "Server", "Tests", "Tools"}
NUMBER = re.compile(r"\(#(\d+)\)$")


def news(subjects: list[str]) -> str:
    """The lines of a version, from the subjects of its commits, oldest first."""
    kept = [s for s in subjects if s.partition(":")[0] not in INTERNAL]
    lines = [f"- {NUMBER.sub(rf'([#\1]({REPO}/pull/\1))', subject)}\n" for subject in kept]
    return "".join(lines) or "Internal improvements.\n"


def add(changelog: str, version: str, text: str) -> str:
    """Puts a version on top of the others, unless it is already there."""
    heading = f"## [{version}]({REPO}/releases/tag/v{version})"
    if heading in changelog:
        return changelog
    intro, separator, older = changelog.partition("\n## ")
    return f"{intro}\n{heading}\n\n{text}{separator}{older}"


def subjects(start: str, end: str) -> list[str]:
    log = ["git", "log", "--reverse", "--format=%s", f"{start}..{end}"]
    return subprocess.run(log, check=True, capture_output=True, encoding="utf-8").stdout.splitlines()


def main() -> None:
    start, end, version, *options = sys.argv[1:]
    text = news(subjects(start, end))
    if options == ["--write"]:
        updated = add(CHANGELOG.read_text(encoding="utf-8"), version, text)
        CHANGELOG.write_text(updated, encoding="utf-8", newline="\n")
    else:
        print(text, end="")


if __name__ == "__main__":
    main()
