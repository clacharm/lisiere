#!/usr/bin/env python3
"""Assemble le livret des pions : docs/PIONS.html.

Usage, depuis la racine du dépôt :

    uv run --no-project --with pillow --with fonttools scripts/pions.py

Le script fait peindre tous les pions par le jeu, sans fenêtre (un test ignoré de
crates/game/src/figures.rs écrit une image brute par unité), les range dans docs/pions/apres/,
puis assemble la page avec les textes de docs/pions/textes.toml et les anciens pions gardés dans
docs/pions/avant/. La page écrit les valeurs sur les pions comme le fait le plateau, avec la même
police, réduite aux chiffres.

    --bruts DOSSIER     reprend des images brutes déjà peintes, au lieu de relancer cargo
    --planche FICHIER   écrit aussi une planche PNG avant/après d'une vingtaine de pions
    --archiver DOSSIER  range dans docs/pions/avant/ des images brutes peintes par une ancienne
                        version du jeu (à faire une fois, avant de changer le dessin)

Il s'arrête si une unité n'a pas de texte, ou si un texte ne correspond à aucune unité.
"""

from __future__ import annotations

import argparse
import base64
import html
import io
import math
import os
import re
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data"
PAGES = ROOT / "docs" / "pions"
BEFORE = PAGES / "avant"
AFTER = PAGES / "apres"
FONTS = ROOT / "crates" / "game" / "assets" / "fonts"
# Côté des images de la page, en pixels : affichées deux fois plus petites, nettes sur un écran fin.
SIDE = 168
INK = (0x1E, 0x1D, 0x18, 255)

# L'ordre des unités d'une armée : l'infanterie, ses armes, les canons, puis ce qui roule, vole et flotte.
ORDER = [
    "squad", "scouts", "gunners", "leader", "spy", "sniper", "engineers", "rocket", "mortar", "gun", "flak",
    "armouredcar", "lighttank", "tank", "halftrack", "truck", "helicopter", "barge", "tankbarge", "ship",
]  # fmt: skip
SAMPLE = [
    "french_assault", "french_leader", "french_machine_gun", "french_sniper", "german_tiger",
    "us_sherman", "soviet_t34", "british_churchill", "italian_bersaglieri", "us_cruiser",
    "fic_legion", "fic_paras", "vm_guerrillas", "vn_us_huey", "vc_guerrillas",
    "nva_rpg", "sov80_mi24", "muj_leader", "us91_abrams", "irq91_t72",
]  # fmt: skip


def load(path: Path) -> dict:
    with path.open("rb") as file:
        return tomllib.load(file)


def eras() -> list[dict]:
    """Les époques dans l'ordre, chacune avec ses nations et leurs unités."""
    folders = [("base", DATA, "Seconde Guerre mondiale", 1939)]
    for folder in sorted((DATA / "extensions").iterdir()):
        if (folder / "units.toml").is_file():
            about = load(folder / "extension.toml")
            folders.append((folder.name, folder, about["name"]["fr"], about.get("year", 9999)))
    folders.sort(key=lambda era: era[3])
    found = []
    for key, folder, name, _ in folders:
        nations = load(folder / "nations.toml")
        units = load(folder / "units.toml")
        armies = []
        for nation, about in nations.items():
            own = [(unit, kind) for unit, kind in units.items() if kind["nation"] == nation]
            own.sort(key=lambda pair: ORDER.index(pair[1].get("figures", "squad")))
            armies.append({"key": nation, **about, "units": own})
        found.append({"key": key, "name": name, "armies": armies})
    return found


def typography(text: str) -> str:
    """Apostrophes courbes et espaces insécables, puis les caractères réservés de HTML."""
    text = text.replace("'", "\u2019")
    text = re.sub(r" ([;!?»])", "\u202f\\1", text)
    text = re.sub(r" :", "\u00a0:", text)
    text = text.replace("« ", "«\u00a0")
    # Un nom de matériel ne se coupe pas à son trait d'union : T-34, RPG-7.
    text = re.sub(r"(?<=[A-Z0-9])-(?=\d)", "\u2011", text)
    text = re.sub(r"(\d) (%|points?\b|cases?\b|hommes?\b|pièces?\b|tirs?\b)", "\\1\u00a0\\2", text)
    return html.escape(text, quote=False)


