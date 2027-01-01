# Fabriquer des cartes et des batailles

*[English version](CREATING.md)*

Pour jouer, voir le [README](../README_fr.md). Les commandes se lancent depuis le dossier du projet.

## Fabriquer des cartes

Dans le jeu : menu, « Éditeur de cartes ». On y dessine à la souris, on génère une carte, ou on en refait une partie. Une carte va de 10 à 200 cases de côté ; une case fait 50 m. Les cartes sont enregistrées dans le dossier du joueur, et servent à faire des scénarios.

![L'éditeur de cartes](images/editeur_fr.jpg)

En ligne de commande :

```bash
cargo run -p lisiere-tool -- generer ma-carte --type riviere --largeur 40 --hauteur 26 --bois 30 --graine 7
cargo run -p lisiere-tool -- generer ma-carte --type ville --refaire D3:K12 --graine 8  # une partie seulement
cargo run -- --carte ma-carte  # la regarder
```

Types : `plaine`, `foret`, `riviere`, `cote`, `montagne`, `desert`, `ville`. Une autre graine donne une autre carte. `generer --help` donne toutes les options. La carte est écrite dans `data/maps/` : elle peut servir à un scénario ou se retoucher à la main.

## Créer un scénario dans le jeu

Menu, « Éditeur de scénarios » : on part d'une carte, la sienne ou celle du jeu, ou d'une copie d'un scénario du jeu (`cargo run -- --composer village`). Des onglets règlent la bataille (nom, présentation, nombre de tours), les camps (2 à 4, nation, équipe, qui attaque), les unités et leur tour d'arrivée, les obstacles, les avions et les objectifs. Unités, obstacles et objectifs se posent d'un clic sur la carte ; ce qui est impossible est refusé avec la raison. Cmd + Z (Ctrl + Z sous Linux) annule. L'onglet « Bataille » dit ce qui manque encore, puis propose d'essayer.

Les scénarios sont dans le dossier `scenarios` à côté des parties, enregistrés à chaque changement. Ils apparaissent en tête de « Batailles ». Une partie commencée avant une modification de son scénario peut être refusée.

## Créer une carte ou un scénario à la main

Tout est dans `data/`, et chaque fichier commence par son mode d'emploi. Une carte est une simple grille de lettres : `b` pour un bois, `=` pour une route, `M` pour une maison. Une seconde grille, `heights`, donne si on veut la hauteur de chaque case, de 0 à 3. `world = "moon"` place la carte ailleurs que sur la Terre : `moon`, `mars`, `asteroid`, `ice`, `fire`, `mauve`, `hive`, `ship` ou `nest` (l'intérieur d'un vaisseau de l'Essaim). Le bouton « Lieu » de l'éditeur fait la même chose. Dans un scénario, `turn = 3` fait arriver des unités en renfort au troisième tour. `night = 7` met les sept premiers tours de nuit, et `flares` donne des fusées éclairantes à un camp. `air` lui donne des avions à appeler, `works` des barbelés (`wire`) et des mines (`mines`) : voir `data/scenarios/line.toml`. Une campagne, dans `data/campaigns/`, est une liste de scénarios.

Chaque texte montré au joueur a deux lignes : `name.fr`, obligatoire, et `name.en`. Sans la ligne anglaise, le jeu montre le français.

Une autre guerre se met dans `data/extensions/<nom>/`, avec les mêmes fichiers et un `extension.toml` qui donne son nom : le menu lui fait un bouton. Voir `data/extensions/vietnam/`. Avec `against`, elle combat une armée d'une autre guerre : voir `data/extensions/invasion/`.

Après une modification, cette commande explique chaque erreur en français :

```bash
cargo run -p lisiere-tool -- verifier
```

## Refaire les documents

```bash
uv run --no-project --with pillow --with fonttools scripts/pions.py  # docs/COUNTERS.html et COUNTERS_fr.html, avec les pions peints par le jeu
uv run --no-project scripts/livret.py                                # les chapitres du livret tirés du jeu
(cd docs/livret && bookai compile)                                   # le PDF (ou : latexmk -lualatex livret.tex)
(cd docs/booklet && bookai compile)                                  # le livret anglais
```
