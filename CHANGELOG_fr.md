# Changements

*[English version](CHANGELOG.md)*

## Non publié

## 0.2.5 (2027-01-01)

- Le jeu se télécharge prêt à jouer, pour Mac, Windows et Linux : plus rien à compiler.

## 0.2.4 (2027-01-01)

- Trois batailles étaient trop faciles pour l'attaque. « Vingt ans après » : une équipe de légionnaires en moins. « La percée » : sans les derniers Sherman ni les chasseurs de chars du tour 3. « La grande charge » : sans les Abrams de renfort, et un seul Apache.

## 0.2.3 (2027-01-01)

- « Le grand cratère » et « La mine » étaient trop difficiles pour l'attaque : l'Essaim a cinq guerriers de moins dans la première, trois de moins dans la seconde.
- Le livret (PDF) est à jour et existe aussi en anglais : la vue en relief, se cacher, l'invasion, les douze terrains des autres mondes et chaque unité. Nouvelles captures d'écran dans les deux langues, dans les livrets et dans le README.

## 0.2.2 (2027-01-01)

- L'ordinateur cache aussi ses unités : tireurs d'élite, commandos et équipes de voltige à l'abri disparaissent quand cela les protège mieux qu'un déplacement, et attendent là en embuscade.

## 0.2.1 (2027-01-01)

- Le jeu démarre plus vite : les lignes de vue ne sont calculées que sur la carte que l'on joue.

## 0.2.0 (2026-12-31)

- L'invasion se joue du premier soir à la planète des insectes : cinq campagnes et vingt nouvelles batailles, sur la Terre, la Lune, Mars, un astéroïde, à bord de deux vaisseaux, puis sur une lune de glace, un monde de feu, une planète mauve et la planète mère.
- La Coalition terrestre : exosquelettes, robots éclaireurs, mécas, canons électromagnétiques, chars à sustentation, navettes, chasseurs et frappes orbitales.
- Des civils prennent les armes : habitants, gendarmes, fermiers américains et colons.
- Neuf mondes à dessiner dans l'éditeur de cartes, et douze terrains nouveaux : cratères, cristaux, lave, crevasses, champignons géants, tours, œufs, dômes, cloisons, portes, machines et vide.

## 0.1.3 (2026-12-31)

- Des lance-flammes : le Flammenwerfer 35 allemand et le M1A1 américain. Aucun abri n'arrête leur feu, sur la case voisine seulement. Une bataille, « Le faubourg en flammes », en octobre 1944.

## 0.1.2 (2026-12-31)

- L'Essaim est au complet : les coureurs, les cracheurs dont l'acide retombe par-dessus les bois et ronge les blindages légers, les fouisseurs qui attendent sous terre même à découvert, les volants, le colosse gros comme un char, et la matriarche.
- Deux batailles : « La deuxième vague », où Français et Américains défendent ensemble deux fermes, et « Le nid », un assaut en hélicoptère dans la forêt de Guyane.

## 0.1.1 (2026-12-31)

- Une nouvelle guerre, « L'invasion », contre des créatures venues d'ailleurs : l'Essaim. Sa première unité, les Guerriers, ne tire jamais. Ils courent, leur carapace arrête 60 % des balles, et ils se battent avec leurs faux. Une première bataille, « Premier contact », en 2031.
- Les créatures sont sculptées en volume : le pion et la figurine viennent de la même forme.

## 0.1.0 (2026-12-31)

