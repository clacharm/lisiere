# Lisière

Jeu de plateau tactique au tour par tour, à l'échelle du groupe de combat, pendant la Seconde Guerre mondiale, avec une extension sur le Vietnam. Pour Mac et Linux, libre et gratuit.

![La page d'accueil : à l'aube, une colonne de soldats suit un char au bord d'un bois](docs/images/accueil.jpg)

![La carte du premier scénario : une ferme au carrefour, des bois, du blé, et les pions des deux camps](docs/images/ferme.jpg)

> **Début du projet.** On peut déplacer ses unités, les empiler et tirer, tour après tour. L'ordinateur tient le camp adverse, à trois niveaux.

## L'idée

Retrouver sur ordinateur le plaisir des jeux de guerre sur carte à hexagones : des pions en carton, des piles d'unités, une ligne de vue à surveiller, un moral qui craque.

- **Seul contre l'ordinateur** pour commencer, puis jusqu'à 4 camps répartis en équipes.
- **Tout est modifiable** : nations, terrains, unités, cartes et scénarios sont des fichiers texte, sans toucher au programme.
- **Tout est original** : règles, valeurs, cartes et dessins sont faits pour Lisière. Le projet n'est lié à aucun éditeur de jeux.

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
cargo run -j 4 -- village      # directement un scénario : farm, village, plateau, bridge, steppe, ruins, desert, line, crossing, beach, ridge, valley, firebase (Vietnam), pass (Afghanistan 1979-1989), compound (années 2000), sands (Koweït 1991), pass_hold, compound_hold, pursuit (leurs suites), route, post, basin (Indochine), citadel, delta, town72, road75 (Vietnam), gate ou gate_night (entre les époques)
cargo run -j 4 -- --reprendre  # directement la partie en cours
```

Pour l'installer et le lancer ensuite comme n'importe quelle application :

```bash
scripts/installer.sh
```

Sur Mac, il crée `/Applications/Lisière.app` ; sous Linux, `~/.local/bin/lisiere` et une entrée dans le menu (pas encore essayé). Le relancer met le jeu à jour, sans toucher aux parties sauvegardées. La première compilation prend plusieurs minutes.

Le menu propose des batailles seules (dans l'ordre et dans le camp de son choix), des campagnes, les parties sauvegardées et les réglages. Pendant une bataille, F10 ou le bouton « Menu » y revient, et F5 sauvegarde. La partie en cours est aussi gardée toute seule après chaque ordre : fermer la fenêtre ne perd rien. Pour une campagne, on choisit d'abord le conflit, puis on joue ses batailles dans l'ordre. Une victoire ouvre la suivante, où reviennent les équipes devenues vétéranes.

Les parties sont dans `~/Library/Application Support/lisiere` sur Mac et `~/.local/share/lisiere` sous Linux ; `--parties` choisit un autre dossier. Une partie sauvegardée avec d'autres règles ou un scénario modifié depuis est refusée avec un message, et son fichier reste en place.

## Les règles

Elles sont dans [docs/REGLES.md](docs/REGLES.md), avec la liste des valeurs à régler. Le jeu affiche ce même fichier : bouton « Règles » du menu, de l'aide, ou d'une unité choisie, qui ne montre alors que ce qui la concerne.

## Fabriquer des cartes

Dans le jeu : menu, « Éditeur de cartes ». On y dessine à la souris, on génère une carte, ou on en refait une partie. Les cartes sont enregistrées dans le dossier du joueur, et servent à faire des scénarios.

En ligne de commande :

```bash
cargo run -p lisiere-tool -- generer ma-carte --type riviere --largeur 40 --hauteur 26 --bois 30 --graine 7
cargo run -p lisiere-tool -- generer ma-carte --type ville --refaire D3:K12 --graine 8  # une partie seulement
cargo run -- --carte ma-carte  # la regarder
```

Types : `plaine`, `foret`, `riviere`, `cote`, `montagne`, `desert`, `ville`. Une autre graine donne une autre carte. `generer --help` donne toutes les options. La carte est écrite dans `data/maps/` : elle peut servir à un scénario ou se retoucher à la main.

La première compilation prend plusieurs minutes. Le jeu est essayé sur Mac ; sous Linux, seule la compilation est vérifiée pour l'instant, sur Ubuntu.

Un clic choisit une unité ou une pile et montre où elle peut aller, un second clic la déplace. Pour n'emmener qu'une partie d'une pile : recliquer dessus, ou les touches 1 à 3. Recliquer jusqu'au bout, cliquer ailleurs ou Échap désélectionne. Une pastille verte compte les unités qui peuvent encore bouger, celles qui ont fini sont assombries ; Tab passe à la suivante. Entrée finit la phase.

Dans les phases de tir, choisir une unité ou une pile entoure les ennemis à portée et en vue. Sous la souris, chaque chance de toucher s'affiche ; un clic tire. Le feu faiblit avec la distance, l'abri protège, et une pile partage ce qu'elle reçoit selon l'arme (`data/fire.toml`). Un pion est une équipe : assaut, voltige ou appui, et trois équipes empilées font une escouade. Un coup au but coûte des hommes, au hasard ; le feu baisse avec les hommes perdus, et l'équipe disparaît quand il n'en reste plus. Une équipe touchée peut aussi être démoralisée : elle ne fait plus que se replier à l'abri, avant de se rallier au début de son tour : un clic le tente, la chance est affichée. Elle est divisée par deux à découvert devant l'ennemi, et un camarade valide sur la même case l'augmente. Les tireurs d'élite se cachent à l'abri, les commandos et le corps franc sur tous les terrains, moins bien à découvert (mention « caché » sous le pion) : l'ennemi ne les voit qu'en les repérant, plus facilement quand ils tirent. Les autres équipes y sont protégées, mais visibles. Avancer sur un ennemi caché arrête l'équipe. Les mortiers tirent par-dessus les obstacles sur ce qu'une de vos unités voit, pas à moins de 3 hexagones ; mortiers et canons ne tirent pas dans un tour où ils ont bougé, mais s'ils restent en place ils règlent leur tir : 25 % de puissance en plus à chaque tir sur la même case ou une case voisine, jusqu'à 75 %. Un chef de section aide à se rallier sur sa case et les cases voisines ; sur sa case, les unités à pied et les canons tirent, marchent et tiennent aussi un peu mieux. Les véhicules ont un blindage, plus épais de face que de flanc : une flèche jaune montre leur avant, et la touche R les fait pivoter pendant le mouvement, pour un point par sixième de tour. Il faut une arme qui perce ce blindage, ou le corps à corps, pour les détruire ; ils ne passent ni dans les bois ni dans les maisons, et vont deux fois plus vite sur route. Pendant le mouvement, la touche E ou un bouton fait embarquer les unités choisies dans un camion ou un semi-chenillé de leur case, puis les débarque plus loin : un trajet par tour, deux passagers au plus, et ils souffrent si le véhicule est détruit. Les barbelés ralentissent et arrêtent l'avance à pied ; les mines ennemies restent cachées jusqu'à ce qu'on marche dessus ou que des sapeurs les repèrent, sur une case voisine. Des sapeurs qui n'ont pas bougé peuvent les dégager : un bouton donne leur chance. D'autres boutons leur font poser barbelés et mines, creuser un retranchement, construire, réparer ou faire sauter un pont, sur leur case ou une case voisine : choisir l'ouvrage, puis cliquer sur une case entourée. Chacun prend une charge. Les commandos s'en servent pour détruire ponts, obstacles, véhicules et canons ; l'explosion les trahit. Pendant le mouvement, un bouton joint 2 ou 3 équipes d'infanterie d'une case en un seul pion : le groupe avance au pas du plus lent, a un point de moral de plus, 10 % de feu en plus par équipe ajoutée, et compte toujours pour ses équipes dans la pile, mais il reçoit tout le feu d'un tir et craque en entier. Le même bouton le sépare. L'ordinateur ne forme pas encore de groupes. En fin de tour, chaque unité peut avancer d'un hexagone, même chez l'ennemi : c'est l'assaut, suivi d'un corps à corps jusqu'à ce qu'il ne reste qu'un camp. Celui qui perd des hommes peut lâcher et fuir sur une case voisine, surtout en infériorité ; sans issue, il est capturé. L'attaque gagne si elle tient tous les objectifs à la fin du dernier tour. Le niveau de l'ordinateur (facile, normal, difficile) se règle dans les réglages (F2), avec le volume du son (M : muet), même en cours de partie, ou au lancement : `cargo run -- --niveau difficile`. À aucun niveau il ne connaît les unités cachées ni les dés à venir. `cargo run -p lisiere-tool -- simuler` fait jouer l'ordinateur contre lui-même, pour régler l'équilibre d'un scénario. Tirer avant le mouvement empêche de bouger, bouger divise le tir par deux.

| Pour | Trackpad | Souris | Clavier |
|---|---|---|---|
| Déplacer la carte | deux doigts | clic droit maintenu | flèches |
| Zoomer | pincer (Mac), Ctrl + deux doigts (Linux) | molette | |
| Revoir toute la carte | | | Espace |

## Créer un scénario dans le jeu

Menu, « Éditeur de scénarios » : on part d'une carte, la sienne ou celle du jeu, ou d'une copie d'un scénario du jeu (`cargo run -- --composer village`). Des onglets règlent la bataille (nom, présentation, nombre de tours), les camps (2 à 4, nation, équipe, qui attaque), les unités et leur tour d'arrivée, les obstacles, les avions et les objectifs. Unités, obstacles et objectifs se posent d'un clic sur la carte ; ce qui est impossible est refusé avec la raison. Cmd + Z (Ctrl + Z sous Linux) annule. L'onglet « Bataille » dit ce qui manque encore, puis propose d'essayer.

Les scénarios sont dans le dossier `scenarios` à côté des parties, enregistrés à chaque changement. Ils apparaissent en tête de « Batailles ». Une partie commencée avant une modification de son scénario peut être refusée.

## Créer une carte ou un scénario à la main

Tout est dans `data/`, et chaque fichier commence par son mode d'emploi. Une carte est une simple grille de lettres : `b` pour un bois, `=` pour une route, `M` pour une maison. Une seconde grille, `heights`, donne si on veut la hauteur de chaque case, de 0 à 3. Dans un scénario, `turn = 3` fait arriver des unités en renfort au troisième tour. `night = 7` met les sept premiers tours de nuit, et `flares` donne des fusées éclairantes à un camp. `air` lui donne des avions à appeler, `works` des barbelés (`wire`) et des mines (`mines`) : voir `data/scenarios/line.toml`. Une campagne, dans `data/campaigns/`, est une liste de scénarios.

Une autre guerre se met dans `data/extensions/<nom>/`, avec les mêmes fichiers et un `extension.toml` qui donne son nom : le menu lui fait un bouton. Voir `data/extensions/vietnam/`.

Après une modification, cette commande explique chaque erreur en français :

```bash
cargo run -p lisiere-tool -- verifier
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
