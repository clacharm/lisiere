# Lisière

*[Version française](README.md)*

A turn-based tactical board game, at squad level: from May 1940 to the 2000s. For Mac and Linux, free software, free of charge. *Lisière* is the French word for the edge of a wood.

![The home page: at dawn, a column of soldiers follows a tank along the edge of a wood](docs/images/accueil.jpg)

![A battle: the hex map, the counters of both sides, the troops on the left and the panel on the right](docs/images/bataille.jpg)

**[Download the booklet of the game (PDF, in French)](https://github.com/clacharm/lisiere/releases/download/livret/Lisiere-livret.pdf)**: the rules, the screen explained, a first battle step by step and the 270 units.

## The game

Counters, stacks of units, a line of sight to watch, morale that breaks: the pleasure of wargames on a hex map, with a computer as the opponent.

- **Six eras**: Second World War, Indochina, Vietnam, Afghanistan, Kuwait 1991 and the 2000s, plus imaginary battles between two eras.
- **Fifty-three battles**, to play one by one in any order, or in ten campaigns where the teams that survive become veterans.
- **A computer with three levels**, which does not cheat: it knows neither the hidden units nor the dice to come.
- **Help during the game**: advice worked out by the computer, tips on every troop, the mission to read again.
- **From the farm to the front**: maps from 14 × 10 hexes to 200 × 200, which is 10 km a side.
- **Everything can be changed**: a map editor, a battle editor, and text files for the rest.
- **Everything is original**: rules, values, maps and drawings are made for Lisière. The project is not tied to any game publisher.

![Counters of several armies, before and after they were drawn again](docs/pions/planche.png)

## Running the game

You need [Rust](https://rustup.rs). On Fedora, also install:

```bash
sudo dnf install gcc-c++ pkgconf-pkg-config libX11-devel alsa-lib-devel systemd-devel wayland-devel libxkbcommon-devel
```

Then, on Mac and on Linux alike:

```bash
git clone https://github.com/clacharm/lisiere.git
cd lisiere
cargo run -j 4                 # the menu
cargo run -j 4 -- village      # straight into a battle: the name of a file of data/scenarios or data/extensions/*/scenarios
cargo run -j 4 -- --reprendre  # straight into the game under way
cargo run -j 4 -- --langue en  # in English, whatever the settings say
```

To install it and then start it like any other application:

```bash
scripts/installer.sh
```

On Mac, it creates `/Applications/Lisière.app`; on Linux, `~/.local/bin/lisiere` and an entry in the menu (not tried yet). Running it again updates the game, without touching the saved games. The first build takes several minutes.

The game speaks French and English. The first time, it takes the language of the system if that is English, otherwise French. The settings (F2) change it at once, and the choice is kept. The options of the command line and the messages of the command-line tool are in French.

The games are in `~/Library/Application Support/lisiere` on Mac and `~/.local/share/lisiere` on Linux; `--parties` chooses another folder. A game saved with other rules, or with a scenario changed since, is refused with a message, and its file stays where it is.

The game is tried on Mac; on Linux, only the build is checked for now, on Ubuntu.

## Playing

1. In the menu, **Battles**: choose “The farm at the edge of the wood” to begin.
2. A click chooses a unit or a stack and shows where it can go; a second click sends it there. Clicking the stack again takes only a part of it.
3. In the fire phases, choosing a unit outlines its targets. Under the mouse, each chance to hit is shown; a click fires.
4. **Enter** ends the phase. A green dot counts the units that can still act.
5. The attacker wins if it holds every objective at the end of the last turn.

When the enemy attacks your troops, the view goes to the attack by itself, then comes back to where you were.

| To | Do |
|---|---|
| Move the map | two fingers, right button held or arrow keys |
| Zoom | pinch (Mac), Ctrl + two fingers (Linux) or wheel |
| See the whole map | Space |
| Next unit, deselect | Tab, Esc |
| Ask for advice | C |
| Read the mission again | O |
| Read the tips | I |
| See your troops | T |
| Board or unload, turn | E, R |
| Call an aircraft, fire a flare | V, F |
| See the battle in relief, or flat | B |
| Turn around it, in relief | Z and X, the buttons at the bottom of the map, Alt + two fingers or middle button |
| Settings, save, menu | F2, F5, F10 |

![The advice of the computer: the order it suggests, its arrow on the map and the reason](docs/images/conseil.jpg)

The full rules are in [docs/RULES.md](docs/RULES.md) (in French: [docs/REGLES.md](docs/REGLES.md)). The game shows the same file: the “Rules” button of the menu, of the help, or of a chosen unit, which then shows only what is about that unit. The [document of the counters](docs/PIONS.html), in French, shows every unit with its strong points, its weak points and how to use it.

## Playing against another AI

With [Ollama](https://ollama.com) running on the same computer: settings (F2), “Look for an AI on this computer”, then choose a model. Another program can play too, at the address given with `--ia`: [docs/API.md](docs/API.md) (in French) explains what it receives and what it answers.

## Making maps

In the game: menu, “Map editor”. You draw with the mouse, generate a map, or redo a part of one. A map has 10 to 200 hexes a side; a hex is 50 m wide. Maps are saved in the folder of the player, and are used to make scenarios.

![The map editor](docs/images/editeur.jpg)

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

Everything is in `data/`, and each file begins with its own instructions, in French. A map is a plain grid of letters: `b` for a wood, `=` for a road, `M` for a house. A second grid, `heights`, gives the height of each hex if you want, from 0 to 3. In a scenario, `turn = 3` brings units in as reinforcements on the third turn. `night = 7` makes the first seven turns night turns, and `flares` gives flares to a side. `air` gives it aircraft to call, `works` wire (`wire`) and mines (`mines`): see `data/scenarios/line.toml`. A campaign, in `data/campaigns/`, is a list of scenarios.

Every text shown to the player has two lines: `name.fr`, which is required, and `name.en`. Without the English line, the game shows the French one in both languages.

Another war goes in `data/extensions/<name>/`, with the same files and an `extension.toml` that gives its name: the menu makes a button for it. See `data/extensions/vietnam/`.

After a change, this command explains each mistake, in French:

```bash
cargo run -p lisiere-tool -- verifier
```

## Making the documents again

```bash
uv run --no-project --with pillow --with fonttools scripts/pions.py  # docs/PIONS.html, with the counters painted by the game
uv run --no-project scripts/livret.py                                # the chapters of the booklet drawn from the game
cd docs/livret && bookai compile                                     # the PDF (or: latexmk -lualatex livret.tex)
```

## How the code is organised

- `crates/rules`: the rules, without any display.
- `crates/game`: the window, with [Bevy](https://bevy.org).
- `crates/tool`: the command-line tool.
- `data`: the content of the game.

## Taking part

Ideas, mistakes, maps, scenarios or code: see [CONTRIBUTING.md](CONTRIBUTING.md) (in French). What has changed: [CHANGELOG.md](CHANGELOG.md) (in French).

## Licence

[GPL-3.0-or-later](LICENSE). The fonts keep their own licences, shipped in `crates/game/assets/fonts`: Fira Sans (OFL) and Special Elite (Apache 2.0).
