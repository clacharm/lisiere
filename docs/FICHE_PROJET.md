---
nom: Lisière
resume: Jeu de plateau tactique au tour par tour de 1940 à une invasion venue d'ailleurs en 2031, pour Mac, Linux et Windows.
categorie: application de bureau
etat: en développement
niveau: 3
version: 0.2.4
prochaine_etape: voir les batailles de l'invasion à l'écran, puis d'autres batailles entre les époques.
verifie_le: 2027-01-01
---

# Lisière : fiche d'état

## À quoi il sert

Jouer sur ordinateur à un jeu tactique au tour par tour, à l'échelle du groupe de combat, dans l'esprit des jeux de guerre sur carte à hexagones.

## Où il en est

**Fait** : nom, licence GPL ; projet créé avec Copier, découpé en trois paquets ; hexagones (voisins, distances) ; tours en huit phases, 2 à 4 camps en équipes ; Bevy 0.20.1 compilé sur Mac, la fenêtre montre la carte vue d'avion, les pions, les piles (3 unités au plus) et un panneau d'informations ; compilé aussi sous Ubuntu par la CI ; fichiers du jeu dans `data/` (une carte, un scénario) et leur vérification.

**Aussi fait** : mouvement, tir, équipes et pertes en hommes, tireurs d'élite et unités cachées, ordinateur adverse, assaut, corps à corps et victoire (dans `main`). Entre ordinateurs, l'attaque gagne 63 % des parties de « La ferme à la lisière ».

**Aussi fait** : trois niveaux pour l'ordinateur, bandeau des phases, liste des troupes, fenêtre de réglages.

**Aussi fait** : repli, ralliement joué, fuite au corps à corps, jonction d'équipes en un seul pion.

**Aussi fait** : appui lourd (mortier, canons, chef de section, contre-tireur) et second scénario, « Le village du carrefour », sur une carte de 26 × 20 ; sons calculés par le programme, volume dans les réglages. Entre ordinateurs de niveau normal, l'attaque gagne 64 % des parties à la ferme et 61 % au village.

**Aussi fait** : blindés (blindage, orientation, perçage) et troisième scénario, « Les chars sur le plateau », sur une carte de 34 × 22 ; l'attaque y gagne 64 % de 200 parties entre ordinateurs, avec les collines.

**Aussi fait** : générateur de cartes en ligne de commande (sept paysages, parts au choix, partie de carte refaite avec raccords), eau, ponts, gués, rochers et sable.

**Aussi fait** : renforts à un tour prévu par le scénario, utilisés sur le plateau.

**Aussi fait** : armées américaine et allemande de 1942 à 1945, et quatrième scénario, « Le pont intact », sur une carte de 30 × 20.

**Aussi fait** : page d'accueil, choix du scénario et du camp, sauvegardes, reprise, première campagne ; appui aérien ; armées soviétique et italienne ; scénarios de la steppe, du faubourg et du désert (entre ordinateurs, l'attaque y gagne 62, 55 et 61 % de 200 parties).

**Aussi fait** : transport (camions, semi-chenillés) et génie (sapeurs, mines, barbelés), et huitième scénario, « La ligne barbelée », où l'attaque gagne 62 % de 200 parties entre ordinateurs, avec les collines.

**Aussi fait** : ouvrages des sapeurs (barbelés, mines, retranchements, ponts construits, réparés ou détruits), commandos cachés sur tous les terrains, et neuvième scénario, « Le passage de la rivière », où l'attaque gagne 55 % de 400 parties entre ordinateurs.

**Aussi fait** : version 0.0.1 et script d'installation, essayé sur Mac seulement.

**Aussi fait** : réglage du tir des mortiers et des canons ; règles écrites (`docs/RULES_fr.md`) et affichées dans le jeu ; chefs qui améliorent tir, mouvement et moral ; groupes d'équipes qui tirent mieux.

**Aussi fait** : hauteurs (vue, coût de la montée, tir vers le bas), dessinées sur la carte et faites par le générateur ; deux cartes en relief, le plateau et la ligne barbelée.

**Aussi fait** : éditeur de cartes dans la fenêtre (dessiner, générer, refaire une zone), cartes enregistrées dans le dossier du joueur.

