---
nom: Lisière
resume: Jeu de plateau tactique au tour par tour sur la Seconde Guerre mondiale, pour Mac et Linux.
categorie: application de bureau
etat: en développement
niveau: 3
version: 0.2.0
prochaine_etape: L'ordinateur adverse et les conditions de victoire, pour un premier scénario jouable.
verifie_le: 2026-12-29
---

# Lisière : fiche d'état

## À quoi il sert

Jouer sur ordinateur à un jeu tactique au tour par tour, à l'échelle du groupe de combat, dans l'esprit des jeux de guerre sur carte à hexagones.

## Où il en est

**Fait** : nom, licence GPL ; projet créé avec Copier, découpé en trois paquets ; hexagones (voisins, distances) ; tours en huit phases, 2 à 4 camps en équipes ; Bevy 0.20.1 compilé sur Mac, la fenêtre montre la carte vue d'avion, les pions, les piles (3 unités au plus) et un panneau d'informations ; compilé aussi sous Ubuntu par la CI ; fichiers du jeu dans `data/` (une carte, un scénario) et leur vérification.

**En cours** : mouvement (PR 4) et tir (ligne de vue, portée, distance, abri, piles, démoralisation, ralliement, mitrailleuses), faits et à relire ; rien n'a encore été essayé sous Fedora.

**Reste à faire** : ordinateur adverse, conditions de victoire, déroute, combat rapproché, éditeur de scénarios.

## Technique

Rust, édition 2024. `crates/rules` (règles), `crates/tool` (ligne de commande), `crates/game` (fenêtre, Bevy).

## Lancer et tester

```bash
cargo run -j 4
cargo run -p lisiere-tool -- phases
cargo run -p lisiere-tool -- verifier
scripts/ci.sh
```

## Dépôts et mise en service

`origin` : `clacharm/lisiere` sur GitHub, public depuis le 2026-12-29. `main` est protégée : pull request et CI verte obligatoires.

## Documents

| Document | Présent |
|---|---|
| README | oui, [README.md](../README.md) |
| CHANGELOG | oui, [CHANGELOG.md](../CHANGELOG.md) |
| CONTRIBUTING | oui, [CONTRIBUTING.md](../CONTRIBUTING.md) |
| LICENSE | oui, GPL-3.0-or-later |

## Points à surveiller

- Ne rien reprendre d'un jeu publié : ni textes, ni cartes, ni pions, ni tableaux, ni valeurs.
- `ttf-parser` (tiré par Bevy sous Linux) n'est plus maintenu : toléré dans `deny.toml` jusqu'au 2027-06-30 au plus tard.
- Niveau 3 car le modèle ne propose pas moins ; l'usage actuel correspond plutôt au niveau 1.

## Historique de la fiche

- 2026-12-28 : création ; nom Lisière, GPL, Bevy, dépôt GitHub.