def before_name(kind: dict, beret: bool = True) -> str:
    """Le fichier de l'ancien pion : il ne dépendait que de la nation, des figures et du béret."""
    name = f"{kind['nation']}-{kind.get('figures', 'squad')}"
    if beret and "beret" in kind:
        name += "-" + kind["beret"].lstrip("#")
    return name + ".png"


def before(kind: dict) -> Path | None:
    """Le fichier de l'ancien pion d'une unité, s'il a été gardé."""
    for beret in (True, False):
        path = BEFORE / before_name(kind, beret)
        if path.exists():
            return path
    return None


def digits() -> str:
    """La police des valeurs du plateau, réduite aux chiffres et au trait d'union."""
    from fontTools import subset

    options = subset.Options()
    font = subset.load_font(str(FONTS / "FiraSans-Bold.ttf"), options)
    subsetter = subset.Subsetter(options)
    subsetter.populate(text="0123456789-")
    subsetter.subset(font)
    out = io.BytesIO()
    font.save(out)
    return uri(out.getvalue(), "font/ttf")


def raw(path: Path) -> Image.Image:
    pixels = path.read_bytes()
    side = math.isqrt(len(pixels) // 4)
    return Image.frombytes("RGBA", (side, side), pixels)


def printed(picture: Image.Image, kind: dict) -> Image.Image:
    """Les valeurs que le plateau écrit sur le pion : feu, portée et moral en bas, hommes en haut."""
    picture = picture.copy()
    unit = picture.width / 64
    draw = ImageDraw.Draw(picture)

    def write(text: str, size: float, x: float, y: float) -> None:
        font = ImageFont.truetype(str(FONTS / "FiraSans-Bold.ttf"), round(size * unit))
        draw.text(((32 + x) * unit, (32 - y) * unit), text, font=font, fill=INK, anchor="mm")

    write(f"{kind['fire']}-{kind['range']}-{kind['morale']}", 14, 0, -17.5)
    write(str(kind["strength"]), 11, 19, 19.5)
    return picture


def packed(picture: Image.Image) -> bytes:
    """Un PNG léger : réduit, puis ramené à une palette."""
    small = picture.resize((SIDE, SIDE), Image.LANCZOS)
    small = small.quantize(128, method=Image.Quantize.FASTOCTREE)
    out = io.BytesIO()
    small.save(out, "PNG", optimize=True)
    return out.getvalue()


def paint(folder: Path) -> None:
    """Fait peindre tous les pions par le jeu, sans fenêtre."""
    command = ["cargo", "test", "-j", "2", "-p", "lisiere", "--locked", "--", "--ignored", "every_counter"]
    subprocess.run(command, cwd=ROOT, check=True, env={**os.environ, "LISIERE_PIONS": str(folder)})


def archive(folder: Path, units: dict) -> None:
    BEFORE.mkdir(parents=True, exist_ok=True)
    for key, kind in units.items():
        target = BEFORE / before_name(kind)
        if not target.exists():
            target.write_bytes(packed(raw(folder / f"{key}.rgba")))


def uri(data: bytes, kind: str = "image/png") -> str:
    return f"data:{kind};base64,{base64.b64encode(data).decode()}"


def values(kind: dict) -> tuple[str, str]:
    """Les valeurs principales, puis ce que l'unité a de particulier."""
    vehicle = "armour" in kind
    counted = "véhicules" if vehicle else "pièces" if kind.get("counted") == "weapons" else "hommes"
    if kind["strength"] == 1:
        counted = counted.rstrip("s")
    main = [
        (str(kind["strength"]), counted),
        (str(kind["fire"]), "feu"),
        (str(kind["range"]), "portée"),
        (str(kind["morale"]), "moral"),
        (str(kind["movement"]), "mouvement"),
    ]
    main = "".join(f"<span><b>{value}</b> {html.escape(label)}</span>" for value, label in main)
    traits = []
    if vehicle:
        traits.append(f"blindage {kind['armour']['front']} de face, {kind['armour']['side']} de flanc")
    if kind.get("pierce"):
        traits.append(f"perce {kind['pierce']}")
    if kind.get("piercing"):
        traits.append("l'abri compte deux fois moins")
    if kind.get("indirect"):
        traits.append("tire par-dessus les obstacles")
    if kind.get("nearest"):
        traits.append(f"pas à moins de {kind['nearest']} cases")
    if kind.get("heavy"):
        traits.append("ne tire pas après avoir bougé")
    if kind.get("precise"):
        traits.append("vise une seule unité")
    if len(kind.get("shots", [])) > 1:
        traits.append(f"{max(kind['shots'])} tirs par tour")
    if kind.get("leader"):
        traits.append("chef")
    if kind.get("civilian"):
        traits.append("passe pour un civil")
    if kind.get("engineer"):
        traits.append("sapeurs")
    if kind.get("charges"):
        traits.append(f"{kind['charges']} charge{'s' if kind['charges'] > 1 else ''} d'explosif")
    if kind.get("reconnaissance"):
        traits.append("repère les pièges")
    if "stealth" in kind:
        stealth = kind["stealth"]
        where = ", même à découvert" if "open" in stealth else ""
        traits.append(f"se cache{where}")
    if kind.get("night_vision"):
        traits.append("voit la nuit")
    if kind.get("carries"):
        what = "unités ou véhicules" if kind.get("ferry") else "unités" if kind["carries"] > 1 else "unité"
        traits.append(f"porte {kind['carries']} {what}")
    if kind.get("flies"):
        traits.append("vole")
    if kind.get("boat"):
        traits.append("sur l'eau profonde")
    if "flak" in kind:
        traits.append(f"antiaérien : {kind['flak']['range']} cases, {kind['flak']['chance']} %")
    traits = "".join(f"<li>{typography(trait)}</li>" for trait in traits)
    return main, traits


STYLE = """
@font-face { font-family: "Special Elite"; src: url(%(title)s) format("truetype"); font-display: swap; }
@font-face { font-family: "Valeurs"; src: url(%(digits)s) format("truetype"); }
:root {
  color-scheme: light dark;
  --paper: #f4f1e4; --card: #fbf9f0; --ink: #1e1d18; --soft: #5d5a4c; --line: #d6d0bb;
  --accent: #b52a22; --tag: #ebe6d3; --board: #7c8a5f;
}
@media (prefers-color-scheme: dark) {
  :root:not([data-theme="light"]) {
    --paper: #191a15; --card: #22241d; --ink: #ebe7d8; --soft: #a9a593; --line: #3a3c31;
    --accent: #e0685c; --tag: #2e3027; --board: #3f4a31;
  }
}
:root[data-theme="dark"] {
  --paper: #191a15; --card: #22241d; --ink: #ebe7d8; --soft: #a9a593; --line: #3a3c31;
  --accent: #e0685c; --tag: #2e3027; --board: #3f4a31;
}
* { box-sizing: border-box; }
html { scroll-behavior: smooth; }
body {
  margin: 0; background: var(--paper); color: var(--ink);
  font: 16px/1.55 "Fira Sans", -apple-system, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
  -webkit-text-size-adjust: 100%%;
}
main { max-width: 1180px; margin: 0 auto; padding: 0 20px 80px; }
h1, h2, h3 { font-family: "Special Elite", "Courier New", monospace; font-weight: 400; line-height: 1.15; }
h1 { font-size: clamp(2.2rem, 6vw, 3.6rem); margin: 0; letter-spacing: .01em; }
h2 { font-size: clamp(1.6rem, 4vw, 2.3rem); margin: 0 0 .3em; }
h3 { font-size: 1.45rem; margin: 0; }
h4 { font-size: 1.06rem; margin: 0; line-height: 1.25; }
p { margin: 0 0 .7em; }
a { color: inherit; }
header.titre { padding: 56px 0 28px; border-bottom: 3px double var(--line); margin-bottom: 28px; }
header.titre p.sous { font-size: 1.15rem; color: var(--soft); max-width: 46em; margin: .6em 0 0; }
.clair-sombre {
  float: right; font: inherit; font-size: .85rem; color: var(--soft); background: none;
  border: 1px solid var(--line); border-radius: 999px; padding: .25em .9em; cursor: pointer;
}
.avant-propos { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 28px 40px; }
.avant-propos h2 { font-size: 1.35rem; }
.avant-propos ul { margin: 0; padding-left: 1.1em; }
.avant-propos li { margin-bottom: .35em; }
.lire { display: grid; grid-template-columns: 132px 1fr; gap: 16px; align-items: start; }
.lire .pion { --cote: 132px; }
.pion { position: relative; display: block; width: var(--cote); height: var(--cote); color: #1e1d18;
  font-family: "Valeurs", "Fira Sans", "Helvetica Neue", Arial, sans-serif; font-weight: 700; line-height: 1; }
.pion img { display: block; width: 100%%; height: 100%%; }
.pion b { position: absolute; transform: translate(-50%%, -50%%); white-space: nowrap; }
.pion .v { left: 50%%; top: 77.6%%; font-size: calc(var(--cote) * .2188); }
.pion .h { left: 79.7%%; top: 19.8%%; font-size: calc(var(--cote) * .1719); }
.note { color: var(--soft); font-size: .93rem; }
nav.sommaire {
  margin: 36px 0 8px; padding: 22px 24px; background: var(--card); border: 1px solid var(--line);
  border-radius: 10px;
}
nav.sommaire ol { list-style: none; margin: 0; padding: 0; display: grid; gap: 14px 32px;
  grid-template-columns: repeat(auto-fit, minmax(250px, 1fr)); }
nav.sommaire a { text-decoration: none; }
nav.sommaire a:hover { text-decoration: underline; }
nav.sommaire .epoque { font-family: "Special Elite", "Courier New", monospace; font-size: 1.12rem; }
nav.sommaire ul { list-style: none; margin: .3em 0 0; padding: 0; color: var(--soft); font-size: .95rem; }
nav.sommaire ul li { display: flex; gap: .5em; align-items: baseline; }
nav.sommaire ul small { margin-left: auto; font-variant-numeric: tabular-nums; }
.pastille { display: inline-block; width: .8em; height: .8em; border-radius: 2px; flex: none;
  border: 1px solid rgb(0 0 0 / .25); align-self: center; }
section.epoque { margin-top: 64px; }
section.epoque > header { border-top: 3px double var(--line); padding-top: 22px; }
section.epoque > header p { max-width: 50em; color: var(--soft); font-size: 1.05rem; }
.retour { float: right; font-size: .85rem; color: var(--soft); }
section.armee { margin-top: 38px; }
section.armee > header {
  display: flex; gap: 14px; align-items: flex-start; padding: 12px 16px; border-radius: 8px;
  background: var(--card); border: 1px solid var(--line); border-left: 10px solid var(--nation);
}
section.armee > header p { margin: .3em 0 0; color: var(--soft); max-width: 60em; }
.unites { display: grid; grid-template-columns: repeat(auto-fill, minmax(500px, 1fr)); gap: 16px; margin-top: 16px; }
article.unite {
  display: grid; grid-template-columns: auto 1fr; gap: 14px 18px; padding: 14px 16px 12px;
  background: var(--card); border: 1px solid var(--line); border-radius: 8px;
  break-inside: avoid; page-break-inside: avoid;
}
.pions { display: flex; gap: 8px; align-self: start; background: var(--board); border-radius: 6px; padding: 6px 6px 3px; }
.pions figure { margin: 0; text-align: center; }
.pions .pion { --cote: 88px; }
.pions figcaption { font-size: .68rem; letter-spacing: .08em; text-transform: uppercase; color: #fff; opacity: .85;
  padding-top: 1px; }
.pions .petit { --cote: 44px; margin: 4px auto 0; }
.valeurs { display: flex; flex-wrap: wrap; gap: 2px 12px; margin: .25em 0 .3em; font-size: .92rem; color: var(--soft);
  font-variant-numeric: tabular-nums; }
.valeurs b { color: var(--ink); font-size: 1.05em; }
ul.traits { list-style: none; margin: 0 0 .55em; padding: 0; display: flex; flex-wrap: wrap; gap: 4px; }
ul.traits li { background: var(--tag); border-radius: 4px; padding: 0 .5em; font-size: .78rem; color: var(--soft); }
article.unite p { margin: 0; font-size: .95rem; }
footer { margin-top: 72px; padding-top: 18px; border-top: 1px solid var(--line); color: var(--soft); font-size: .88rem; }
@media (max-width: 560px) {
  .unites { grid-template-columns: 1fr; }
  article.unite { grid-template-columns: 1fr; }
  .pions { justify-self: start; }
}
@media print {
  :root, :root[data-theme="dark"], :root:not([data-theme="light"]) {
    --paper: #fff; --card: #fff; --ink: #000; --soft: #333; --line: #bbb; --accent: #000; --tag: #eee;
    --board: #7c8a5f;
  }
  @page { margin: 12mm; }
  html { font-size: 9.5pt; }
  body { font-size: 1rem; line-height: 1.4; }
  main { max-width: none; padding: 0; }
  .clair-sombre, .retour { display: none; }
  header.titre { padding-top: 0; }
  nav.sommaire { break-inside: avoid; }
  section.epoque { break-before: page; margin-top: 0; }
  section.armee > header { break-after: avoid; }
  .unites { display: block; columns: 2; column-gap: 10px; }
  article.unite { display: block; padding: 8px 10px; margin: 0 0 8px; }
  article.unite::after { content: ""; display: block; clear: both; }
  .pions { float: left; margin: 2px 10px 4px 0; }
  .pions, .pastille, section.armee > header { -webkit-print-color-adjust: exact; print-color-adjust: exact; }
  .pions .pion { --cote: 60px; }
  .pions .petit { display: none; }
  a { text-decoration: none; }
}
"""

SCRIPT = """
document.querySelector('.clair-sombre').addEventListener('click', () => {
  const root = document.documentElement;
  const dark = root.dataset.theme ? root.dataset.theme === 'dark'
    : matchMedia('(prefers-color-scheme: dark)').matches;
  root.dataset.theme = dark ? 'light' : 'dark';
});
"""


def counter(source: str, kind: dict, alt: str, small: bool = False) -> str:
    """Un pion dans la page : son image, et ses valeurs écrites par-dessus."""
    return (
        f'<span class="pion{" petit" if small else ""}"><img src="{source}" alt="{alt}" loading="lazy">'
        f'<b class="v" aria-hidden="true">{kind["fire"]}-{kind["range"]}-{kind["morale"]}</b>'
        f'<b class="h" aria-hidden="true">{kind["strength"]}</b></span>'
    )


def page(found: list[dict], texts: dict, pictures: dict[str, tuple[str | None, str]]) -> str:
    total = sum(len(army["units"]) for era in found for army in era["armies"])
    units = {key: kind for era in found for army in era["armies"] for key, kind in army["units"]}
    fonts = {"title": uri((FONTS / "SpecialElite-Regular.ttf").read_bytes(), "font/ttf"), "digits": digits()}
    out = [
        '<!DOCTYPE html>\n<html lang="fr">\n<head>\n<meta charset="utf-8">',
        '<meta name="viewport" content="width=device-width, initial-scale=1">',
        "<title>Les pions de Lisière</title>",
        f"<style>{STYLE % fonts}</style>\n</head>\n<body>\n<main>",
        '<header class="titre"><button class="clair-sombre" type="button">Clair / sombre</button>',
        "<h1>Les pions de Lisière</h1>",
        f'<p class="sous">{typography(f"Les {total} unités du jeu, par époque et par armée : l{chr(39)}ancien pion, le nouveau, et pour chacune ses forces, ses faiblesses et la façon de s{chr(39)}en servir.")}</p></header>',
    ]
    sample = pictures["french_assault"][1]
    changed = [
        "Les soldats ne sont plus des silhouettes noires : ils portent la tenue de leur armée, un visage, et un volume éclairé d'en haut à gauche.",
        "Chaque armée a sa coiffure : casque Adrian, casque allemand, casque plat britannique, casque colonial, chapeau conique, chapeau de brousse, pakol, turban, casque moderne. La Légion garde son béret vert, les parachutistes leur béret rouge.",
        "Chaque char, automitrailleuse, hélicoptère et canon a sa propre silhouette : on distingue un Tigre d'un Panther, un T-34 d'un Sherman.",
        "Deux unités différentes d'une même armée n'ont plus jamais le même pion : la mitrailleuse est sur trépied, l'équipe d'appui a son fusil-mitrailleur, le corps franc porte le bonnet.",
        "La carte a une bande claire pour les valeurs, une plaque pour le nombre d'hommes et un filet autour.",
    ]
    read = [
        "En haut à gauche, la marque de la nation. En haut à droite, les hommes ou les pièces qui restent.",
        "En bas, trois valeurs : feu, portée, moral. Elles sont écrites par le jeu, comme ici.",
        "Sous chaque paire, le nouveau pion à la taille où on le voit souvent sur le plateau.",
    ]
    out.append('<div class="avant-propos"><section><h2>Ce qui a changé</h2><ul>')
    out += [f"<li>{typography(line)}</li>" for line in changed]
    out.append('</ul></section><section><h2>Lire un pion</h2><div class="lire">')
    out.append(counter(sample, units["french_assault"], "Le pion d\u2019une équipe d\u2019assaut française") + "<ul>")
    out += [f"<li>{typography(line)}</li>" for line in read]
    note = (
        "Dans les textes, « perce sept fois sur dix » reprend la règle du perçage : une arme perce une fois sur deux "
        "un blindage égal à sa force, avec 20 points de plus ou de moins par cran d'écart. Il faut encore toucher : "
        "cela dépend du feu, du moral de la cible et de son abri. Toutes les valeurs viennent des fichiers de data/ ; "
        "les règles complètes sont dans docs/RULES_fr.md."
    )
    out.append(f'</ul></div><p class="note">{typography(note)}</p></section></div>')

    out.append('<nav class="sommaire" id="sommaire"><ol>')
    for era in found:
        out.append(f'<li><a class="epoque" href="#{era["key"]}">{typography(era["name"])}</a><ul>')
        for army in era["armies"]:
            out.append(
                f'<li><span class="pastille" style="background:{army["color"]}"></span>'
                f'<a href="#{army["key"]}">{typography(army["name"]["fr"])}</a>'
                f"<small>{len(army['units'])}</small></li>"
            )
        out.append("</ul></li>")
    out.append("</ol></nav>")

    for era in found:
        out.append(f'<section class="epoque" id="{era["key"]}"><header>')
        out.append('<a class="retour" href="#sommaire">↑ Sommaire</a>')
        out.append(f"<h2>{typography(era['name'])}</h2><p>{typography(texts['epoques'][era['key']])}</p></header>")
        for army in era["armies"]:
            out.append(f'<section class="armee" id="{army["key"]}" style="--nation:{army["color"]}"><header><div>')
            out.append(f"<h3>{typography(army['name']['fr'])}</h3>")
            out.append(f"<p>{typography(texts['armees'][army['key']])}</p></div></header>")
            out.append('<div class="unites">')
            for key, kind in army["units"]:
                old, new = pictures[key]
                name = typography(kind["name"]["fr"])
                main, traits = values(kind)
                out.append(f'<article class="unite" id="{key}"><div class="pions">')
                if old:
                    old = counter(old, kind, f"Ancien pion : {name}")
                    out.append(f"<figure>{old}<figcaption>Avant</figcaption></figure>")
                small = counter(new, kind, "", small=True)
                new = counter(new, kind, f"Nouveau pion : {name}")
                out.append(f"<figure>{new}<figcaption>Après</figcaption>{small}</figure>")
                out.append(f'</div><div><h4>{name}</h4><div class="valeurs">{main}</div>')
                if traits:
                    out.append(f'<ul class="traits">{traits}</ul>')
                out.append(f"<p>{typography(texts['unites'][key])}</p></div></article>")
            out.append("</div></section>")
        out.append("</section>")
    credit = (
        "Lisière, jeu libre sous licence GPL-3.0-or-later. Tous les pions sont dessinés par le code du jeu "
        "(crates/game/src/figures.rs), sans image. Page assemblée par scripts/pions.py à partir de data/ et de "
        "docs/pions/textes.toml. Titres en Special Elite (licence Apache 2.0)."
    )
    out.append(f"<footer>{typography(credit)}</footer>\n</main>\n<script>{SCRIPT}</script>\n</body>\n</html>\n")
    return "\n".join(out)


def board(path: Path, units: dict, after: dict[str, Image.Image]) -> None:
    """Une planche : pour une vingtaine d'unités, l'ancien pion puis le nouveau."""
    side, gap, columns = 150, 14, 5
    pair = 2 * side + gap
    rows = math.ceil(len(SAMPLE) / columns)
    sheet = Image.new("RGB", (columns * (pair + 2 * gap) + gap, rows * (side + 46) + 2 * gap), (0x7C, 0x8A, 0x5F))
    draw = ImageDraw.Draw(sheet)
    font = ImageFont.truetype(str(FONTS / "FiraSans-Medium.ttf"), 17)
    for index, key in enumerate(SAMPLE):
        kind = units[key]
        x = gap + (index % columns) * (pair + 2 * gap) + gap // 2
        y = gap + (index // columns) * (side + 46)
        old = before(kind)
        old = old and printed(Image.open(old).convert("RGBA"), kind)
        for offset, picture in ((0, old), (side + gap, printed(after[key], kind))):
            if picture:
                picture = picture.resize((side, side), Image.LANCZOS)
                sheet.paste(picture, (x + offset, y), picture)
        draw.text((x + side, y + side + 1), "→", font=font, fill="white", anchor="ma")
        draw.text((x + pair / 2, y + side + 20), kind["name"]["fr"], font=font, fill="white", anchor="ma")
    sheet.save(path, optimize=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--bruts", type=Path, help="dossier d'images brutes déjà peintes")
    parser.add_argument("--planche", type=Path, help="écrit aussi une planche PNG avant/après")
    parser.add_argument("--archiver", type=Path, help="range d'anciennes images brutes dans docs/pions/avant/")
    arguments = parser.parse_args()
    found = eras()
    units = {key: kind for era in found for army in era["armies"] for key, kind in army["units"]}
    if arguments.archiver:
        archive(arguments.archiver, units)
        return 0

    texts = load(PAGES / "textes.toml")
    missing = sorted(set(units) - set(texts["unites"]))
    orphans = sorted(set(texts["unites"]) - set(units))
    armies = {army["key"] for era in found for army in era["armies"]}
    missing += sorted(armies - set(texts["armees"])) + sorted({era["key"] for era in found} - set(texts["epoques"]))
    if missing or orphans:
        print(f"Sans texte dans docs/pions/textes.toml : {missing}\nTextes sans unité : {orphans}", file=sys.stderr)
        return 1

    with tempfile.TemporaryDirectory() as scratch:
        folder = arguments.bruts or Path(scratch)
        if not arguments.bruts:
            paint(folder)
        after = {key: raw(folder / f"{key}.rgba") for key in units}
    AFTER.mkdir(parents=True, exist_ok=True)
    for stale in AFTER.glob("*.png"):
        if stale.stem not in units:
            stale.unlink()
    pictures = {}
    for key, kind in units.items():
        new, data = AFTER / f"{key}.png", packed(after[key])
        # Un pion qui n'a pas changé garde son fichier, octet pour octet.
        if not new.exists() or new.read_bytes() != data:
            new.write_bytes(data)
        old = before(kind)
        docs = ROOT / "docs"
        pictures[key] = (old and old.relative_to(docs).as_posix(), new.relative_to(docs).as_posix())
    target = ROOT / "docs" / "PIONS.html"
    target.write_text(page(found, texts, pictures), encoding="utf-8")
    print(f"{target.relative_to(ROOT)} : {len(units)} unités, {target.stat().st_size / 1e3:.0f} ko")
    if arguments.planche:
        board(arguments.planche, units, after)
        print(arguments.planche)
    return 0


if __name__ == "__main__":
    sys.exit(main())