**Aussi fait** : éditeur de scénarios dans la fenêtre (camps, unités, renforts, obstacles, avions, objectifs), allers-retours entre une carte et son scénario, panneaux en images, carte affichée en moins d'une seconde ; souris et clavier essayés seulement par les tests.

**Aussi fait** : barges de débarquement, contre-tireur américain et dixième scénario, « La plage aux deux sorties ».

**Aussi fait** : navires de guerre, bombardiers sur 2 ou 3 cases, avions visibles à l'écran, et débarquement rendu plus facile après l'essai de Cédric : l'attaque y gagne 95 % de 100 parties entre ordinateurs.

**Aussi fait** : défense antiaérienne, armée britannique et onzième scénario, « La crête aux canons », où l'attaque gagne 79 % de 100 parties entre ordinateurs.

**Aussi fait** : dossiers d'extension et première extension, le Vietnam (hélicoptères, tunnels, napalm, jungle, 38 unités), avec un douzième scénario, « La vallée aux clairières », où l'attaque gagne 88 % de 100 parties entre ordinateurs. Aussi : batailles entre les époques, avec un treizième scénario, « La porte ». Le nouveau choix de la guerre dans le menu n'a pas encore été vu à l'écran.

**Aussi fait** : combat de nuit, fusées éclairantes et quatorzième scénario, « La base dans la nuit » ; armée américaine des années 2000 et quinzième scénario, « La porte, la nuit ».

**Aussi fait** : Afghanistan 1979-1989 et années 2000, avec les scénarios « Le col de la piste » et « Raid avant l'aube ».

**Aussi fait** : décor des pays arides et Koweït 1991, avec le scénario « Tempête sur le carrefour ».

**Aussi fait** : huit campagnes dans l'ordre des conflits, équipes de vétérans, pièges à pied et trois batailles de plus (21 en tout).

**Aussi fait** : Indochine 1946-1954 (Légion, parachutistes, Viêt-Minh), campagnes dans l'ordre et page « Batailles », conseil de l'ordinateur, astuces, mission à relire, liste des troupes triée.

**Aussi fait** : campagnes de quatre ou cinq batailles : 10 campagnes et 50 batailles en tout. Entre ordinateurs de niveau normal et sans vétérans, le camp du joueur gagne 60 à 90 % de 40 parties dans chacune des 22 nouvelles.

**Aussi fait** : cartes jusqu'à 200 × 200 cases, vue qui cadre les attaques ennemies (pas encore vue en jeu), 270 pions redessinés et leur document (`docs/COUNTERS_fr.html`), livret du jeu en PDF (`docs/livret`, bookai).

**Aussi fait** (dans `main` le 31/12/2026) : trois très grandes batailles (« La percée », « La grande vallée », « La grande charge ») ; jeu et README en anglais au choix ; interface pour une IA extérieure ; vue en relief avec figurines pour toutes les armées, unités tournées vers le combat, tireur et cible encadrés à chaque tir, tirs de mortier en cloche, et hauteurs qui arrêtent les tirs tendus même le long de leur bord.

**Aussi fait** : armée française des années 2000 (22 unités, dont Légion, RIMa, RPIMa, CRAP et commandos marine), commandos à la nage, Zodiac caché sous l'eau puis regonflé, ETRACO, et deux batailles (55 en tout). Entre ordinateurs, l'attaque gagne 69 % de 100 parties dans « Vingt ans après » et 53 % dans « Le port dans la nuit ».

**Aussi fait** (0.1.1) : première créature de l'Essaim, le guerrier, sculptée en volume (le pion et la figurine viennent de la même forme) ; règles des griffes et de la carapace ; 56e bataille, « Premier contact », où l'Essaim gagne 51 % de 60 parties entre ordinateurs.

