# Lisière

*[English version](README.md)*

**Un jeu de guerre tactique au tour par tour, de mai 1940 à une invasion venue d'ailleurs en 2031.** Vous commandez des équipes de quelques hommes, des chars et des avions, sur des cartes à hexagones, contre un ordinateur qui ne triche pas. Pour Mac, Linux et Windows, libre et gratuit.

![Une bataille jouée par l'ordinateur : des tirs sur la carte à plat, puis la même bataille en relief](docs/images/animation_fr.webp)

## Le jeu

- **Soixante-dix-neuf batailles**, une par une ou en **quinze campagnes** : vos équipes survivantes deviennent vétéranes et passent à la bataille suivante.
- **Six époques historiques** : Seconde Guerre mondiale, Indochine, Vietnam, Afghanistan, Koweït 1991 et années 2000.
- **Deux séries imaginaires** : des batailles entre deux époques, et l'invasion, où les armées de la Terre affrontent l'Essaim jusque sur la Lune, sur Mars et sur d'autres mondes.
- **À plat ou en relief** : des pions sur une carte, ou des figurines entre les maisons et les arbres. La touche B passe de l'un à l'autre.
- **Voir sans être vu** : les collines arrêtent les tirs tendus, les tireurs d'élite et les commandos se cachent, un espion observe pour vos mortiers. L'ordinateur cache aussi ses unités.
- **Trois niveaux d'ordinateur**. Il ne connaît ni vos unités cachées, ni les dés à venir. Une autre IA peut aussi prendre sa place.
- **De l'aide quand vous voulez** : un conseil calculé par l'ordinateur, des astuces sur chaque troupe, la mission à relire.
- **Vos propres batailles** : un éditeur de cartes, un générateur et un éditeur de scénarios, tous dans le jeu.

| La carte à plat : qui tire, et sur qui | Entre deux batailles de campagne |
|---|---|
| ![Un tir : le tireur est entouré de jaune, sa cible de rouge](docs/images/tir_fr.jpg) | ![Le bilan : les pertes, les vétérans et la bataille suivante](docs/images/campagne_fr.jpg) |
| **L'invasion : une base sur la Lune** | **L'éditeur de scénarios** |
| ![Des dômes, des équipes de la Coalition terrestre et des cratères, en relief](docs/images/lune_fr.jpg) | ![Une carte avec ses unités, et les outils à droite](docs/images/scenario_fr.jpg) |

Le jeu parle français et anglais. Les règles, les valeurs, les cartes et les dessins sont faits pour Lisière. Le projet n'est lié à aucun éditeur de jeux.

## Installer

| Votre ordinateur | Télécharger | La première fois |
|---|---|---|
| **Mac** (macOS 11 ou plus récent, Apple ou Intel) | [Lisiere-mac.zip](https://github.com/clacharm/lisiere/releases/latest/download/Lisiere-mac.zip) | glisser Lisière dans vos Applications et l'ouvrir ; puis Réglages Système, Confidentialité et sécurité, **Ouvrir quand même** |
| **Windows** (64 bits) | [Lisiere-windows.zip](https://github.com/clacharm/lisiere/releases/latest/download/Lisiere-windows.zip) | extraire le dossier, ouvrir `lisiere.exe` ; si un avertissement bleu s'affiche, **Informations complémentaires**, puis **Exécuter quand même** |
| **Linux** (64 bits, x86) | [Lisiere-linux.tar.gz](https://github.com/clacharm/lisiere/releases/latest/download/Lisiere-linux.tar.gz) | extraire le dossier, ouvrir `lisiere` |

Ces avertissements s'affichent parce que le jeu n'est pas signé par un certificat payant. Chaque fichier est [fabriqué par GitHub](.github/workflows/release.yml) à partir du code que vous voyez ici, et son empreinte est sur la [page de téléchargement](https://github.com/clacharm/lisiere/releases/latest). Le jeu s'ouvre en français si c'est la langue de votre système ; les réglages (F2) la changent.

**Mettre à jour** : télécharger la nouvelle version à la place de l'ancienne. Vos parties restent en place, mais une partie en cours est refusée, avec un message, si les règles ou sa bataille ont changé.

Le jeu est surtout essayé sur Mac. Il démarre aussi sur Fedora 45 (GNOME, Wayland) ; les autres Linux n'ont pas été essayés. **Sous Windows, personne n'a encore joué** : le jeu y est compilé et testé automatiquement à chaque changement, mais personne n'a vu sa fenêtre. [Dites-nous](https://github.com/clacharm/lisiere/issues) ce que ça donne.

<details>
<summary><b>Le compiler soi-même</b></summary>

Il faut plusieurs minutes la première fois.

1. Installer [Rust](https://rustup.rs) et Git.
2. Sur Fedora, ajouter :

   ```bash
   sudo dnf install gcc-c++ pkgconf-pkg-config libX11-devel alsa-lib-devel systemd-devel wayland-devel libxkbcommon-devel
   ```

3. Puis, sur Mac comme sur Linux :

   ```bash
   git clone https://github.com/clacharm/lisiere.git
   cd lisiere
   scripts/installer.sh
   ```

   Sous Windows, la dernière ligne est `powershell -ExecutionPolicy Bypass -File scripts\installer.ps1`. Rust demande les outils C++ de Visual Studio à son installation.

Le jeu se trouve alors dans les Applications du Mac, dans le menu de Linux ou dans le menu Démarrer de Windows. Pour le mettre à jour : `git pull`, puis le même script.

</details>

## Première partie

1. Menu, **Batailles**, « La ferme à la lisière ».
2. Un clic choisit une unité ou une pile et montre où elle peut aller ; un second clic l'y envoie. Recliquer sur la pile n'en emmène qu'une partie.
3. Pendant le tir, choisir un tireur entoure ses cibles. Sous la souris, la chance de toucher s'affiche ; un clic tire.
4. **Entrée** finit la phase. Une pastille verte compte les unités qui peuvent encore agir.
5. L'attaque gagne si elle tient tous les objectifs à la fin du dernier tour. Une fois l'ennemi éliminé, vous pouvez continuer pour prendre les derniers drapeaux.

Perdu ? **C** demande un conseil à l'ordinateur, qui montre l'ordre sur la carte et dit pourquoi.

![Le conseil de l'ordinateur : l'ordre proposé, sa flèche sur la carte et la raison](docs/images/conseil_fr.jpg)

### Les commandes

| Pour | Faire |
|---|---|
| Déplacer la carte | deux doigts, clic droit maintenu ou flèches |
| Zoomer | pincer (Mac), Ctrl + deux doigts (Linux) ou molette |
| Voir toute la carte | Espace |
| Passer du plat au relief | B |
| Tourner autour, en relief | W et X, les boutons en bas de la carte, Alt + deux doigts ou bouton du milieu |
| Unité suivante, désélectionner | Tab, Échap |
| Conseil, mission, astuces, troupes | C, O, I, T |
| Embarquer ou débarquer, pivoter | E, R |
| Se cacher | H |
| Cacher un Zodiac sous l'eau, le regonfler | G |
| Appeler un avion, tirer une fusée éclairante | V, F |
| Aide, réglages (dont la langue), sauvegarder, menu | F1, F2, F5, F10 |

## Pour aller plus loin

| Document | Contenu |
|---|---|
| [Règles](docs/RULES_fr.md) | les règles complètes, aussi dans le jeu par le bouton « Règles » |
| [Livret (PDF)](https://github.com/clacharm/lisiere/releases/download/livret/Lisiere-livret.pdf) | l'écran expliqué, une première bataille pas à pas, les règles, les terrains, les batailles et chaque unité ([en anglais](https://github.com/clacharm/lisiere/releases/download/livret/Lisiere-booklet.pdf)) |
| [Pions](docs/COUNTERS_fr.html) | chaque unité, ses points forts et ses points faibles (page à télécharger puis à ouvrir) |
| [Fabriquer des cartes et des batailles](docs/CREATING_fr.md) | les éditeurs, le générateur et les fichiers de `data/` |
| [Jouer contre une autre IA](docs/API_fr.md) | brancher un modèle d'[Ollama](https://ollama.com) (réglages, « Chercher une IA sur ce poste ») ou son propre programme |
| [Nouveautés](CHANGELOG_fr.md) | ce qui a changé |

## Participer

Une question, le récit d'une bataille, un scénario à partager : les [discussions](https://github.com/clacharm/lisiere/discussions) sont ouvertes. Une erreur : les [tickets](https://github.com/clacharm/lisiere/issues/new/choose). Par où commencer : les [premières tâches](https://github.com/clacharm/lisiere/labels/good%20first%20issue), dont certaines sans code. Le reste est dans [CONTRIBUTING_fr.md](CONTRIBUTING_fr.md). Pour essayer sans installer : `cargo run -j 4`, ou `cargo run -j 4 -- village` pour ouvrir directement une bataille.

Le code est en Rust, avec [Bevy](https://bevy.org) : les règles dans `crates/rules`, la fenêtre dans `crates/game`, la liaison avec une autre IA dans `crates/outside`, l'outil en ligne de commande dans `crates/tool`, et tout le contenu du jeu dans `data`.

## Licence

[GPL-3.0-or-later](LICENSE). Les polices gardent leur propre licence, livrée dans `crates/game/assets/fonts` : Fira Sans (OFL) et Special Elite (Apache 2.0).
