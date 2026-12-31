# Participer à Lisière

*[English version](CONTRIBUTING.md)*

Merci de votre intérêt ! Une idée ou une erreur se signale dans les [tickets](https://github.com/clacharm/lisiere/issues). Avant un gros changement, ouvrez un ticket pour en parler.

## La règle la plus importante : du contenu original

Ne proposez rien qui vienne d'un jeu publié : ni texte de règles, ni tableau, ni valeurs d'unités, ni carte, ni scénario, ni dessin, même redessiné. S'inspirer de l'histoire et de ses sources est bienvenu.

Vos contributions sont publiées sous [GPL-3.0-or-later](LICENSE). Pour une image, une police ou un son, indiquez l'auteur et la licence.

## Proposer un changement

La branche `main` est protégée : tout passe par une pull request.

1. Copiez le dépôt (*fork*) et créez une branche.
2. Faites un changement à la fois, avec ses tests.
3. Lancez tous les contrôles (ci-dessous).
4. Ajoutez une ligne à [CHANGELOG.md](CHANGELOG.md), et à [CHANGELOG_fr.md](CHANGELOG_fr.md), si le changement se voit en jouant.
5. Ouvrez la pull request vers `main`. Elle est fusionnée quand la CI est verte et que la relecture est faite.

## Une carte ou un scénario

Pas besoin de savoir programmer. Copiez un fichier de `data/maps` ou de `data/scenarios`, modifiez-le, puis :

```bash
cargo run -p lisiere-tool -- verifier
cargo run -j 4 -- nom_du_scenario
```

Le jeu parle français et anglais. Dans `data/`, chaque texte montré au joueur a deux lignes, `name.fr` puis `name.en` : un test refuse un texte du jeu livré sans son anglais. Les textes de la fenêtre sont dans `crates/game/src/texts.rs`, les deux langues côte à côte, et les règles dans `docs/RULES.md` et `docs/RULES_fr.md`, qui gardent les mêmes parties.

## Du code

À installer une fois, en plus de ce que demande le [README](README_fr.md) :

```bash
cargo install --locked cargo-deny cargo-llvm-cov
uvx pre-commit install
```

Tous les contrôles, les mêmes que la CI :

```bash
scripts/ci.sh
```

- Les règles vont dans `crates/rules`, qui ne dépend jamais de l'affichage.
- Cartes, unités et scénarios vont dans `data/`, jamais dans le code.
- Code, commentaires et commits en anglais. Interface dans les deux langues.
- Documents en anglais par défaut ; la version française est à côté, avec `_fr` à la fin du nom. Corriger les deux ensemble.
- Commits au format [Conventional Commits](https://www.conventionalcommits.org/fr/) : `feat: …`, `fix: …`, `docs: …`.
- Au moins 70 % des lignes de `rules` et `tool` sont couvertes par les tests.

## Une faille de sécurité

Ne la décrivez pas dans un ticket public. Utilisez [le signalement privé](https://github.com/clacharm/lisiere/security/advisories/new).