- Tous les commandos traversent l'eau à la nage, et s'y cachent en plongée. Deux bateaux : le Zodiac, que des nageurs cachent sous l'eau puis regonflent pour repartir dans le même tour (touche G), et l'ETRACO. Une bataille de nuit, « Le port dans la nuit ».
- Une armée française des années 2000 : vingt unités, dont la Légion, les marsouins (RIMa), les paras (RPIMa), les CRAP, les commandos marine, le Leclerc et le Tigre, avec une bataille, « Vingt ans après ».
- Ce qui ne va pas dans une carte ou un scénario, et `--help`, sont dits dans la langue du joueur.
- Les règles donnent la plus grande chance de percer un blindage, 95 %.
- « Le bourg sous les bombes », « La base dans la nuit » et « Le convoi » : plus d'assaillants, car ces batailles étaient devenues trop faciles à défendre.
- Windows : `scripts/installer.ps1` installe le jeu, avec une entrée dans le menu Démarrer. Compilé et testé automatiquement, mais personne n'y a encore joué.
- Tir : 50 % de feu en plus à bout portant, feu doublé en embuscade à 3 cases ou moins, et feu triplé pour le premier tir d'un tireur d'élite caché, à toute distance. Le panneau explique chaque chance (distance, abri, pile, mouvement) et donne celle de toucher au moins une unité. Les parties en cours peuvent ne plus se reprendre.
- L'assaut est montré : pendant l'avance, une pastille orange marque les unités qui peuvent entrer chez l'ennemi. Les positions à leur portée sont en rouge, avec les chances de l'emporter, sur la case et sur un bouton. Pendant le mouvement, le jeu explique pourquoi on ne peut pas encore entrer.
- L'espion : un civil sans arme que seul un ennemi voisin repère, et qui voit pour vos mortiers. Un résistant dans les haies de 1944, un agent infiltré aux dépôts d'Indochine et un autre au canal du Vietnam. Une partie en cours dans une de ces trois batailles ne peut plus se reprendre.
- Un ordre « Se cacher » (touche H) : pendant le mouvement, tireurs d'élite, commandos et équipes de voltige à l'abri peuvent disparaître au lieu de bouger. L'ordinateur ne donne pas encore cet ordre.
- Entre deux batailles d'une campagne, une page fait le bilan : pertes, équipes de vétérans qui continuent, avancement, et présentation de la bataille suivante. Après une défaite, elle propose de rejouer avec les mêmes équipes. Chaque bataille de campagne s'ouvre sur sa mission.
- Une fois l'ennemi éliminé, la bataille est gagnée mais ne se ferme plus : un bouton permet de prendre les drapeaux restants, tant qu'il reste des tours.
- Sous Linux, l'icône du jeu s'affiche dans le menu des applications et dans la barre des tâches.
- Chaque tir montre qui tire sur qui : cadre jaune autour du tireur, rouge autour de la cible. Un tir de mortier ou d'artillerie est dessiné en cloche, un tir tendu en ligne droite. Un ennemi caché qui tire n'est toujours pas montré.
- Une hauteur arrête la vue et les tirs tendus même quand la ligne longe son bord. Une partie en cours sur une carte à relief peut ne plus se reprendre si un de ses tirs passait par là.
- Les pions à plat se tournent aussi : leur dessin regarde l'ennemi, à gauche ou à droite. Sans ennemi en vue, l'attaquant regarde à droite et le défenseur à gauche. Un véhicule suit sa flèche. Les chiffres et l'emblème ne bougent pas.
- Vue en relief (touche B, réglages ou `--relief`) : soldats, véhicules et avions en volume sur leur socle, maisons, cabanes, ponts et arbres là où la carte les montre, collines, ombres et nuit. Une maison occupée perd son toit pour montrer ses occupants. Les mêmes clics et les mêmes règles ; Alt et deux doigts, Alt et les flèches ou le bouton du milieu tournent autour. La vue à plat reste celle du départ, et celle des éditeurs.
- Le jeu en anglais : textes, règles, batailles et unités. La langue se choisit dans les réglages ou avec `--langue`, et change tout de suite. Les documents sont en anglais par défaut ; leur version française finit par `_fr`.
- Une IA extérieure peut jouer l'adversaire : un modèle servi par Ollama, à choisir dans les réglages, ou n'importe quel programme qui répond à une adresse (`--ia`, `--modele`). Elle ne reçoit que ce que voit son camp et choisit parmi les ordres permis. Si elle ne répond plus, l'ordinateur reprend. Voir `docs/API_fr.md`.
- `lisiere-tool affronter` fait jouer une bataille à une IA extérieure sans fenêtre ; `lisiere-tool situation` montre ce qu'elle reçoit.
- Trois très grandes batailles, à jouer seules : « La percée » (Normandie 1944, 5 × 3 km), « La grande vallée » (Vietnam, 4,5 × 3 km) et « La grande charge » (Koweït 1991, 6 × 4 km). Cinquante-trois batailles en tout.
- Nouveaux pions : les 270 unités sont redessinées en couleur, avec la tenue et la coiffure de chaque armée et une silhouette propre à chaque machine. `model`, `headgear` et `uniform`, dans les données, les règlent.
- Document des pions, `docs/COUNTERS_fr.html` : chaque unité avant et après, par époque et par armée, avec ses points forts, ses points faibles et la façon de s'en servir.
- Livret du jeu en PDF, fait avec bookai (`docs/livret`) : règles, écran, première bataille, terrains en images, batailles et présentation des troupes.
- Cartes jusqu'à 200 × 200 cases (10 × 10 km), contre 60 × 40 auparavant dans l'éditeur, qui affiche aussi la taille en kilomètres. Sur les très grandes, les détails se peignent là où l'on regarde, et la bataille s'ouvre sur vos troupes ; Espace montre toute la carte.
- Quand l'ennemi tire sur vos troupes, donne l'assaut ou envoie un avion, la vue va d'elle-même cadrer l'attaque, puis revient où vous étiez quand c'est à vous. Bouger la carte reprend la main. Un ennemi qui tire sans être vu reste secret.
- Campagnes plus longues : cinq batailles chacune, quatre au Koweït et pour « Les portes ». Vingt-deux batailles et dix cartes de plus, de mai 1940 aux années 2000 : cinquante batailles en tout. Les deux campagnes américaines du Vietnam n'en font plus qu'une.
- Bouton « Conseil » (touche C) : le meilleur ordre que trouve l'ordinateur au niveau difficile, sans rien savoir de plus que vous, avec les unités déjà choisies, une flèche sur la carte et l'astuce qui l'explique.
- Page « Astuces » (touche I) : les meilleures troupes contre chaque ennemi en vue, et à quoi sert chacune des vôtres.
- Bouton « Mission » (touche O) : relire la présentation de la bataille, ce qu'il faut tenir et jusqu'à quand. « Voir » montre un objectif sur la carte.
- « Mes troupes » : l'unité choisie sur la carte est mise en évidence et amenée à l'écran, ses voisines de case sont cerclées d'orange. Un nouveau tri, « À jouer d'abord », place en haut celles qui peuvent encore agir.
- Campagnes en deux temps : d'abord le conflit, puis ses batailles. Elles se jouent dans l'ordre : une victoire ouvre la suivante.
- « Nouvelle partie » s'appelle « Batailles » : chaque bataille s'y joue seule, dans l'ordre et dans le camp de son choix. Elles y sont rangées par date.
- Extension « Indochine 1946-1954 » : la Légion au béret vert et les parachutistes au béret rouge, avec des armes de l'après-guerre, contre le Viêt-Minh. Trois batailles et leur campagne : une route, un poste la nuit, un camp dans une cuvette.
- Vietnam : deux campagnes de plus, « La ville et le canal » avec les Américains (1968-1969) et « La route du sud » avec les Nord-Vietnamiens (1972-1975), soit quatre batailles.
- `beret`, dans la description d'une unité : la couleur des bérets dessinés sur son pion à la place des casques.
- Huit campagnes, dans l'ordre des conflits : mai 1940, front russe, débarquement, Vietnam, Afghanistan des années 1980, Koweït, années 2000, puis les portes entre les époques. Le menu range aussi les guerres par date.
- Vétérans : dans une campagne, une équipe qui garde la moitié de ses hommes revient complétée dans la bataille suivante, avec un meilleur moral et un meilleur tir. Un trait jaune la marque, deux pour l'élite.
- Pièges à pied : cachés, ils touchent une seule équipe, une seule fois. Éclaireurs et sapeurs les repèrent. « La vallée aux clairières » en a quatre, et l'éditeur de scénarios les propose.
- Trois batailles de plus, les suites de campagne : « Tenir le col », « La poursuite » et « Une longue journée ».
- Pays aride : `arid = true` dans une carte remplace l'herbe par de la terre sèche et les toits de tuiles par des maisons en terre. Un bouton de l'éditeur de cartes le règle. Les cartes d'Afghanistan et du Koweït s'en servent.
- Extension « Koweït 1991 » : Américains (Abrams, Bradley, Apache, A-10) et Français (AMX-10 RC, VAB, Milan, Gazelle) contre Irakiens (T-72, T-55, BMP-1, ZSU-23-4). Dix-huitième scénario, « Tempête sur le carrefour », avec un allié joué par l'ordinateur.
- Extension « Afghanistan 1979-1989 » : armée soviétique (AK-74, AGS-17, BMP-2, T-62, Mi-8, Mi-24, Su-25, Spetsnaz) contre moudjahidines, avec leurs missiles Stinger contre les hélicoptères et les avions. Seizième scénario, « Le col de la piste ».
- L'extension « Années 2000 » a son bouton dans le menu, une armée d'insurgés afghans et sa bataille, « Raid avant l'aube » : le dix-septième scénario commence la nuit et finit au jour.
- Combat de nuit : `night` dans un scénario donne le nombre de tours de nuit. On ne voit qu'à 3 cases, un tir trahit celui qui tire, et la carte s'assombrit là où personne ne voit. Des fusées éclairantes (`flares`, touche F ou bouton) éclairent une zone. L'éditeur de scénarios règle les deux.
- Armée américaine des années 2000, pour les batailles entre époques : fusil d'assaut à lunette, Minimi, lance-grenades à barillet M32, fusil McMillan de 12,7 mm qui porte à 1 200 m, missile Javelin, Humvee, char Abrams, Black Hawk et Apache. Leurs lunettes de vision nocturne voient à 14 cases dans le noir. Quinzième scénario, « La porte, la nuit ».
- Armes des années 1960 nettement plus puissantes que celles de 1944 : fusils d'assaut (feu 12 contre 7), lance-grenades, chars, hélicoptères armés, avions. « La porte » oppose donc peu d'Américains bien armés à une garnison plus nombreuse.
- Quatorzième scénario, « La base dans la nuit » : une base américaine attaquée de trois côtés, avec les secours à l'aube.
- Extensions : une autre guerre tient dans un dossier `data/extensions/<nom>/`, avec les mêmes fichiers que le jeu. Ses camps, unités, terrains, cartes et batailles s'ajoutent à ceux du jeu sans rien remplacer. Dans le menu, un bouton par guerre filtre les batailles, les campagnes et l'éditeur de scénarios.
- « Entre les époques » : des armées de guerres différentes peuvent se battre. L'éditeur de scénarios propose les camps de toutes les époques, et le terrain « Porte dimensionnelle » peut servir d'arrivée aux renforts. Première bataille, « La porte » : des Américains de 1967 face à une garnison allemande de 1944.
- Première extension, le Vietnam : Américains, Sud-Vietnamiens, Nord-Vietnamiens et Viêt-Cong, 38 unités, Skyraider et Phantom ; jungle, rizières et paillotes.
- Hélicoptères : ils survolent tout, prennent et déposent des troupes dans les clairières, et ne craignent pas les mortiers. L'ordinateur s'en sert : il dépose, revient chercher les autres, puis se met à l'abri.
- Tunnels : un camp passe d'une entrée cachée à une autre. L'ennemi les découvre en s'arrêtant dessus ou avec ses sapeurs, qui les détruisent.
- Napalm : aucun abri n'en protège.
- Dans un scénario, `aboard = true` place des unités dans un véhicule de leur case, au départ ou en renfort.
- Douzième scénario, « La vallée aux clairières » : un héliportage sur une carte de 34 × 24.
- Défense antiaérienne : une pièce abat parfois l'avion ennemi qui frappe à sa portée. Chacune ne tire que sur un avion par phase. Le risque connu s'affiche avant l'appel, et l'avion touché tombe sous les yeux du joueur. Une pièce par armée, un semi-chenillé M16, et les navires de guerre.
- Armée britannique, 1942-1945 : infanterie, PIAT, canons de 6, 17 et 25 livres, Cromwell, Churchill, Sherman Firefly, chenillette, commandos, barges et navires ; Typhoon et Mosquito.
- Onzième scénario, « La crête aux canons », sur une carte de 34 × 24.
- Barges de débarquement et barges à chars américaines : elles traversent l'eau, s'échouent sur le sable et débarquent hommes ou véhicules. Dans un scénario, une unité placée en mer est à bord de la barge de sa case, renforts compris.
- Contre-tireur américain.
- Navires de guerre américains : destroyer et croiseur restent au large et tirent très loin, là où un homme voit l'ennemi.
- Les bombardiers touchent 2 ou 3 cases en ligne, montrées avant le clic ; les chasseurs en mitraillent une. Nouveaux avions : A-20 Havoc et Junkers 88.
- Les avions passent au-dessus de la carte, et chaque frappe montre ses explosions et ses pertes. Quand deux avions frappaient ensemble, seul le dernier impact s'affichait.
- Dixième scénario, « La plage aux deux sorties » : un débarquement en cinq vagues, appuyé par des navires, des chasseurs et des bombardiers, sur une carte de 34 × 26.
- Chargement : la carte s'affiche tout de suite, un peu floue, puis se précise pendant que l'on joue. Elle se peint aussi trois à quatre fois plus vite.
- Éditeurs : onglets « Carte » et « Scénario » pour passer de l'un à l'autre sans rien perdre. Ce qui n'a plus sa place quand la carte change est déplacé au plus près, et le jeu le dit. « Enregistrer » garde les deux, chacun dans son fichier.
- Éditeurs : bouton « Enregistrer », qui confirme et dit où retrouver la carte ou le scénario. L'enregistrement automatique reste.
- Boutons : un contour montre celui que la souris survole, et un clic laisse une marque qui s'efface.
- Éditeur de cartes, panneaux refaits : terrains en vignettes, filtrés par type (Europe, désert, montagne, mer, ville ; `landscapes` dans `data/terrains.toml`), hauteurs dessinées, paysages en images, curseurs à glisser pour la taille et le contenu. La carte générée suit chaque réglage, sauf si l'on a dessiné dessus ; les parts qui ne tiennent pas ensemble se réduisent, au lieu d'un refus.
- Éditeur de scénarios : liste des arrivées, avec le tour de chaque groupe d'unités à régler.
- Éditeur de scénarios, dans le menu ou par `cargo run -- --composer village`. Sur une carte du jeu ou du joueur, on règle les camps, les unités, les renforts, les obstacles, les avions, les objectifs et la durée ; ce qui est impossible est refusé avec la raison, et l'éditeur liste ce qui manque avant de jouer. Les scénarios du joueur se jouent, se sauvegardent et se reprennent comme les autres. Une carte utilisée par un scénario ne peut pas être supprimée.
- Un objectif posé dans l'eau est maintenant signalé comme une erreur.
- Éditeur de cartes, dans le menu ou par `cargo run -- --editer nouvelle`. On dessine terrains et hauteurs à la souris, on génère une carte entière, ou on refait seulement les cases choisies, avec des raccords aux bords. Annuler : bouton ou Cmd + Z (Ctrl + Z sous Linux), 50 changements au plus. Chaque changement est enregistré aussitôt dans le dossier du joueur, à côté des parties ; les cartes du jeu ne sont jamais modifiées, on en fait une copie. Générer une carte après avoir dessiné ouvre un nouveau fichier : le dessin est gardé.
- Hauteurs : chaque case peut avoir une hauteur de 0 à 3 (`heights` dans les fichiers de carte, facultatif). D'en haut, on voit par-dessus un bois ou une maison plus bas ; une crête cache ce qui est derrière. Monter coûte plus cher, tirer vers le bas donne 10 % de feu en plus, et un véhicule ne franchit pas 2 niveaux d'un coup. La carte montre les pentes et des courbes de niveau. Le plateau et la ligne barbelée ont maintenant des collines ; les autres cartes restent plates.
- Générateur de cartes : collines, part au choix avec `--collines`.
- Jonction : le groupe tire mieux, 10 % de feu en plus par équipe ajoutée.
- Chef de section : les unités à pied et les canons de sa case ont 15 % de feu, 1 point de moral et 1 point de mouvement de plus, et ne sont pas démoralisés avant d'avoir perdu la moitié de leurs hommes. L'ordinateur garde ses chefs avec leurs hommes.
- Règles écrites dans `docs/RULES_fr.md`, et affichées par le jeu : dans le menu, dans l'aide, et par un bouton sur l'unité choisie, qui ne montre que ce qui la concerne.
- Réglage du tir : un mortier ou un canon qui ne bouge pas gagne 25 % de puissance à chaque tir sur la même case ou une case voisine, jusqu'à 75 %. Bouger ou viser ailleurs annule le réglage. Le panneau indique la case réglée. Les parties sauvegardées avec la version 0.0.1 ne peuvent pas être reprises.

