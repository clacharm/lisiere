# Lisière

Jeu de plateau tactique au tour par tour, sur la Seconde Guerre mondiale. GPL-3.0-or-later.

- **Niveau 3** (en service). Ce qu'il exige est dans `docs/exigences.md`.
- `crates/rules` : les règles, sans Bevy. `crates/tool` : outil sans fenêtre. `crates/game` : la fenêtre (Bevy). Les règles ne dépendent jamais de l'affichage.
- Cartes, unités et scénarios vivent dans `data/`, jamais dans le code.
- Règles, tableaux, cartes et textes originaux : ne rien recopier d'un jeu publié.
- Tous les contrôles : `scripts/ci.sh`. La CI lance le même script.
- Code et commits en anglais. Interface en français et en anglais. Documents en anglais par défaut, version française à côté avec `_fr` à la fin du nom (sauf `docs/FICHE_PROJET.md`, `docs/exigences.md` et ce fichier, en français seulement).
- Au plus 4 tâches en parallèle sur le poste.
- Jamais de push direct sur `main` : une branche, une PR, une relecture.
- Projet né du modèle `modeles-projets` : un réglage qui vaut pour tous les projets se corrige là-bas, puis `uvx copier update`. Ne pas modifier `.copier-answers.yml` à la main.
