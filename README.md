# Lisière

*[English version](README.en.md)*

Jeu de plateau tactique au tour par tour, à l'échelle du groupe de combat : de mai 1940 aux années 2000. Pour Mac et Linux, libre et gratuit.

![La page d'accueil : à l'aube, une colonne de soldats suit un char au bord d'un bois](docs/images/accueil.jpg)

![Une bataille : la carte à hexagones, les pions des deux camps, les troupes à gauche et le panneau à droite](docs/images/bataille.jpg)

**[Télécharger le livret du jeu (PDF)](https://github.com/clacharm/lisiere/releases/download/livret/Lisiere-livret.pdf)** : les règles, l'écran expliqué, une première bataille pas à pas et la présentation des 270 unités.

## Le jeu

Des pions, des piles d'unités, une ligne de vue à surveiller, un moral qui craque : le plaisir des jeux de guerre sur carte à hexagones, avec un ordinateur pour adversaire.

- **Six époques** : Seconde Guerre mondiale, Indochine, Vietnam, Afghanistan, Koweït 1991 et années 2000, plus des batailles imaginaires entre deux époques.
- **Cinquante-trois batailles**, à jouer seules dans l'ordre de son choix, ou en dix campagnes où les équipes survivantes deviennent vétéranes.
- **Un ordinateur à trois niveaux**, qui ne triche pas : il ne connaît ni les unités cachées, ni les dés à venir.
- **De l'aide pendant la partie** : un conseil calculé par l'ordinateur, des astuces sur chaque troupe, la mission à relire.
- **De la ferme au front** : des cartes de 14 × 10 cases à 200 × 200, soit 10 km de côté.
- **Tout est modifiable** : un éditeur de cartes, un éditeur de batailles, et des fichiers texte pour le reste.
- **Tout est original** : règles, valeurs, cartes et dessins sont faits pour Lisière. Le projet n'est lié à aucun éditeur de jeux.

![Des pions de plusieurs armées, avant et après leur nouveau dessin](docs/pions/planche.png)

## Lancer le jeu

Il faut [Rust](https://rustup.rs). Sur Fedora, installer aussi :

```bash
sudo dnf install gcc-c++ pkgconf-pkg-config libX11-devel alsa-lib-devel systemd-devel wayland-devel libxkbcommon-devel
```

Puis, sur Mac comme sur Linux :

```bash
git clone https://github.com/clacharm/lisiere.git
cd lisiere
cargo run -j 4                 # le menu
cargo run -j 4 -- village      # directement une bataille : le nom d'un fichier de data/scenarios ou data/extensions/*/scenarios
cargo run -j 4 -- --reprendre  # directement la partie en cours
```

Pour l'installer et le lancer ensuite comme n'importe quelle application :

```bash
scripts/installer.sh
```

Sur Mac, il crée `/Applications/Lisière.app` ; sous Linux, `~/.local/bin/lisiere` et une entrée dans le menu (pas encore essayé). Le relancer met le jeu à jour, sans toucher aux parties sauvegardées. La première compilation prend plusieurs minutes.

Le jeu parle français et anglais. La première fois, il prend la langue du système si c'est l'anglais, sinon le français. Les réglages (F2) ou `--langue en` en changent.

Les parties sont dans `~/Library/Application Support/lisiere` sur Mac et `~/.local/share/lisiere` sous Linux ; `--parties` choisit un autre dossier. Une partie sauvegardée avec d'autres règles ou un scénario modifié depuis est refusée avec un message, et son fichier reste en place.

Le jeu est essayé sur Mac ; sous Linux, seule la compilation est vérifiée pour l'instant, sur Ubuntu.

## Jouer

1. Dans le menu, **Batailles** : choisir « La ferme à la lisière » pour commencer.
2. Un clic choisit une unité ou une pile et montre où elle peut aller ; un second clic l'y envoie. Recliquer sur la pile n'en emmène qu'une partie.
3. Pendant le tir, choisir un tireur entoure ses cibles. Sous la souris, chaque chance de toucher s'affiche ; un clic tire.
4. **Entrée** finit la phase. Une pastille verte compte les unités qui peuvent encore agir.
5. L'attaque gagne si elle tient tous les objectifs à la fin du dernier tour.

Quand l'ennemi attaque vos troupes, la vue va d'elle-même cadrer l'attaque, puis revient où vous étiez.

| Pour | Faire |
|---|---|
| Déplacer la carte | deux doigts, clic droit maintenu ou flèches |
| Zoomer | pincer (Mac), Ctrl + deux doigts (Linux) ou molette |
| Voir toute la carte | Espace |
| Voir la bataille en relief, ou à plat | B |
| Tourner autour, en relief | W et X, les boutons en bas de la carte, Alt + deux doigts ou bouton du milieu |
| Unité suivante, désélectionner | Tab, Échap |
| Demander conseil | C |
| Relire la mission | O |
| Lire les astuces | I |
| Voir ses troupes | T |
| Embarquer ou débarquer, pivoter | E, R |
| Appeler un avion, tirer une fusée éclairante | V, F |
| Réglages, sauvegarder, menu | F2, F5, F10 |

![Le conseil de l'ordinateur : l'ordre proposé, sa flèche sur la carte et la raison](docs/images/conseil.jpg)

Les règles complètes sont dans [docs/REGLES.md](docs/REGLES.md). Le jeu affiche ce même fichier : bouton « Règles » du menu, de l'aide, ou d'une unité choisie, qui ne montre alors que ce qui la concerne. Le [document des pions](docs/PIONS.html) montre chaque unité, avant et après son nouveau dessin, avec ses points forts, ses points faibles et la façon de s'en servir.

## Jouer contre une autre IA

Avec [Ollama](https://ollama.com) lancé sur le même poste : réglages (F2), « Chercher une IA sur ce poste », puis choisir un modèle. Un autre programme peut aussi jouer, à l'adresse donnée par `--ia` : [docs/API.md](docs/API.md) explique ce qu'il reçoit et ce qu'il répond.

## Fabriquer des cartes

Dans le jeu : menu, « Éditeur de cartes ». On y dessine à la souris, on génère une carte, ou on en refait une partie. Une carte va de 10 à 200 cases de côté ; une case fait 50 m. Les cartes sont enregistrées dans le dossier du joueur, et servent à faire des scénarios.

![L'éditeur de cartes](docs/images/editeur.jpg)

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

Tout est dans `data/`, et chaque fichier commence par son mode d'emploi. Une carte est une simple grille de lettres : `b` pour un bois, `=` pour une route, `M` pour une maison. Une seconde grille, `heights`, donne si on veut la hauteur de chaque case, de 0 à 3. Dans un scénario, `turn = 3` fait arriver des unités en renfort au troisième tour. `night = 7` met les sept premiers tours de nuit, et `flares` donne des fusées éclairantes à un camp. `air` lui donne des avions à appeler, `works` des barbelés (`wire`) et des mines (`mines`) : voir `data/scenarios/line.toml`. Une campagne, dans `data/campaigns/`, est une liste de scénarios.

Chaque texte montré au joueur a deux lignes : `name.fr`, obligatoire, et `name.en`. Sans la ligne anglaise, le jeu montre le français.

Une autre guerre se met dans `data/extensions/<nom>/`, avec les mêmes fichiers et un `extension.toml` qui donne son nom : le menu lui fait un bouton. Voir `data/extensions/vietnam/`.

Après une modification, cette commande explique chaque erreur en français :

```bash
cargo run -p lisiere-tool -- verifier
```

## Refaire les documents

```bash
uv run --no-project --with pillow --with fonttools scripts/pions.py  # docs/PIONS.html, avec les pions peints par le jeu
uv run --no-project scripts/livret.py                                # les chapitres du livret tirés du jeu
cd docs/livret && bookai compile                                     # le PDF (ou : latexmk -lualatex livret.tex)
```

## Organisation du code

- `crates/rules` : les règles, sans affichage.
- `crates/game` : la fenêtre, avec [Bevy](https://bevy.org).
- `crates/tool` : l'outil en ligne de commande.
- `data` : le contenu du jeu.

## Participer

Idées, erreurs, cartes, scénarios ou code : voir [CONTRIBUTING.md](CONTRIBUTING.md). Ce qui a changé : [CHANGELOG.md](CHANGELOG.md).

## Licence

[GPL-3.0-or-later](LICENSE). Les polices gardent leur propre licence, livrée dans `crates/game/assets/fonts` : Fira Sans (OFL) et Special Elite (Apache 2.0).
