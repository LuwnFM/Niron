"""Check release version, localized documentation and license consistency."""

import re
import sys
import tomllib
from pathlib import Path


LICENSE_EXPRESSION = "MIT OR Apache-2.0 OR GPL-3.0-only"


def check_licenses(root: Path, package: dict) -> None:
    if package.get("license") != LICENSE_EXPRESSION:
        raise ValueError("Cargo.toml has an unexpected license expression")

    for name in (
        "LICENSE", "LICENSE.ru.md", "LICENSING.md", "REUSE.toml",
        "runtime/LICENSE", "examples/LICENSE", "docs/LICENSE",
        "README.md", "README.ru.md", "CONTRIBUTING.md", "CONTRIBUTING.ru.md",
        "site/README.md", "site/index.html", "site/ru/index.html",
        "docs/policies.ru.md", "docs/repository-metadata.md",
    ):
        if LICENSE_EXPRESSION not in (root / name).read_text(encoding="utf-8"):
            raise ValueError(f"{name} must state the current license options")

    expected = {"MIT.txt", "Apache-2.0.txt", "GPL-3.0-only.txt"}
    actual = {path.name for path in (root / "LICENSES").glob("*.txt")}
    if actual != expected:
        raise ValueError("LICENSES must contain the three standard project licenses")
    for name, heading in (
        ("MIT.txt", "MIT License"),
        ("Apache-2.0.txt", "Apache License"),
        ("GPL-3.0-only.txt", "GNU GENERAL PUBLIC LICENSE"),
    ):
        if heading not in (root / "LICENSES" / name).read_text(encoding="utf-8"):
            raise ValueError(f"Missing standard license text: {name}")


def check(root: Path) -> str:
    package = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["package"]
    check_licenses(root, package)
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
    print(f"Release documentation and license options are consistent for v{version}")
