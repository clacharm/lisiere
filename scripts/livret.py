#!/usr/bin/env -S uv run --no-project
"""Écrit les chapitres du livret tirés du jeu, en français et en anglais : règles, terrains, batailles et unités.

À lancer depuis la racine du projet, puis `bookai compile` dans docs/livret (français) et dans docs/booklet (anglais).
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
# Chaque livret a ses chapitres ; le style et les images communes restent dans docs/livret.
FOLDERS = {"fr": ROOT / "docs/livret/chapitres", "en": ROOT / "docs/booklet/chapters"}
COUNTERS = ROOT / "docs/pions/apres"
WARNING = {
    "fr": "% Écrit par scripts/livret.py : ne pas modifier à la main.\n",
    "en": "% Written by scripts/livret.py: do not edit by hand.\n",
}
# Une guerre ou une armée ne commence pas tout en bas d'une page.
KEEP = r"\needspace{12\baselineskip}"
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


def tex(text: str, lang: str) -> str:
    """Un texte simple, avec le gras et le code de Markdown."""
    text = "".join(SPECIAL.get(letter, letter) for letter in text)
    text = re.sub(r"\*\*(.+?)\*\*", r"\\textbf{\1}", text)
    text = re.sub(r"`(.+?)`", r"\\texttt{\1}", text)
    opening, closing = (r"\\og{}", r"\\fg{}") if lang == "fr" else ("“", "”")
    return re.sub(r"«\s*", opening, re.sub(r"\s*»", closing, text)).replace("'", "’")


def write(name: str, text: str, lang: str) -> None:
    FOLDERS[lang].mkdir(parents=True, exist_ok=True)
    (FOLDERS[lang] / f"{name}.tex").write_text(WARNING[lang] + text.rstrip() + "\n", encoding="utf-8")


def rules(lang: str) -> str:
    title, file, last = {
        "fr": ("Les règles", "RULES_fr.md", "## Valeurs à régler"),
        "en": ("The rules", "RULES.md", "## Values to tune"),
    }[lang]
    lines = [rf"\chapter{{{title}}}"]
    listed = False
    text = (ROOT / "docs" / file).read_text(encoding="utf-8")
    for line in ("## " + text.split("## ", 1)[1]).splitlines():
        if line.startswith(last):
            break
        item = line.startswith("- ")
        if item != listed and (item or line.strip()):
            lines.append(r"\begin{itemize}" if item else r"\end{itemize}")
            listed = item
        if line.startswith("## "):
            lines.append(rf"\section{{{tex(line[3:], lang)}}}")
        elif item:
            lines.append(rf"\item {tex(line[2:], lang)}")
        elif not line.startswith("<!--"):
            lines.append(tex(line, lang))
    if listed:
        lines.append(r"\end{itemize}")
    return "\n".join(lines) + "\n"


def folders(lang: str) -> list[tuple[str, str, int, Path]]:
    """Chaque guerre : sa clé, son nom, son année et son dossier, dans l'ordre."""
    wars = [("base", {"fr": "Seconde Guerre mondiale", "en": "Second World War"}[lang], 1940, DATA)]
    for file in DATA.glob("extensions/*/extension.toml"):
        about = load(file)
        wars.append((file.parent.name, about["name"][lang], about.get("year") or 9999, file.parent))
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
        image = Image.frombytes("RGBA", size, content[8:])
        image.thumbnail((480, 480))
        image.quantize(256).save(target / f"{file.stem}.png", optimize=True)