## 0.0.1 (2026-12-29)

- Première version numérotée. `scripts/installer.sh` installe le jeu, avec son icône : Lisière.app sur Mac, une entrée dans le menu sous Linux. Le numéro de version est affiché dans le menu.
- Ouvrages : pendant le mouvement, des sapeurs qui n'ont ni bougé ni tiré posent des barbelés ou des mines, creusent un retranchement (abri 2), construisent un pont en trois tours de travail ou en réparent un en deux. Ils peuvent aussi faire sauter un pont (70 %) : qui est dessus tombe avec lui. Chaque ouvrage, chaque tour de travail et chaque explosion prend une charge (`charges` dans `data/units.toml`). Un pont qui est un objectif ne peut pas être détruit.
- Commandos, dans les armées allemande, américaine, soviétique et italienne : ils se cachent sur tous les terrains, moins bien à découvert (`open`), et leurs charges détruisent ponts, obstacles, véhicules et canons voisins. L'explosion les trahit. Le corps franc français a les mêmes capacités.
- Scénario « Le passage de la rivière », automne 1943, sur une carte de 30 × 20 : `cargo run -- crossing`. L'ordinateur construit, détruit et répare lui aussi.
- Transport : camions et semi-chenillés embarquent jusqu'à deux unités à pied ou canons de leur case (touche E ou bouton), roulent, puis les débarquent. Un seul trajet par tour et par unité. Un véhicule détruit coûte des hommes à ses passagers. Un camion n'a ni arme ni blindage : une balle suffit.
- Génie : un scénario peut poser des barbelés et des mines (`works`). Les barbelés ralentissent et arrêtent l'avance à pied ; les mines ennemies sont cachées et sautent quand on y entre. Les sapeurs, nouveaux dans les cinq armées, repèrent les mines voisines et dégagent mines et barbelés.
- Scénario « La ligne barbelée », automne 1944, sur une carte de 32 × 20 : `cargo run -- line`. L'ordinateur se sert des camions et des sapeurs.
- Les parties sauvegardées avec une version précédente ne peuvent pas être reprises : les règles ont changé.
- Appui aérien : pendant son tir, un camp demande un avion sur une case que ses hommes voient (touche V ou bouton). Il frappe après le mouvement, avant l'assaut, peut dévier d'une case et n'épargne personne. Le scénario fixe les avions disponibles et leur tour (`air`), et `data/aircraft.toml` décrit les avions. L'ordinateur s'en sert aussi.
- Armée soviétique (T-34, KV-1, T-70, fusil antichar, canon de 76) et armée italienne (bersagliers, M14/41, chenillette L3, canon automoteur de 75).
- Trois scénarios avec renforts et avions : « Deux villages dans la steppe » (front russe, 1943), « Le faubourg » (combat de rues, 1942) et « Le puits du désert » (1942).
- Page d'accueil, avec un tableau peint par le programme : nouvelle partie (scénario et camp au choix), campagnes, parties sauvegardées, réglages, aide. `cargo run` ouvre maintenant ce menu ; `cargo run -- farm` ouvre directement « La ferme à la lisière ».
- Sauvegardes : F5 ou le menu (F10) pendant la bataille. La partie en cours est gardée toute seule après chaque ordre et se reprend au lancement, ou avec `--reprendre`. Les trois dernières parties remplacées par une autre restent dans la liste.
- Première campagne, « Mai 1940 » : trois batailles, chaque victoire ouvre la suivante. Les pertes ne passent pas de l'une à l'autre.
- Armée américaine de 1942 à 1945 : infanterie, bazooka, mortier, canon de 57, Sherman, Stuart, chasseur de chars M10 et automitrailleuse M8.
- Armée allemande de 1942 à 1945 : grenadiers, MG 42, Panzerfaust, Panzerschreck, canon de 75, Panzer IV à canon long, Panther et Tigre.
- Quatrième scénario, « Le pont intact », été 1944, sur une carte de 30 × 20, avec des renforts dans les deux camps : `cargo run -- bridge`.
- L'ordinateur contourne les chars qu'il ne perce que de flanc, et tente le tout pour le tout sur un objectif dans les deux derniers tours.
- Renforts : un scénario peut faire arriver des unités à un tour prévu (`turn` dans son fichier). La fenêtre les annonce, et « Mes troupes » dit quand et où les siens arrivent. L'ordinateur ne connaît pas ceux de l'ennemi. Un camp qui en attend n'est pas battu.
- « Les chars sur le plateau » : un second échelon allemand et des secours français arrivent en cours de partie.
- Générateur de cartes, en ligne de commande : plaine, forêt, rivière, côte, montagne, désert ou ville, taille et parts au choix. Il refait aussi une partie seulement d'une carte, en prolongeant les routes et les rivières.
- Nouveaux terrains : eau profonde, pont, gué, rochers et sable. L'ordinateur contourne ce qui barre la route.
- `--carte` montre une carte seule.
- Blindés, dans les deux camps : chars et automitrailleuses. Blindage de face et de flanc, force de perçage des armes, orientation du véhicule (touche R ou boutons), bois et maisons interdits, routes plus rapides. L'infanterie ne peut les détruire qu'au corps à corps.
- Troisième scénario, « Les chars sur le plateau », sur une carte de 34 × 22 : le joueur défend.
- Sons, tous calculés par le programme : tirs selon l'arme, explosions, pas, ralliement, pertes, début de tour, victoire et défaite. Volume dans les réglages, touche M ou `--muet` pour couper.
- Second scénario, « Le village du carrefour », sur une carte de 26 × 20 : `cargo run -- village`.
- Appui lourd : mortier (tire par-dessus les obstacles si une unité voit la cible), canon d'infanterie, canon antichar (l'abri protège deux fois moins). Ces armes ne tirent pas dans un tour où elles ont bougé.
- Chef de section : 30 points de plus pour se rallier sur sa case et les cases voisines.
- Contre-tireur au fusil lourd : 18 hexagones, une balle par tour, l'abri protège deux fois moins, mais il se trahit presque toujours en tirant.
- La liste des troupes montre le pion et une jauge d'hommes pour chaque unité, et elle défile. Un clic choisit l'unité et amène la carte dessus.
- L'ordinateur calcule plus vite, et le niveau difficile réfléchit sur quatre cœurs.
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
