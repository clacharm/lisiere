# Lisière

*[Version française](README.md)*

A turn-based tactical board game, at squad level, set in the Second World War, with an extension on Vietnam. For Mac and Linux, free software, free of charge. *Lisière* is the French word for the edge of a wood.

![The home page: at dawn, a column of soldiers follows a tank along the edge of a wood](docs/images/accueil.jpg)

![The map of the first scenario: a farm at a crossroads, woods, wheat, and the counters of both sides](docs/images/ferme.jpg)

> **Early days.** You can move your units, stack them and fire, turn after turn. The computer plays the other side, at three levels.

## The idea

To find again, on a computer, the pleasure of wargames on a hex map: cardboard counters, stacks of units, a line of sight to watch, morale that breaks.

- **Alone against the computer** to begin with, then up to 4 sides split into teams.
- **Everything can be changed**: nations, terrains, units, maps and scenarios are text files, without touching the program.
- **Everything is original**: rules, values, maps and drawings are made for Lisière. The project is not tied to any game publisher.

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

The menu offers single battles (in the order and on the side you choose), campaigns, the saved games and the settings. During a battle, F10 or the “Menu” button goes back to it, and F5 saves. The game under way is also kept by itself after each order: closing the window loses nothing. For a campaign, you first choose the war, then you play its battles in order. A victory opens the next one, where the teams that have become veterans come back.

The games are in `~/Library/Application Support/lisiere` on Mac and `~/.local/share/lisiere` on Linux; `--parties` chooses another folder. A game saved with other rules, or with a scenario changed since, is refused with a message, and its file stays where it is.

## The rules

They are in [docs/RULES.md](docs/RULES.md), with the list of the values to tune (in French: [docs/REGLES.md](docs/REGLES.md)). The game shows the same file: the “Rules” button of the menu, of the help, or of a chosen unit, which then shows only what is about that unit.

## Making maps

In the game: menu, “Map editor”. You draw with the mouse, generate a map, or redo a part of one. Maps are saved in the folder of the player, and are used to make scenarios.

On the command line:

```bash
cargo run -p lisiere-tool -- generer ma-carte --type riviere --largeur 40 --hauteur 26 --bois 30 --graine 7
cargo run -p lisiere-tool -- generer ma-carte --type ville --refaire D3:K12 --graine 8  # only a part of it
cargo run -- --carte ma-carte  # look at it
```

Types: `plaine` (plain), `foret` (forest), `riviere` (river), `cote` (coast), `montagne` (mountain), `desert`, `ville` (town). Another seed (`--graine`) gives another map. `generer --help` lists every option. The map is written in `data/maps/`: it can be used by a scenario or touched up by hand.

The first build takes several minutes. The game is tried on Mac; on Linux, only the build is checked for now, on Ubuntu.

A click selects a unit or a stack and shows where it can go, a second click moves it. To take only a part of a stack: click it again, or use keys 1 to 3. Clicking again to the end, clicking elsewhere or Esc deselects. A green dot counts the units that can still move, those that are done are darkened; Tab goes to the next one. Enter ends the phase.

In the fire phases, selecting a unit or a stack outlines the enemies within range and in sight. Under the mouse, each chance to hit is shown; a click fires. Fire weakens with distance, cover protects, and a stack shares what it takes according to the weapon (`data/fire.toml`). A counter is a team: assault, rifle or support, and three stacked teams make a squad. A hit costs men, at random; fire goes down with the men lost, and the team disappears when none is left. A team that is hit may also be broken: it can only retreat to cover, before it rallies at the start of its turn: a click tries it, and the chance is shown. That chance is halved in the open in front of the enemy, and a steady comrade in the same hex raises it. Snipers hide in cover, commandos and raiders on every terrain, less well in the open (the word “hidden” under the counter): the enemy only sees them by spotting them, more easily when they fire. Other teams are protected there, but visible. Advancing onto a hidden enemy stops the team. Mortars fire over obstacles at what one of your units sees, no closer than 3 hexes; mortars and guns do not fire in a turn when they have moved, but if they stay in place they range in: 25% more power with each shot at the same hex or the next one, up to 75%. A platoon leader helps to rally in his hex and the next ones; in his hex, foot units and guns also fire, march and hold a little better. Vehicles have armour, thicker at the front than on the side: a yellow arrow shows their front, and the R key turns them during movement, for one point per sixth of a turn. It takes a weapon that pierces that armour, or close combat, to destroy them; they go neither into woods nor into houses, and are twice as fast on a road. During movement, the E key or a button makes the chosen units board a truck or a half-track in their hex, then unloads them further on: one trip per turn, two passengers at most, and they suffer if the vehicle is destroyed. Wire slows movement and stops the advance on foot; enemy mines stay hidden until someone walks on them or engineers spot them, from the next hex. Engineers that have not moved can clear them: a button gives their chance. Other buttons make them lay wire and mines, dig an entrenchment, build, repair or blow up a bridge, in their hex or the next one: choose the work, then click an outlined hex. Each one takes a charge. Commandos use charges to destroy bridges, obstacles, vehicles and guns; the blast gives them away. During movement, a button joins 2 or 3 infantry teams of a hex into a single counter: the group moves at the pace of the slowest, has one more point of morale, 10% more fire per team added, and still counts as its teams in the stack, but it takes all the fire of a shot and breaks as a whole. The same button splits it. The computer does not form groups yet. At the end of the turn, each unit may advance one hex, even into the enemy: that is the assault, followed by close combat until only one side is left. The one that loses men may give way and flee to a next hex, above all when outnumbered; with no way out, it is captured. The attacker wins if it holds every objective at the end of the last turn. The level of the computer (easy, normal, hard) is set in the settings (F2), with the volume of the sound (M: mute), even during a game, or at launch: `cargo run -- --niveau difficile` (`facile`, `normal` or `difficile`). At no level does it know the hidden units or the dice to come. `cargo run -p lisiere-tool -- simuler` makes the computer play against itself, to tune the balance of a scenario. Firing before movement prevents moving, moving halves the fire.

| To | Trackpad | Mouse | Keyboard |
|---|---|---|---|
| Move the map | two fingers | right button held | arrow keys |
| Zoom | pinch (Mac), Ctrl + two fingers (Linux) | wheel | |
| See the whole map again | | | Space |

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

## How the code is organised

- `crates/rules`: the rules, without any display.
- `crates/game`: the window, with [Bevy](https://bevy.org).
- `crates/tool`: the command-line tool.
- `data`: the content of the game.

## Taking part

Ideas, mistakes, maps, scenarios or code: see [CONTRIBUTING.md](CONTRIBUTING.md) (in French). What has changed: [CHANGELOG.md](CHANGELOG.md) (in French).

## Licence

[GPL-3.0-or-later](LICENSE). The fonts keep their own licences, shipped in `crates/game/assets/fonts`: Fira Sans (OFL) and Special Elite (Apache 2.0).
