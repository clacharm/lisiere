#!/usr/bin/env -S uv run --no-project
"""Écrit les chapitres du livret tirés du jeu : règles, terrains, batailles et unités.

À lancer depuis la racine du projet, puis `bookai compile` dans docs/livret.
Avec un dossier en argument, range d'abord les exemples de terrain que le jeu y a peints (il faut alors Pillow) :
    LISIERE_TERRAINS=<dossier> cargo test -p lisiere -- --ignored every_terrain
    uv run --no-project --with pillow scripts/livret.py <dossier>
Les images des pions viennent de docs/pions/apres ; un pion sans image est signalé.
"""

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data"
OUT = ROOT / "docs/livret/chapitres"
COUNTERS = ROOT / "docs/pions/apres"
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
    for line in (ROOT / "docs/RULES_fr.md").read_text(encoding="utf-8").split("## ", 1)[1].join(["## ", ""]).splitlines():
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


def pictures(folder: Path) -> None:
    """Range les exemples de terrain que le jeu a peints : largeur, hauteur, puis les pixels."""
    from PIL import Image  # seulement ici : le reste n'en a pas besoin

    target = ROOT / "docs/livret/images/terrains"
    target.mkdir(parents=True, exist_ok=True)
    for file in sorted(folder.glob("*.rgba")):
        content = file.read_bytes()
        size = tuple(int.from_bytes(content[place : place + 4], "little") for place in (0, 4))
        Image.frombytes("RGBA", size, content[8:]).save(target / f"{file.stem}.png", optimize=True)


# Ce que le tableau ne dit pas, par terrain.
REMARKS = {
    "open": "On y avance vite, mais rien n’y protège.",
    "road": "Le terrain le plus rapide, surtout pour les véhicules.",
    "field": "Les blés cachent un peu, sans arrêter la vue.",
    "wood": "Le chemin de l’infanterie : à l’abri et hors de vue.",
    "house": "Le meilleur abri. C’est là qu’on tient un objectif.",
    "water": "Seuls les barges et les navires y vont.",
    "bridge": "Un passage étroit, que des sapeurs peuvent détruire ou réparer.",
    "ford": "On traverse l’eau à pied, lentement et à découvert.",
    "rocks": "Un très bon abri, long à atteindre et fermé aux véhicules.",
    "sand": "Il ralentit les hommes. Les barges s’y échouent pour débarquer.",
    "gate": "Dans les batailles entre les époques, des renforts en sortent.",
    "jungle": "On n’y voit rien et on y avance mal ; l’ennemi s’y cache.",
    "paddy": "À découvert et dans l’eau : traversez vite, ou évitez.",
    "hut": "Un abri léger, qui cache mieux qu’il ne protège.",
    "crater": "Un creux dans le sol : on s’y abrite, sans perdre la vue.",
    "crystal": "Il arrête la vue et les véhicules. Contournez-le ou cachez-vous derrière.",
    "lava": "Seuls ceux qui volent passent au-dessus.",
    "chasm": "Seuls ceux qui volent la franchissent. Cherchez le passage.",
    "mushroom": "La forêt des autres mondes : on n’y voit rien.",
    "spire": "Une tour de l’Essaim, qui cache ce qui vient derrière.",
    "eggs": "Là où l’Essaim naît. Souvent un objectif.",
    "dome": "La maison des colons, sur les mondes sans air.",
    "bulkhead": "Rien ne la traverse. Prenez la porte.",
    "door": "Elle arrête la vue. Qui l’ouvre ne sait pas ce qui l’attend.",
    "gear": "Les machines d’un vaisseau : un abri dans une salle nue.",
    "void": "Le vide autour d’un vaisseau. Personne n’y va.",
}


def terrains() -> str:
    lines = [
        r"\chapter{Les terrains}",
        "Chaque image montre une case et ses voisines, comme sur la carte. L’abri protège des tirs. "
        "Les points sont ceux du mouvement pour entrer sur la case.\\par\\medskip",
    ]
    for key, terrain in table("terrains.toml").items():
        foot, wheels = terrain["movement"], terrain.get("vehicles", terrain["movement"])
        cost = [
            f"{who} : {points} point{'s' if points > 1 else ''}" if points else f"{who} : interdit"
            for who, points in (("à pied", foot), ("véhicules", wheels))
        ]
        sight = "bloque la vue" if terrain["blocks_sight"] else "laisse voir au loin"
        facts = ", ".join([f"abri {terrain['cover']}" if terrain["cover"] else "aucun abri", *cost, sight])
        name, remark = tex(terrain["name"]["fr"]), REMARKS.get(key, "")
        lines.append(rf"\terrain{{images/terrains/{key}.png}}{{{name}}}{{{tex(facts)}}}{{{remark}}}")
    return "\n".join(lines) + "\n"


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
        "Les armées sont rangées par époque. Pour chaque unité : ses valeurs, ses points forts, "
        "ses points faibles et la façon de s’en servir.",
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
                path = f"../pions/apres/{unit_key}.png"
                lines.append(
                    rf"\unite{{{path}}}{{{tex(unit['name']['fr'])}}}{{{tex(values(unit))}}}{{{tex(texts['unites'][unit_key])}}}"
                )
    return "\n".join(lines) + "\n", missing


def main() -> int:
    if len(sys.argv) > 1:
        pictures(Path(sys.argv[1]))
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
