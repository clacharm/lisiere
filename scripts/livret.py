#!/usr/bin/env -S uv run --no-project
"""Écrit les chapitres du livret tirés du jeu : règles, terrains, batailles et unités.

À lancer depuis la racine du projet, puis `bookai compile` dans docs/livret.
Les images des pions viennent de docs/pions/nouveaux ; un pion sans image est signalé.
"""

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data"
OUT = ROOT / "docs/livret/chapitres"
COUNTERS = ROOT / "docs/pions/nouveaux"
WARNING = "% Écrit par scripts/livret.py : ne pas modifier à la main.\n"
SPECIAL = {
    "\\": r"\textbackslash{}",
    "{": r"\{",
    "}": r"\}",
    "%": r"\%",
    "&": r"\&",
    "#": r"\#",
    "_": r"\_",
    "$": r"\$",
    "~": r"\textasciitilde{}",
    "^": r"\textasciicircum{}",
    "÷": r"$\div$",
    "×": r"$\times$",
}


def load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def tex(text: str) -> str:
    """Un texte simple, avec le gras et le code de Markdown."""
    text = "".join(SPECIAL.get(letter, letter) for letter in text)
    text = re.sub(r"\*\*(.+?)\*\*", r"\\textbf{\1}", text)
    text = re.sub(r"`(.+?)`", r"\\texttt{\1}", text)
    return re.sub(r"«\s*", r"\\og{}", re.sub(r"\s*»", r"\\fg{}", text)).replace("'", "’")


def write(name: str, text: str) -> None:
    (OUT / f"{name}.tex").write_text(WARNING + text.rstrip() + "\n", encoding="utf-8")


def rules() -> str:
    lines = [r"\chapter{Les règles}"]
    listed = False
    for line in (ROOT / "docs/REGLES.md").read_text(encoding="utf-8").split("## ", 1)[1].join(["## ", ""]).splitlines():
        if line.startswith("## Valeurs à régler"):
            break
        item = line.startswith("- ")
        if item != listed and (item or line.strip()):
            lines.append(r"\begin{itemize}" if item else r"\end{itemize}")
            listed = item
        if line.startswith("## "):
            lines.append(rf"\section{{{tex(line[3:])}}}")
        elif item:
            lines.append(rf"\item {tex(line[2:])}")
        elif not line.startswith("<!--"):
            lines.append(tex(line))
    if listed:
        lines.append(r"\end{itemize}")
    return "\n".join(lines) + "\n"


def folders() -> list[tuple[str, str, int, Path]]:
    """Chaque guerre : sa clé, son nom, son année et son dossier, dans l'ordre."""
    wars = [("base", "Seconde Guerre mondiale", 1940, DATA)]
    for file in DATA.glob("extensions/*/extension.toml"):
        about = load(file)
        wars.append((file.parent.name, about["name"]["fr"], about.get("year") or 9999, file.parent))
    return sorted(wars, key=lambda war: war[2])


def table(name: str) -> dict:
    files = [DATA / name, *sorted(DATA.glob(f"extensions/*/{name}"))]
    return {key: value for file in files if file.exists() for key, value in load(file).items()}


def terrains() -> str:
    lines = [
        r"\chapter{Les terrains}",
        r"L’abri protège des tirs. Les points sont ceux du mouvement ; un tiret veut dire que l’unité ne passe pas.",
        r"\begin{center}\begin{tabular}{@{}lcccl@{}}\toprule",
        r"\textbf{Terrain} & \textbf{Abri} & \textbf{À pied} & \textbf{Véhicule} & \textbf{Vue}\\\midrule",
    ]
    for terrain in table("terrains.toml").values():
        foot, wheels = terrain["movement"], terrain.get("vehicles", terrain["movement"])
        sight = "arrêtée" if terrain["blocks_sight"] else "libre"
        cells = [tex(terrain["name"]["fr"]), terrain["cover"], foot or "—", wheels or "—", sight]
        lines.append(" & ".join(map(str, cells)) + r"\\")
    return "\n".join([*lines, r"\bottomrule\end{tabular}\end{center}"]) + "\n"


