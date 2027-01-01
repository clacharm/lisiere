# Lisière

*[Version française](README_fr.md)*

**A turn-based tactical wargame, from May 1940 to an invasion from elsewhere in 2031.** You command teams of a few men, tanks and aircraft on hex maps, against a computer that does not cheat. For Mac, Linux and Windows, free software, free of charge. *Lisière* is the French word for the edge of a wood.

![A battle played by the computer: shots on the flat map, then the same battle in relief](docs/images/animation.webp)

## The game

- **Seventy-nine battles**, one by one or in **fifteen campaigns**: your surviving teams become veterans and go on to the next battle.
- **Six historical eras**: Second World War, Indochina, Vietnam, Afghanistan, Kuwait 1991 and the 2000s.
- **Two imaginary series**: battles between two eras, and the invasion, where the armies of the Earth fight the Swarm as far as the Moon, Mars and other worlds.
- **Flat or in relief**: counters on a map, or figures among houses and trees. The B key goes from one to the other.
- **See without being seen**: hills stop direct fire, snipers and commandos hide, a spy observes for your mortars. The computer hides its units too.
- **Three levels of computer**. It knows neither your hidden units nor the dice to come. Another AI can also take its place.
- **Help when you want it**: advice worked out by the computer, tips on every troop, the mission to read again.
- **Your own battles**: a map editor, a generator and a scenario editor, all inside the game.

| The flat map: who fires, and at whom | Between two battles of a campaign |
|---|---|
| ![A shot: the shooter is outlined in yellow, its target in red](docs/images/tir.jpg) | ![The summary: losses, veterans and the next battle](docs/images/campagne.jpg) |
| **The invasion: a base on the Moon** | **The scenario editor** |
| ![Domes, teams of the Earth coalition and craters, in relief](docs/images/lune.jpg) | ![A map with its units, and the tools on the right](docs/images/scenario.jpg) |

The game speaks English and French. Rules, values, maps and drawings are made for Lisière. The project is not tied to any game publisher.

## Installing

| Your computer | Download | The first time |
|---|---|---|
| **Mac** (macOS 11 or later, Apple or Intel) | [Lisiere-mac.zip](https://github.com/clacharm/lisiere/releases/latest/download/Lisiere-mac.zip) | move Lisière to your Applications and open it; then System Settings, Privacy & Security, **Open Anyway** |
| **Windows** (64 bits) | [Lisiere-windows.zip](https://github.com/clacharm/lisiere/releases/latest/download/Lisiere-windows.zip) | extract the folder, open `lisiere.exe`; if a blue warning appears, **More info**, then **Run anyway** |
| **Linux** (64 bits, x86) | [Lisiere-linux.tar.gz](https://github.com/clacharm/lisiere/releases/latest/download/Lisiere-linux.tar.gz) | extract the folder, open `lisiere` |

The warnings appear because the game is not signed with a paid certificate. Every file is [built by GitHub](.github/workflows/release.yml) from the code you see here, and its checksum is on the [download page](https://github.com/clacharm/lisiere/releases/latest). The game opens in English if that is the language of your system; the settings (F2) change it.

**Updating**: download the new version in place of the old one. Your games stay in place, but a game under way is refused, with a message, if the rules or its battle have changed.

The game is mostly tried on Mac. It also starts on Fedora 45 (GNOME, Wayland); other Linux systems have not been tried. **On Windows, nobody has played yet**: the game is built and tested there automatically at each change, but nobody has looked at its window. [Tell us](https://github.com/clacharm/lisiere/issues) how it goes.

<details>
<summary><b>Building it yourself</b></summary>

It takes several minutes the first time.

1. Install [Rust](https://rustup.rs) and Git.
2. On Fedora, add:

   ```bash
   sudo dnf install gcc-c++ pkgconf-pkg-config libX11-devel alsa-lib-devel systemd-devel wayland-devel libxkbcommon-devel
   ```

3. Then, on Mac and on Linux alike:

   ```bash
   git clone https://github.com/clacharm/lisiere.git
   cd lisiere
   scripts/installer.sh
   ```

   On Windows, the last line is `powershell -ExecutionPolicy Bypass -File scripts\installer.ps1`. Rust asks for the C++ tools of Visual Studio when it is installed.

The game is then in the Applications of the Mac, in the menu of Linux or in the Start menu of Windows. To update it: `git pull`, then the same script again.

</details>

## First game

1. Menu, **Battles**, “The farm at the edge of the wood”.
2. A click chooses a unit or a stack and shows where it can go; a second click sends it there. Clicking the stack again takes only a part of it.
3. In the fire phases, choosing a unit outlines its targets. Under the mouse, the chance to hit is shown; a click fires.
4. **Enter** ends the phase. A green dot counts the units that can still act.
5. The attacker wins if it holds every objective at the end of the last turn. Once the enemy is eliminated, you can go on and take the last flags.

Lost? **C** asks the computer for advice: it shows the order on the map and says why.

![The advice of the computer: the order it suggests, its arrow on the map and the reason](docs/images/conseil.jpg)

### Controls

| To | Do |
|---|---|
| Move the map | two fingers, right button held or arrow keys |
| Zoom | pinch (Mac), Ctrl + two fingers (Linux) or wheel |
| See the whole map | Space |
| Go from flat to relief | B |
| Turn around it, in relief | Z and X, the buttons at the bottom of the map, Alt + two fingers or middle button |
| Next unit, deselect | Tab, Esc |
| Advice, mission, tips, troops | C, O, I, T |
| Board or unload, turn | E, R |
| Hide | H |
| Hide a Zodiac under the water, inflate it again | G |
| Call an aircraft, fire a flare | V, F |
| Help, settings (language included), save, menu | F1, F2, F5, F10 |

## Going further

| Document | Content |
|---|---|
| [Rules](docs/RULES.md) | the full rules, also in the game with the “Rules” button |
| [Booklet (PDF)](https://github.com/clacharm/lisiere/releases/download/livret/Lisiere-booklet.pdf) | the screen explained, a first battle step by step, the rules, the terrains, the battles and every unit ([in French](https://github.com/clacharm/lisiere/releases/download/livret/Lisiere-livret.pdf)) |
| [Counters](docs/COUNTERS.html) | every unit, its strong points and its weak points (a page to download, then open) |
| [Making maps and battles](docs/CREATING.md) | the editors, the generator and the files of `data/` |
| [Playing against another AI](docs/API.md) | plug in a model of [Ollama](https://ollama.com) (settings, “Look for an AI on this computer”) or your own program |
| [What is new](CHANGELOG.md) | what has changed |

## Taking part

A question, a story of a battle, a scenario to share: the [discussions](https://github.com/clacharm/lisiere/discussions) are open. A mistake: the [issues](https://github.com/clacharm/lisiere/issues/new/choose). Where to start: the [good first issues](https://github.com/clacharm/lisiere/labels/good%20first%20issue), some of them without any code. The rest is in [CONTRIBUTING.md](CONTRIBUTING.md). To try the game without installing it: `cargo run -j 4`, or `cargo run -j 4 -- village` to open a battle straight away. The names of its options are in French; `--help` explains them in English.

The code is in Rust, with [Bevy](https://bevy.org): the rules in `crates/rules`, the window in `crates/game`, the link with another AI in `crates/outside`, the command-line tool in `crates/tool`, and all the content of the game in `data`.

## Licence

[GPL-3.0-or-later](LICENSE). The fonts keep their own licences, shipped in `crates/game/assets/fonts`: Fira Sans (OFL) and Special Elite (Apache 2.0).
