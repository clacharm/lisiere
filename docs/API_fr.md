# Brancher une IA extérieure

*[English version](API.md)*

Une IA extérieure joue l'adversaire à la place de l'ordinateur du jeu. À chaque décision, le jeu lui envoie la situation et une liste d'ordres numérotés ; elle répond par un ou plusieurs numéros.

- Elle ne reçoit que **ce que voit son camp** : ni les unités cachées, ni les dés à venir.
- Elle ne peut choisir que des **ordres permis** par les règles.
- Si elle ne répond plus, l'ordinateur du jeu reprend et le dit. Si une réponse est incomprise, il joue seulement cet ordre à sa place.

## Avec Ollama

Lancer Ollama, puis, dans les réglages du jeu (F2), « Chercher une IA sur ce poste » et choisir un modèle. Ou au lancement :

```bash
cargo run -j 4 -- farm --modele qwen3:4b
cargo run -j 4 -- farm --modele qwen3:4b --ia http://192.168.1.20:11434  # Ollama sur une autre machine
```

## Avec son propre programme

Le programme attend des requêtes `POST` à une adresse, et le jeu est lancé avec elle :

```bash
python3 docs/exemples/ia_simple.py
cargo run -j 4 -- farm --ia http://localhost:8099
```

Le jeu parle en HTTP simple, sans chiffrement : garder l'IA sur le même poste ou sur le réseau local. Il attend une réponse deux minutes au plus.

### Ce que le programme reçoit

| Champ | Contenu |
|---|---|
| `version` | 1. Change si un ancien programme ne peut plus comprendre |
| `battle`, `briefing` | nom et présentation de la bataille |
| `turn`, `turns` | tour en cours, dernier tour |
| `phase` | `fire`, `movement`, `defensive fire`, `advancing fire`, `retreat` ou `advance` |
| `side`, `attacks` | camp à jouer ; `true` s'il doit tenir tous les objectifs à la fin |
| `night` | `true` la nuit |
| `objectives` | `name`, `at` (case, comme `C4`), `ours` |
| `friends`, `enemies` | `id`, `name`, `at`, `left` (hommes restants), `fire`, `range`, `state` (`good` ou `broken`), `vehicle`, `aboard` (véhicule qui la porte, pour son équipe) |
| `obstacles` | `kind` (`wire`, `mines`, `shelter`, `tunnel`, `trap`), `at` |
| `options` | `number` et `text` : les ordres possibles, 40 au plus, les plus prometteurs d'abord ; le dernier finit toujours la phase |
| `map` | `width`, `height`, `rows` (une lettre par case), `levels` (hauteurs, vide si tout est plat), `legend` |

Une colonne sur deux (B, D, F…) est décalée d'une demi-case vers le bas.

### Ce qu'il répond

```json
{"choices": [3, 0]}
```

Les ordres sont joués à la suite, dix au plus. Ceux que les premiers ont rendus impossibles sont sautés, puis le jeu redemande. `{"choice": 3}` convient aussi.

## Essayer sans fenêtre

```bash
cargo run -p lisiere-tool -- situation farm                             # ce que reçoit l'IA à son premier choix
cargo run -p lisiere-tool -- affronter farm --ia http://localhost:8099  # une bataille entière contre l'ordinateur
cargo run -p lisiere-tool -- affronter farm --modele qwen3:4b --defend
```