**Aussi fait** (0.1.2) : les six autres créatures de l'Essaim (coureurs, cracheurs, fouisseurs, volants, colosse, matriarche) ; 57e et 58e batailles, « La deuxième vague » (l'Essaim gagne 53 % de 60 parties entre ordinateurs) et « Le nid » (l'assaut français gagne 56 %).

**Aussi fait** (0.1.3) : lance-flammes allemand (Flammenwerfer 35) et américain (M1A1), qu'aucun abri n'arrête ; 59e bataille, « Le faubourg en flammes » (l'attaque américaine gagne 46 % de 60 parties entre ordinateurs).

**Aussi fait** (0.2.0) : l'invasion complète, en cinq campagnes et vingt nouvelles batailles (79 en tout) ; neuf mondes et douze terrains (Lune, Mars, astéroïde, glace, feu, planète mauve, planète des insectes, deux vaisseaux avec cloisons et portes) ; Coalition terrestre (neuf unités, deux frappes venues de l'espace) ; civils en armes. Entre ordinateurs, sur 60 parties chacune, l'attaque gagne de 35 à 65 % selon la bataille.

**Ajouté** (0.2.2) : l'ordinateur donne lui aussi l'ordre de se cacher, quand cela protège mieux une unité qu'un déplacement. Entre ordinateurs, le camp qui se cache ne gagne pas nettement plus souvent (écart dans la marge d'erreur). En 0.2.3, « Le grand cratère » et « La mine » sont rééquilibrées : l'attaque y gagne 48 et 57 % de 200 parties, contre 30 et 34 % avant. Livret à jour, en français (`docs/livret`) et en anglais (`docs/booklet`), avec des captures refaites. En 0.2.4, trois batailles trop faciles pour l'attaque sont corrigées (parties gagnées par l'attaque, entre ordinateurs) : « Vingt ans après » de 67 à 52 %, « La grande charge » de 93 à 48 %, « La percée » de 81 à 62 %, encore un peu facile. « La grande vallée » est à 58 %, sans changement.

**Ajouté ensuite** (31/12/2026) : ordre de se cacher, espion, assaut montré avec sa chance, embuscade, tir à bout portant, premier tir d'un tireur d'élite caché, explication des chances ; documents en anglais par défaut, version française à côté (`_fr`) ; installation sous Windows, contrôlée par la CI.

**Pas vérifié** : sous Windows, personne n'a vu la fenêtre du jeu ; sous Fedora 45, le jeu démarre, mais aucune partie n'y a été jouée ; l'équilibre n'a pas été mesuré face à un joueur. Le changement de règle sur les hauteurs l'a peu touché : sur 31 batailles à relief et 40 parties chacune entre ordinateurs, l'attaque passe de 59 à 61 % de victoires ; les trois très grandes n'ont pas été mesurées. En relief, les commandes qui tournent la vue n'ont pas été essayées à la main.

**Reste à faire** : une partie sous Fedora, autres batailles entre les époques.

## Technique

Rust, édition 2024. `crates/rules` (règles), `crates/tool` (ligne de commande), `crates/game` (fenêtre, Bevy).

## Lancer et tester

```bash
cargo run -j 4
cargo run -p lisiere-tool -- phases
cargo run -p lisiere-tool -- verifier
cargo run -p lisiere-tool -- simuler
cargo run -p lisiere-tool -- generer ma-carte --type ville
scripts/ci.sh
scripts/installer.sh
```

## Dépôts et mise en service

`origin` : `clacharm/lisiere` sur GitHub, public depuis le 2026-12-29. `main` est protégée : pull request et CI verte obligatoires.

## Documents

| Document | Présent |
|---|---|
| README | oui, [README.md](../README.md) (anglais) et [README_fr.md](../README_fr.md) |
| CHANGELOG | oui, [CHANGELOG.md](../CHANGELOG.md) |
| CONTRIBUTING | oui, [CONTRIBUTING.md](../CONTRIBUTING.md) |
| LICENSE | oui, GPL-3.0-or-later |

## Points à surveiller

- Ne rien reprendre d'un jeu publié : ni textes, ni cartes, ni pions, ni tableaux, ni valeurs.
- `ttf-parser` (tiré par Bevy sous Linux) n'est plus maintenu : toléré dans `deny.toml` jusqu'au 2027-06-30 au plus tard.
- Niveau 3 car le modèle ne propose pas moins ; l'usage actuel correspond plutôt au niveau 1.

## Historique de la fiche

- 2026-12-28 : création ; nom Lisière, GPL, Bevy, dépôt GitHub.
