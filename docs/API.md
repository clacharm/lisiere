# Plugging in an outside AI

*[Version française](API_fr.md)*

An outside AI plays the opponent instead of the computer of the game. At each decision, the game sends it the situation and a list of numbered orders; it answers with one or several numbers.

- It receives only **what its side sees**: neither the hidden units nor the dice to come.
- It can choose only **orders that the rules allow**.
- If it stops answering, the computer of the game takes over and says so. If an answer is not understood, the computer plays only that order in its place.

## With Ollama

Start Ollama, then, in the settings of the game (F2), “Look for an AI on this computer” and choose a model. Or when starting the game:

```bash
cargo run -j 4 -- farm --modele qwen3:4b
cargo run -j 4 -- farm --modele qwen3:4b --ia http://192.168.1.20:11434  # Ollama on another machine
```

## With your own program

The program waits for `POST` requests at an address, and the game is started with it:

```bash
python3 docs/exemples/ia_simple.py
cargo run -j 4 -- farm --ia http://localhost:8099
```

The game speaks plain HTTP, without encryption: keep the AI on the same computer or on the local network. It waits two minutes at most for an answer.

### What the program receives

| Field | Content |
|---|---|
| `version` | 1. Changes if an old program can no longer understand |
| `battle`, `briefing` | name and presentation of the battle |
| `turn`, `turns` | current turn, last turn |
| `phase` | `fire`, `movement`, `defensive fire`, `advancing fire`, `retreat` or `advance` |
| `side`, `attacks` | side to play; `true` if it must hold every objective at the end |
| `night` | `true` at night |
| `objectives` | `name`, `at` (hex, such as `C4`), `ours` |
| `friends`, `enemies` | `id`, `name`, `at`, `left` (men left), `fire`, `range`, `state` (`good` or `broken`), `vehicle`, `aboard` (vehicle that carries it, for its own team) |
| `obstacles` | `kind` (`wire`, `mines`, `shelter`, `tunnel`, `trap`), `at` |
| `options` | `number` and `text`: the possible orders, 40 at most, the most promising first; the last one always ends the phase |
| `map` | `width`, `height`, `rows` (one letter per hex), `levels` (heights, empty if all is flat), `legend` |

Every other column (B, D, F…) is shifted down by half a hex.

### What it answers

```json
{"choices": [3, 0]}
```

The orders are played one after the other, ten at most. Those that the first ones have made impossible are skipped, then the game asks again. `{"choice": 3}` works too.

## Trying without a window

```bash
cargo run -p lisiere-tool -- situation farm                             # what the AI receives at its first choice
cargo run -p lisiere-tool -- affronter farm --ia http://localhost:8099  # a whole battle against the computer
cargo run -p lisiere-tool -- affronter farm --modele qwen3:4b --defend
```