def battles() -> str:
    lines = [r"\chapter{Les batailles}"]
    for _, name, _, folder in folders():
        scenarios = {file.stem: load(file) for file in sorted(folder.glob("scenarios/*.toml"))}
        campaigns = [load(file) for file in folder.glob("campaigns/*.toml")]
        campaigns.sort(key=lambda campaign: campaign.get("year", 9999))
        if not scenarios:
            continue
        lines.append(rf"\section{{{tex(name)}}}")
        told: set[str] = set()
        for campaign in campaigns:
            lines.append(rf"\subsection{{Campagne : {tex(campaign['name']['fr'])}}}")
            lines += [r"\begin{enumerate}", *(entry(scenarios[key]) for key in campaign["battles"]), r"\end{enumerate}"]
            told |= set(campaign["battles"])
        alone = [scenarios[key] for key in scenarios if key not in told]
        if alone:
            lines += [r"\subsection{Batailles seules}", r"\begin{itemize}", *map(entry, alone), r"\end{itemize}"]
    return "\n".join(lines) + "\n"


def entry(scenario: dict) -> str:
    title, briefing = tex(scenario["name"]["fr"]), tex(scenario["briefing"]["fr"])
    return rf"\item \textbf{{{title}}} ({scenario['turns']} tours). {briefing}"


def values(unit: dict) -> str:
    parts = [
        f"effectif {unit['strength']}",
        f"feu {unit['fire']}",
        f"portée {unit['range']}",
        f"moral {unit['morale']}",
        f"mouvement {unit['movement']}",
    ]
    if unit.get("pierce"):
        parts.append(f"perce {unit['pierce']}")
    if "armour" in unit:
        parts.append(f"blindage {unit['armour']['front']} de face, {unit['armour']['side']} de flanc")
    return ", ".join(parts)


def units() -> tuple[str, list[str]]:
    texts = load(ROOT / "docs/pions/textes.toml")
    nations, missing = table("nations.toml"), []
    lines = [
        r"\chapter{Les troupes}",
        "Les armées sont rangées par époque. Pour chaque unité : ses valeurs, ses points forts, ses points faibles et la façon de s’en servir.",
    ]
    for key, name, _, folder in folders():
        file = folder / "units.toml"
        if not file.exists():
            continue
        armies: dict[str, list] = {}
        for unit_key, unit in load(file).items():
            armies.setdefault(unit["nation"], []).append((unit_key, unit))
        lines += [rf"\section{{{tex(name)}}}", tex(texts["epoques"].get(key, ""))]
        for nation, members in armies.items():
            lines += [
                rf"\subsection{{{tex(nations[nation]['name']['fr'])}}}",
                tex(texts["armees"].get(nation, "")),
                r"\par\medskip",
            ]
            for unit_key, unit in members:
                picture = COUNTERS / f"{unit_key}.png"
                if unit_key not in texts["unites"] or not picture.exists():
                    missing.append(unit_key)
                    continue
                path = f"../pions/nouveaux/{unit_key}.png"
                lines.append(
                    rf"\unite{{{path}}}{{{tex(unit['name']['fr'])}}}{{{tex(values(unit))}}}{{{tex(texts['unites'][unit_key])}}}"
                )
    return "\n".join(lines) + "\n", missing


def main() -> int:
    for name, make in (("regles", rules), ("terrains", terrains), ("batailles", battles)):
        write(name, make())
    if not (ROOT / "docs/pions/textes.toml").exists():
        print("docs/pions/textes.toml manque : pas de chapitre des troupes", file=sys.stderr)
        write("unites", "\\chapter{Les troupes}\nÀ venir.\n")
        return 1
    text, missing = units()
    write("unites", text)
    if missing:
        print(f"{len(missing)} unité(s) sans image ou sans texte : {', '.join(missing[:12])}", file=sys.stderr)
    return int(bool(missing))


if __name__ == "__main__":
    sys.exit(main())
