# Changements

## Non publié

- Jonction : pendant le mouvement, 2 ou 3 équipes d'infanterie d'une même case peuvent former un seul pion. Le groupe agit d'un bloc et a un point de moral de plus, mais il reçoit tout le feu d'un tir et craque en entier. On peut le séparer.
- Repli : les unités démoralisées reculent vers un abri ou hors de vue. À découvert devant l'ennemi, elles se rallient deux fois moins bien.
- Ralliement joué : au début du tour, un clic tente de rallier une unité démoralisée, avec la chance affichée. Un camarade valide sur la même case ajoute 20 points. Finir la phase le tente pour les autres.
- Les unités cachées portent la mention « caché » sur la carte, dans la liste des troupes et dans le panneau.
- Corps à corps : le camp touché peut lâcher et fuir sur une case voisine, démoralisé, plus souvent s'il est en infériorité. Sans issue, il est capturé.
- « La ferme à la lisière » : une équipe de voltige française de plus, pour garder l'équilibre.
- Bandeau au-dessus de la carte : qui joue, le tour et toutes les phases, celle en cours allumée.
- Panneau de droite réorganisé en cartes : à faire, sélection, case survolée, ce qui vient de se passer.
- Liste des troupes, à ouvrir à gauche (bouton ou touche T) : effectif, position et ce que chaque unité peut encore faire. Un clic la choisit.
- Réglages (F2) et aide (F1) dans une fenêtre à part. Le niveau de l'ordinateur s'y règle.
- Tireurs d'élite : portée de 12 hexagones (600 m, à 50 m par hexagone).
- Trois niveaux pour l'ordinateur : facile, normal, difficile (`--niveau`, ou les réglages). Le difficile imagine la suite avant chaque ordre.
- `lisiere-tool simuler` oppose les niveaux (`--attaque`, `--defense`) et joue plusieurs parties à la fois (`--taches`).
- Ordinateur adverse : il tire, se déplace, défend ou prend les objectifs, sans connaître les unités cachées.
- Avance, assaut et corps à corps ; victoire de l'attaque si elle tient tous les objectifs à la fin.
- `lisiere-tool simuler` : l'ordinateur joue contre lui-même pour juger l'équilibre d'un scénario.
- Tireurs d'élite et dissimulation : unités cachées, repérées au hasard, en tirant ou de près ; embuscades pendant le mouvement.
- Équipes d'assaut, de voltige et d'appui, infanterie et corps franc : les tirs coûtent des hommes, et le feu baisse avec eux.
- Tir : ligne de vue, portée, abri, chances de toucher affichées avant de tirer. Une pile additionne ses feux et partage ce qu'elle reçoit selon l'arme (`data/fire.toml`). Démoralisation, pertes et ralliement.
- Mitrailleuses, une par camp.
- Déplacement des unités à la souris, seules ou en pile : contour de la zone accessible, trajet et coût sous la souris, unités encore disponibles signalées, le terrain coûte des points.
- Carte peinte par le programme, vue d'avion : bois arbre par arbre, toits, blé, chemins. Pions en carton avec silhouettes de soldats.
- Piles d'unités : 3 au plus par hexagone.
- Fenêtre : carte dessinée, pions, objectifs, panneau d'informations, zoom et déplacement. `--capture` enregistre une image.
- De 2 à 4 camps répartis en équipes ; chaque ennemi joue son tir défensif.
- Fichiers du jeu dans `data/` : nations, terrains, unités, une carte et un scénario ; `lisiere-tool verifier` les contrôle et explique chaque erreur.
- Le jeu s'appelle Lisière, sous licence GPL-3.0-or-later.
- Trois paquets : règles, outil sans fenêtre, fenêtre Bevy.
- Plateau hexagonal : voisins et distances.
- Suite de jeu : huit phases, numéro de tour.
- Création du projet à partir du modèle `modeles-projets` 1.1.0.