# Ce que le tableau ne dit pas, par terrain.
REMARKS = {
    "fr": {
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
    },
    "en": {
        "open": "You move fast there, but nothing protects you.",
        "road": "The fastest terrain, above all for vehicles.",
        "field": "The wheat hides a little, without stopping the view.",
        "wood": "The way of the infantry: in cover and out of sight.",
        "house": "The best cover. This is where you hold an objective.",
        "water": "Only landing craft and ships go there.",
        "bridge": "A narrow passage, which engineers can destroy or repair.",
        "ford": "You cross the water on foot, slowly and in the open.",
        "rocks": "Very good cover, slow to reach and closed to vehicles.",
        "sand": "It slows men down. Landing craft run aground on it to unload.",
        "gate": "In the battles between the eras, reinforcements come out of it.",
        "jungle": "You see nothing and move with difficulty; the enemy hides in it.",
        "paddy": "In the open and in the water: cross quickly, or keep away.",
        "hut": "Light cover, which hides better than it protects.",
        "crater": "A hollow in the ground: you take cover in it and still see.",
        "crystal": "It stops the view and vehicles. Go round it or hide behind it.",
        "lava": "Only those who fly pass over it.",
        "chasm": "Only those who fly cross it. Look for the way round.",
        "mushroom": "The forest of other worlds: you see nothing in it.",
        "spire": "A tower of the Swarm, which hides what comes behind.",
        "eggs": "Where the Swarm is born. Often an objective.",
        "dome": "The house of the colonists, on worlds without air.",
        "bulkhead": "Nothing goes through it. Take the door.",
        "door": "It stops the view. Whoever opens it does not know what is waiting.",
        "gear": "The machines of a ship: cover in a bare room.",
        "void": "The void around a ship. Nobody goes there.",
    },
}


TERRAINS = {
    "fr": (
        "Les terrains",
        (
            "Chaque image montre une case et ses voisines, comme sur la carte. L’abri protège des tirs. "
            "Les points sont ceux du mouvement pour entrer sur la case."
        ),
    ),
    "en": (
        "The terrains",
        (
            "Each picture shows a hex and its neighbours, as on the map. Cover protects from fire. "
            "The points are those of movement to enter the hex."
        ),
    ),
}


def cost(who: str, points: int | None, lang: str) -> str:
    """Ce qu'il en coûte d'entrer sur une case : « à pied : 2 points »."""
    sign, closed = (" : ", "interdit") if lang == "fr" else (": ", "closed")
    return who + sign + (f"{points} point{'s' if points > 1 else ''}" if points else closed)


def terrains(lang: str) -> str:
    title, about = TERRAINS[lang]
    lines = [rf"\chapter{{{title}}}", about + r"\par\medskip"]
    words = {
        "fr": ("abri", "aucun abri", "à pied", "véhicules", "bloque la vue", "laisse voir au loin"),
        "en": ("cover", "no cover", "on foot", "vehicles", "blocks the view", "leaves the view open"),
    }[lang]
    for key, terrain in table("terrains.toml").items():
        cover = f"{words[0]} {terrain['cover']}" if terrain["cover"] else words[1]
        foot, wheels = terrain["movement"], terrain.get("vehicles", terrain["movement"])
        sight = words[4] if terrain["blocks_sight"] else words[5]
        facts = ", ".join([cover, cost(words[2], foot, lang), cost(words[3], wheels, lang), sight])
        name, remark = tex(terrain["name"][lang], lang), REMARKS[lang].get(key, "")
        lines.append(rf"\terrain{{terrains/{key}.png}}{{{name}}}{{{tex(facts, lang)}}}{{{remark}}}")
    return "\n".join(lines) + "\n"


def battles(lang: str) -> str:
    title, campaign_word, alone_word = {
        "fr": ("Les batailles", "Campagne : ", "Batailles seules"),
        "en": ("The battles", "Campaign: ", "Single battles"),
    }[lang]
    lines = [rf"\chapter{{{title}}}"]
    for _, name, _, folder in folders(lang):
        scenarios = {file.stem: load(file) for file in sorted(folder.glob("scenarios/*.toml"))}
        campaigns = [load(file) for file in folder.glob("campaigns/*.toml")]
        campaigns.sort(key=lambda campaign: campaign.get("year", 9999))
        if not scenarios:
            continue
        lines.append(KEEP)
        lines.append(rf"\section{{{tex(name, lang)}}}")
        told: set[str] = set()
        for campaign in campaigns:
            lines.append(rf"\subsection{{{campaign_word}{tex(campaign['name'][lang], lang)}}}")
            lines += [
                r"\begin{enumerate}",
                *(entry(scenarios[key], lang) for key in campaign["battles"]),
                r"\end{enumerate}",
            ]
            told |= set(campaign["battles"])
        alone = [scenarios[key] for key in scenarios if key not in told]
        if alone:
            entries = [entry(scenario, lang) for scenario in alone]
            lines += [rf"\subsection{{{alone_word}}}", r"\begin{itemize}", *entries, r"\end{itemize}"]
    return "\n".join(lines) + "\n"


