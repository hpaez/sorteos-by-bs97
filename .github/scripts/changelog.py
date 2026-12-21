"""Keeps CHANGELOG.md in step with the pull requests merged into main.

Every pull request into main gets one line in CHANGELOG.md, under the version that merging it will
release. Pull requests that don't release the app (docs, the bot server, CI) go under "Unreleased"
and move into the next version that does. The release workflow reads the version back from here,
so the changelog and the published release always agree.

Subcommands:
  update   add or refresh one pull request's line (run by the Changelog workflow)
  pending  print the newest version in the changelog that has no tag yet (run by Release)
  notes    print the lines of one version, for the release notes
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

Version = tuple[int, int, int]

HEADING = re.compile(r"^## (?:Unreleased|\[?(\d+)\.(\d+)\.(\d+)\]?)")
UNRELEASED = "## Unreleased"


@dataclass
class Section:
    heading: str
    lines: list[str] = field(default_factory=list)

    @property
    def version(self) -> Version | None:
        match = HEADING.match(self.heading)
        if match is None or match.group(1) is None:
            return None
        return (int(match.group(1)), int(match.group(2)), int(match.group(3)))

    @property
    def unreleased(self) -> bool:
        return self.heading.strip() == UNRELEASED

    def has_content(self) -> bool:
        return any(line.strip() for line in self.lines)


def parse_version(text: str) -> Version | None:
    match = re.fullmatch(r"v?(\d+)\.(\d+)\.(\d+)", text.strip())
    if match is None:
        return None
    return (int(match.group(1)), int(match.group(2)), int(match.group(3)))


def show(version: Version) -> str:
    return ".".join(str(part) for part in version)


def parse(text: str) -> tuple[list[str], list[Section]]:
    preamble: list[str] = []
    sections: list[Section] = []
    for line in text.splitlines():
        if HEADING.match(line):
            sections.append(Section(line))
        elif sections:
            sections[-1].lines.append(line)
        else:
            preamble.append(line)
    return preamble, sections


def render(preamble: list[str], sections: list[Section]) -> str:
    out = _trim(preamble)
    for section in sections:
        out += ["", section.heading, ""] + _trim(section.lines)
    return "\n".join(out) + "\n"


def _trim(lines: list[str]) -> list[str]:
    start, end = 0, len(lines)
    while start < end and not lines[start].strip():
        start += 1
    while end > start and not lines[end - 1].strip():
        end -= 1
    return lines[start:end]


def versions_in(text: str) -> set[Version]:
    return {s.version for s in parse(text)[1] if s.version is not None}


def next_version(cargo: Version, known: set[Version]) -> Version:
    """Same rule as the release workflow: Cargo.toml's version, or the next patch of its line."""
    in_line = [v for v in known if v[:2] == cargo[:2]]
    if not in_line:
        return cargo
    latest = max(in_line)
    if cargo not in known and cargo > latest:
        return cargo
    return (cargo[0], cargo[1], latest[2] + 1)


def entry(repo: str, number: int, title: str) -> str:
    return f"- {title.strip()} ([#{number}](https://github.com/{repo}/pull/{number}))"


def update(
    text: str,
    *,
    repo: str,
    number: int,
    title: str,
    releases: bool,
    cargo: Version,
    known: set[Version],
) -> str:
    """Puts the pull request's line where merging it will land. Running it again is harmless.

    known: the versions already taken, that is the tags and the versions in main's changelog. A
    version in this file that isn't known was added by an earlier run for this pull request, so
    its lines go back to "Unreleased" before the version is worked out again.
    """
    preamble, sections = parse(text)
    own = re.compile(rf"\[#{number}\]\(")
    for section in sections:
        section.lines = [line for line in section.lines if not own.search(line)]

    pending = Section(UNRELEASED)
    kept: list[Section] = []
    for section in sections:
        if section.unreleased or (section.version is not None and section.version not in known):
            pending.lines += _trim(section.lines)
        elif section.has_content():
            kept.append(section)

    pending.lines.append(entry(repo, number, title))
    if releases:
        version = show(next_version(cargo, known))
        pending.heading = f"## [{version}](https://github.com/{repo}/releases/tag/v{version})"
    return render(preamble, [pending, *kept])


def pending_version(text: str, tags: set[Version]) -> Version | None:
    for section in parse(text)[1]:
        if section.version is not None:
            return section.version if section.version not in tags else None
    return None


def notes(text: str, version: Version) -> str:
    for section in parse(text)[1]:
        if section.version == version:
            return "\n".join(_trim(section.lines))
    return ""


def _versions(values: str) -> set[Version]:
    return {v for v in (parse_version(t) for t in values.split()) if v is not None}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--file", type=Path, default=Path("CHANGELOG.md"))
    commands = parser.add_subparsers(dest="command", required=True)

    up = commands.add_parser("update")
    up.add_argument("--repo", required=True)
    up.add_argument("--number", type=int, required=True)
    up.add_argument("--title", required=True)
    up.add_argument("--releases", choices=["yes", "no"], required=True)
    up.add_argument("--cargo-version", required=True)
    up.add_argument("--tags", default="", help="space-separated tags, such as v3.0.0 v3.0.1")
    up.add_argument("--base-file", type=Path, help="main's CHANGELOG.md")

    pend = commands.add_parser("pending")
    pend.add_argument("--tags", default="")

    note = commands.add_parser("notes")
    note.add_argument("--version", required=True)

    args = parser.parse_args()
    text = args.file.read_text(encoding="utf-8")

    if args.command == "update":
        cargo = parse_version(args.cargo_version)
        if cargo is None:
            print(f"Cargo.toml's version must be numeric: {args.cargo_version}", file=sys.stderr)
            return 1
        known = _versions(args.tags)
        if args.base_file is not None and args.base_file.exists():
            known |= versions_in(args.base_file.read_text(encoding="utf-8"))
        result = update(
            text,
            repo=args.repo,
            number=args.number,
            title=args.title,
            releases=args.releases == "yes",
            cargo=cargo,
            known=known,
        )
        args.file.write_text(result, encoding="utf-8", newline="\n")
    elif args.command == "pending":
        version = pending_version(text, _versions(args.tags))
        if version is not None:
            print(show(version))
    else:
        version = parse_version(args.version)
        print(notes(text, version) if version is not None else "")
    return 0


if __name__ == "__main__":
    sys.exit(main())
