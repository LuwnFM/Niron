"""Check the release version, both README links and the localized release notes."""

import re
import sys
import tomllib
from pathlib import Path


def check(root: Path) -> str:
    package = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]
    version = package["version"]
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        raise ValueError(f"expected a three-part release version, found {version}")

    locked = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))["package"]
    local_versions = [
        item["version"] for item in locked
        if item["name"] == package["name"] and "source" not in item
    ]
    if local_versions != [version]:
        raise ValueError(f"Cargo.lock must contain the local package at {version}")

    notes_path = f"docs/releases/{version}.md"
    for filename, label in (
        ("README.md", "Release notes"),
        ("README.ru.md", "Заметки к выпуску"),
    ):
        lines = (root / filename).read_text(encoding="utf-8").splitlines()
        markers = [line for line in lines if line.startswith(f"**{label}**")]
        expected = f"**{label}** [v{version}]({notes_path})"
        if markers != [expected]:
            raise ValueError(f"{filename} must include exactly one release line: {expected}")

    notes = (root / notes_path).read_text(encoding="utf-8")
    if not notes.startswith(f"# Niron {version}\n"):
        raise ValueError(f"{notes_path} must start with '# Niron {version}'")
    sections = re.split(r"^## (English|Русский)\s*$", notes, flags=re.MULTILINE)
    if len(sections) != 5 or sections[1::2] != ["English", "Русский"]:
        raise ValueError(f"{notes_path} must have English and Русский sections")
    if any(not body.strip() for body in sections[2::2]):
        raise ValueError(f"{notes_path} must include content in both languages")
    return version


if __name__ == "__main__":
    try:
        version = check(Path(__file__).resolve().parents[1])
    except (OSError, ValueError, KeyError) as error:
        sys.exit(f"Release documentation: {error}")
    print(f"Release documentation is consistent for v{version}")
