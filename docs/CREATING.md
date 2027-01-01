# Making maps and battles

*[Version française](CREATING_fr.md)*

To play, see the [README](../README.md). Run the commands from the folder of the project.

## Making maps

In the game: menu, “Map editor”. You draw with the mouse, generate a map, or redo a part of one. A map has 10 to 200 hexes a side; a hex is 50 m wide. Maps are saved in the folder of the player, and are used to make scenarios.

![The map editor](images/editeur.jpg)

On the command line:

```bash
cargo run -p lisiere-tool -- generer ma-carte --type riviere --largeur 40 --hauteur 26 --bois 30 --graine 7
cargo run -p lisiere-tool -- generer ma-carte --type ville --refaire D3:K12 --graine 8  # only a part of it
cargo run -- --carte ma-carte  # look at it
```

Types: `plaine` (plain), `foret` (forest), `riviere` (river), `cote` (coast), `montagne` (mountain), `desert`, `ville` (town). Another seed (`--graine`) gives another map. `generer --help` lists every option. The map is written in `data/maps/`: it can be used by a scenario or touched up by hand.

## Creating a scenario in the game

Menu, “Scenario editor”: you start from a map, your own or one of the game, or from a copy of a scenario of the game (`cargo run -- --composer village`). Tabs set the battle (name, briefing, number of turns), the sides (2 to 4, nation, alliance, who attacks), the units and their turn of arrival, the obstacles, the aircraft and the objectives. Units, obstacles and objectives are placed with a click on the map; what is impossible is refused with the reason. Cmd + Z (Ctrl + Z on Linux) undoes. The “Battle” tab says what is still missing, then offers to try the battle.

Scenarios are in the `scenarios` folder next to the saved games, saved at each change. They appear at the top of “Battles”. A game begun before a change to its scenario may be refused.

## Creating a map or a scenario by hand

Everything is in `data/`, and each file begins with its own instructions, in French. A map is a plain grid of letters: `b` for a wood, `=` for a road, `M` for a house. A second grid, `heights`, gives the height of each hex if you want, from 0 to 3. `world = "moon"` puts the map elsewhere than on the Earth: `moon`, `mars`, `asteroid`, `ice`, `fire`, `mauve`, `hive`, `ship` or `nest` (the inside of a ship of the Swarm). The "Place" button of the editor does the same. In a scenario, `turn = 3` brings units in as reinforcements on the third turn. `night = 7` makes the first seven turns night turns, and `flares` gives flares to a side. `air` gives it aircraft to call, `works` wire (`wire`) and mines (`mines`): see `data/scenarios/line.toml`. A campaign, in `data/campaigns/`, is a list of scenarios.

Every text shown to the player has two lines: `name.fr`, which is required, and `name.en`. Without the English line, the game shows the French one in both languages.

Another war goes in `data/extensions/<name>/`, with the same files and an `extension.toml` that gives its name: the menu makes a button for it. See `data/extensions/vietnam/`. With `against`, it fights an army of another war: see `data/extensions/invasion/`.

After a change, this command explains each mistake, in French:

```bash
cargo run -p lisiere-tool -- verifier
```

## Making the documents again

```bash
uv run --no-project --with pillow --with fonttools scripts/pions.py  # docs/COUNTERS.html and COUNTERS_fr.html, with the counters painted by the game
uv run --no-project scripts/livret.py                                # the chapters of the booklet drawn from the game
(cd docs/booklet && bookai compile)                                  # the PDF (or: latexmk -lualatex booklet.tex)
(cd docs/livret && bookai compile)                                   # the French one
```