def entry(scenario: dict, lang: str) -> str:
    title, briefing = tex(scenario["name"][lang], lang), tex(scenario["briefing"][lang], lang)
    return rf"\item \textbf{{{title}}} ({scenario['turns']} {'tours' if lang == 'fr' else 'turns'}). {briefing}"


VALUES = {
    "fr": {
        "strength": "effectif",
        "fire": "feu",
        "range": "portée",
        "morale": "moral",
        "movement": "mouvement",
        "pierce": "perce",
    },
    "en": {
        "strength": "strength",
        "fire": "fire",
        "range": "range",
        "morale": "morale",
        "movement": "movement",
        "pierce": "pierces",
    },
}


def values(unit: dict, lang: str) -> str:
    parts = [f"{word} {unit[key]}" for key, word in VALUES[lang].items() if key != "pierce" or unit.get(key)]
    if "armour" in unit:
        front, side = unit["armour"]["front"], unit["armour"]["side"]
        if lang == "fr":
            parts.append(f"blindage {front} de face, {side} de flanc")
        else:
            parts.append(f"armour {front} in front, {side} on the side")
    return ", ".join(parts)


TROOPS = {
    "fr": (
        "Les troupes",
        (
            "Les armées sont rangées par époque. Pour chaque unité : ses valeurs, ses points forts, "
            "ses points faibles et la façon de s’en servir."
        ),
    ),
    "en": (
        "The troops",
        (
            "The armies are sorted by era. For each unit: its values, its strong points, "
            "its weak points and how to use it."
        ),
    ),
}


def units(lang: str) -> tuple[str, list[str]]:
    texts = load(ROOT / "docs/pions" / ("textes.toml" if lang == "fr" else "textes_en.toml"))
    nations, missing = table("nations.toml"), []
    lines = [rf"\chapter{{{TROOPS[lang][0]}}}", TROOPS[lang][1]]
    for key, name, _, folder in folders(lang):
        file = folder / "units.toml"
        if not file.exists():
            continue
        armies: dict[str, list] = {}
        for unit_key, unit in load(file).items():
            armies.setdefault(unit["nation"], []).append((unit_key, unit))
        lines += [KEEP, rf"\section{{{tex(name, lang)}}}", tex(texts["epoques"].get(key, ""), lang)]
        for nation, members in armies.items():
            lines += [
                KEEP,
                rf"\subsection{{{tex(nations[nation]['name'][lang], lang)}}}",
                tex(texts["armees"].get(nation, ""), lang),
                r"\par\medskip",
            ]
            for unit_key, unit in members:
                picture = COUNTERS / f"{unit_key}.png"
                if unit_key not in texts["unites"] or not picture.exists():
                    missing.append(unit_key)
                    continue
                title, facts = tex(unit["name"][lang], lang), tex(values(unit, lang), lang)
                about = tex(texts["unites"][unit_key], lang)
                lines.append(rf"\unite{{../pions/apres/{unit_key}.png}}{{{title}}}{{{facts}}}{{{about}}}")
    return "\n".join(lines) + "\n", missing


def main() -> int:
    if len(sys.argv) > 1:
        pictures(Path(sys.argv[1]))
    version = load(ROOT / "Cargo.toml")["workspace"]["package"]["version"]
    lost = 0
    for lang, names in (
        ("fr", ("regles", "terrains", "batailles", "unites")),
        ("en", ("rules", "terrains", "battles", "units")),
    ):
        write("version", f"Version {version}", lang)
        text, missing = units(lang)
        for name, chapter in zip(names, (rules(lang), terrains(lang), battles(lang), text), strict=True):
            write(name, chapter, lang)
        if missing:
            print(
                f"{lang} : {len(missing)} unité(s) sans image ou sans texte : {', '.join(missing[:12])}",
                file=sys.stderr,
            )
        lost += len(missing)
    return int(lost > 0)


if __name__ == "__main__":
    sys.exit(main())
