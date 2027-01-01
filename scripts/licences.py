"""Écrit les licences des bibliothèques et des polices livrées avec le jeu, pour les paquets à télécharger.

Usage : python3 scripts/licences.py > THIRD-PARTY-LICENSES.txt
"""

import json
import subprocess  # nosec B404
import sys
from pathlib import Path

NAMES = ("licen", "copying", "notice", "unlicense")
FONTS = Path(__file__).parent.parent / "crates" / "game" / "assets" / "fonts"


def command(*words: str) -> str:
    return subprocess.run(words, capture_output=True, check=True, encoding="utf-8").stdout  # nosec B603


def main() -> None:
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    host = command("rustc", "-vV").split("host: ")[1].split()[0]
    found = json.loads(command("cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", host))
    used = {node["id"] for node in found["resolve"]["nodes"]}
    texts: dict[str, list[str]] = {}
    print("Lisière is published under GPL-3.0-or-later: see LICENSE.txt. Source code:")
    print("https://github.com/clacharm/lisiere\n\nIt is built with these libraries:\n")
    for package in sorted(found["packages"], key=lambda package: package["name"]):
        if package["source"] is None or package["id"] not in used:
            continue
        name = f"{package['name']} {package['version']}"
        print(f"- {name}: {package['license'] or 'see its text below'}")
        folder = Path(package["manifest_path"]).parent
        for file in sorted(folder.iterdir()):
            if file.is_file() and file.name.lower().startswith(NAMES):
                text = file.read_text(encoding="utf-8", errors="replace").strip()
                texts.setdefault(text, []).append(name)
    for file in sorted(FONTS.glob("*.txt")):
        texts.setdefault(file.read_text(encoding="utf-8").strip(), []).append(f"font: {file.stem}")
    for text, names in texts.items():
        print(f"\n{'=' * 78}\n{', '.join(names)}\n{'=' * 78}\n\n{text}")


if __name__ == "__main__":
    main()
