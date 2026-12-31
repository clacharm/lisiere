# Les règles de Lisière

Le jeu affiche ce fichier : le menu et l'aide le montrent en entier, et le bouton « Règles » d'une unité n'en montre que les parties qui la concernent. La dernière partie, pour ceux qui règlent le jeu, liste toutes les valeurs à ajuster. Le texte anglais est dans [RULES.md](RULES.md) : les deux fichiers ont les mêmes parties, dans le même ordre.

## Le but
<!-- pour : général -->

L'attaquant gagne s'il tient tous les objectifs à la fin du dernier tour. Sinon, le défenseur gagne. Un camp sans aucune unité, ni sur la carte ni en renfort, a perdu : la bataille s'arrête, mais le joueur qui a gagné peut continuer pour prendre les drapeaux restants, jusqu'au dernier drapeau ou au dernier tour. Sa victoire reste acquise.

On tient un objectif dès qu'on y est seul, et on le garde en partant, jusqu'à ce que l'ennemi y passe.

## L'échelle
<!-- pour : général -->

Une case fait 50 m environ. Un pion est une équipe ou une arme. Il y a 3 unités au plus par case.

## Le tour
<!-- pour : général -->

Chaque camp joue à son tour, en huit phases :

- **Ralliement** : les unités démoralisées essaient de se reprendre.
- **Tir** : tirer ici empêche ensuite de bouger.
- **Mouvement** : bouger, embarquer, débarquer, construire, détruire.
- **Riposte** : c'est l'ennemi qui tire.
- **Tir en marche** : ceux qui n'ont pas encore tiré le font, deux fois moins fort s'ils ont bougé.
- **Repli** : les unités démoralisées reculent.
- **Avance** : chaque unité peut avancer d'une case, même chez l'ennemi : c'est l'assaut.
- **Corps à corps** : là où les deux camps partagent une case.

## Mortiers et canons
<!-- pour : lourde -->

Cette arme ne tire pas dans un tour où elle a bougé.

Si elle reste en place, elle règle son tir : chaque tir sur la même case ou une case voisine ajoute 25 % de puissance au suivant, jusqu'à 75 %. Bouger ou viser ailleurs annule le réglage.

## Tir par-dessus les obstacles
<!-- pour : indirecte -->

Le mortier tire sans voir la cible, si une unité de son camp la voit. Il ne tire pas trop près : 3 cases au moins.

## Tireur de précision
<!-- pour : précise -->

Il tire seul, sur une seule unité de la pile : celle qui vient de tirer, sinon celle du dessus. L'abri ne protège plus une unité qui vient de tirer.

## Se cacher
<!-- pour : discrète -->

L'ennemi ne voit pas cette unité tant qu'il ne l'a pas repérée. Elle risque d'être repérée à chaque tour où l'ennemi a vue sur elle, et à chaque tir. Une unité ennemie sur une case voisine la repère toujours.

Un tireur d'élite ne se cache qu'à l'abri. Les commandos et le corps franc se cachent aussi à découvert, mais moins bien.

**Se cacher sur ordre** (touche H) : pendant le mouvement, une unité discrète ou une équipe de voltige à l'abri, qui n'a ni bougé ni tiré, peut se cacher au lieu de bouger. Si aucun ennemi ne la voit, elle disparaît à coup sûr. Sinon, elle a la chance affichée d'y arriver, et aucune face à un ennemi voisin. Tant qu'elle ne bouge pas et ne tire pas, elle est deux fois plus difficile à repérer.

## Espion
<!-- pour : espion -->

Il passe pour un civil : seul un ennemi sur une case voisine le repère, même à découvert. Il redevient discret au tour suivant s'il s'éloigne.

Il ne tire pas et ne prend pas d'objectif, mais ce qu'il voit, vos mortiers et votre artillerie peuvent le viser.

## Chef
<!-- pour : chef, pied -->

Tant qu'il est valide, les unités à pied et les canons de sa case sont mieux dirigés :

- **Tir** : 15 % de puissance en plus.
- **Moral** : 1 point de plus.
- **Mouvement** : 1 point de plus, s'il est avec eux au début du mouvement.
- **Sang-froid** : une unité ne peut pas être démoralisée tant qu'elle a perdu moins de la moitié de ses hommes. Seule exception : sauter d'un véhicule détruit. Au corps à corps, le camp ne lâche pas tant qu'une de ses unités est dans ce cas.

Il ajoute aussi 30 points à la chance de se rallier, sur sa case et les cases voisines. Il ne peut rien pour les véhicules ni pour un autre chef.

## Véhicules
<!-- pour : véhicule -->

Un véhicule n'entre ni dans les bois, ni dans les maisons, ni dans les rochers. La route est son terrain le plus rapide.

La flèche jaune montre son avant. Pivoter coûte un point de mouvement par sixième de tour.

Le blindage est plus épais de face que de flanc. Une arme perce une fois sur deux un blindage égal à sa force de perçage, avec 20 points de chance en plus ou en moins par cran d'écart, et jamais plus de 95 %. Contre un blindage de 0, comme celui d'un camion, toute balle perce. Une arme qui ne perce pas ne peut rien, sauf au corps à corps.

## Autres mondes
<!-- pour : général -->

Sur la Lune, sur Mars et plus loin, et à bord des vaisseaux, les règles restent les mêmes. Quelques terrains ne se passent pas comme les autres :

- **Lave et crevasses** : seules les unités qui volent passent au-dessus, et elles peuvent s'y arrêter. La vue est libre.
- **Cloisons d'un vaisseau** : personne ne passe, ni les tirs ni la vue. Il faut prendre la porte.
- **Portes** : on y entre pour 2 points, à pied ou en véhicule. Elles arrêtent la vue : on ne voit derrière qu'une fois dedans.
- **Vide autour d'un vaisseau** : personne n'y va.

Aucun obstacle ne se pose sur ces cases, sauf dans une porte. Cristaux, champignons géants, tours de l'Essaim et dômes arrêtent la vue et les véhicules, comme un bois ou une maison.

## Transport
<!-- pour : transport -->

Un camion ou un semi-chenillé emporte 2 unités à pied ou canons au plus. Pendant le mouvement, sur la même case : on embarque, il roule, on débarque. Une unité ne fait qu'un trajet par tour.

Si le véhicule est détruit, ses passagers perdent des hommes, et un canon tracté est perdu une fois sur deux.

## Barges
<!-- pour : barge -->

Une barge ne va que sur l'eau profonde. Elle s'échoue sur une plage de sable, s'y arrête, et ses passagers débarquent sur sa case (touche E). Vide, elle repart au large pour laisser la place. En pleine eau, personne ne débarque.

La barge de débarquement emporte 2 unités à pied ou canons ; la barge à chars, 2 unités ou véhicules. Une unité que le scénario place en mer est déjà à bord de la barge de sa case.

Si une barge coule, ses passagers perdent des hommes et gagnent la plage voisine. Loin du bord, tous sont perdus, et un véhicule à bord coule toujours avec elle.

## Créatures à griffes
<!-- pour : griffes -->

Elles ne tirent jamais. Leur feu ne sert qu'au corps à corps : elles courent, s'arrêtent à côté de l'ennemi, puis se jettent sur lui pendant l'avance.

Pour le reste, la plupart suivent les règles des unités à pied. Il faut les toucher de loin, avant qu'elles arrivent : une créature perdue, c'est autant de force en moins au contact.

La carapace de celles qui vont à pied arrête une part du feu, de 20 % pour les coureurs à 70 % pour les fouisseurs, sauf si l'arme sait percer un blindage : lance-roquettes, canon, fusil lourd. Elle ne sert à rien au corps à corps.

## Créatures volantes
<!-- pour : volante -->

Une créature volante passe par-dessus tout, même les ennemis, pour 1 point par case. Elle peut se jeter sur n'importe quelle case voisine, un bois ou une maison compris, mais elle ne tient jamais un objectif.

Aucun abri ne la protège et une balle suffit à la percer. Les mortiers ne peuvent rien contre elle.

## Colosse et matriarche
<!-- pour : colosse -->

Ils suivent les règles des véhicules : leur carapace est un blindage, plus mince sur les côtés, et ils n'entrent pas là où un char ne passe pas. Les fusils ne leur font rien.

Il n'y en a qu'un par pion : son effectif compte les blessures qu'il peut encore subir. Un coup qui perce en fait une. Chaque blessure lui ôte aussi une part de sa force.

La matriarche aide les siens à se rallier, comme un chef.

## Nageurs et Zodiac
<!-- pour : nageur -->

Les commandos traversent l'eau profonde à la nage, pour 3 points par case. Dans l'eau, ils ne tirent pas, mais on les voit mal : 15 % par tour, et moitié moins s'ils se cachent (touche H). Ils plongent, puis remontent sur n'importe quelle rive.

Le Zodiac emporte 2 équipes et aborde toute rive où l'on peut marcher. Des nageurs peuvent le quitter n'importe où, même en pleine eau.

Des commandos dans l'eau, sur la case d'un Zodiac vide, peuvent le cacher sous l'eau (touche G). Plus personne ne le voit, mais un bateau ennemi qui passe dessus le trouve. Plus tard, ils reviennent sur la même case et le regonflent avec leurs bouteilles d'air, pour 1 point : ils montent à bord, et il repart dans le même tour.

L'ETRACO est plus rapide et porte une mitrailleuse lourde, mais on ne peut pas le cacher, et il n'aborde que les plages.

## Hélicoptères
<!-- pour : hélicoptère -->

Un hélicoptère survole tout, même les ennemis, pour 1 point par case, sans se soucier des pentes, des barbelés ni des mines. Il ne tient jamais un objectif. La navette de la Coalition terrestre suit les mêmes règles.

Il ne prend et ne dépose ses passagers que dans une clairière : une case où un véhicule pourrait aller. Il emporte 2 unités à pied ou canons.

Aucun abri ne le protège, même au-dessus de la jungle, mais les mortiers ne peuvent rien contre lui. Une balle suffit à percer un hélicoptère de transport ; l'hélicoptère armé ne craint que les mitrailleuses lourdes et les roquettes. S'il tombe, ses passagers perdent des hommes.

## Navires
<!-- pour : navire -->

Un navire de guerre reste sur l'eau profonde. Ses canons portent très loin, par-dessus les obstacles, sur une case qu'un des siens voit. Comme les armes lourdes, il ne tire pas pendant un tour où il a bougé.

## Lance-flammes
<!-- pour : flammes -->

Aucun abri n'arrête les flammes : une maison, un bois ou un abri creusé ne protègent pas du tout. Il vise la case voisine, jamais plus loin, sauf celui de la Coalition terrestre, qui porte à 2 cases. Il peut brûler un véhicule léger.

L'équipe compte deux appareils et se fait vite repérer. Amenez-la à couvert, sous le tir des autres, contre une position que rien d'autre ne déloge.

## Sapeurs
<!-- pour : sapeur -->

Ils repèrent les mines des cases voisines. Pendant le mouvement, s'ils n'ont ni bougé ni tiré, ils travaillent sur leur case ou une case voisine :

- **Dégager** des barbelés ou des mines : 70 % de réussite, sans dépenser de charge.
- **Poser** des barbelés ou des mines, ou creuser un retranchement (abri 2) : une charge.
- **Construire un pont** : 3 tours de travail ; en réparer un : 2. Une charge par tour.

## Charges d'explosif
<!-- pour : charges -->

Pendant le mouvement, sans avoir bougé ni tiré, sur sa case ou une case voisine, une charge sert à :

- **Faire sauter un pont** : 70 % de réussite, et ceux qui sont dessus tombent avec lui. Un pont qui est un objectif ne peut pas être détruit.
- **Saboter** un véhicule ou un canon ennemi : 70 % de réussite, 2 pièces détruites au plus.
- **Dégager** un obstacle, pour ceux qui ne sont pas sapeurs.

L'explosion d'un pont ou d'un sabotage révèle l'unité.

## Tirer
<!-- pour : tous -->

Chance de toucher = feu ÷ (feu + moral de la cible + 2 × son abri). Les feux d'une pile s'additionnent.

Le feu baisse avec les hommes perdus, et avec la distance : la moitié à portée maximale. Sur une case voisine, à bout portant, il augmente de 50 %. Une pile visée partage les balles entre ses unités, mais chacune reçoit tout le feu d'un obus. Contre un tir de canon antichar ou de fusil lourd, l'abri compte deux fois moins.

Un coup au but coûte au plus 1 homme par tranche de 2 points de feu, au hasard.

## Embuscade et premier tir
<!-- pour : tous -->

- **Embuscade** : une unité que l'ennemi ne voit pas a un feu doublé à 3 cases ou moins.
- **Premier tir d'un tireur d'élite caché** : feu triplé, à toute distance de sa portée, sans rien perdre avec l'éloignement. Il ne tire qu'à coup sûr. Ses tirs suivants sont normaux.

La surprise ne sert qu'une fois par position : après un tir, il faut changer de case, sans être vu, pour surprendre de nouveau. Elle ne s'ajoute pas au tir à bout portant, et ne sert ni aux mortiers ni aux canons qui tirent par-dessus les obstacles.

En visant une cible, le panneau dit ce qui aide ou gêne le tir.

## Hauteurs
<!-- pour : tous -->

Une case a une hauteur de 0 à 3 ; un niveau fait 10 m environ. La hauteur est écrite dans le panneau quand on survole la case.

- **Voir** : d'en haut, on voit par-dessus un bois ou une maison plus bas, sauf juste derrière. Une crête cache ce qui est derrière elle, et le bord d'un plateau cache ce qui est à son pied à ceux qui restent en retrait. Un tir tendu (fusil, mitrailleuse, char) ne traverse jamais une hauteur, même en longeant son bord ; seuls les mortiers et l'artillerie tirent par-dessus, si un camarade voit la cible.
- **Tirer** : 10 % de feu en plus sur une case plus basse.
- **Monter** : 1 point de mouvement de plus par niveau à pied, 2 en véhicule. Descendre ne coûte rien.
- **Pente raide** : un véhicule ne peut ni monter ni descendre 2 niveaux d'un coup.

## Moral et ralliement
<!-- pour : tous -->

Une unité touchée tient avec 10 % de chances par point de moral. Sinon elle est démoralisée : elle ne tire plus et ne fait que se replier.

Au début de son tour, elle a un essai pour se rallier : 10 % par point de moral, divisé par deux à découvert sous les yeux de l'ennemi, plus 20 points avec un camarade valide sur la case, et 30 avec un chef sur la case ou à côté. Jamais plus de 95 %.

## Jonction
<!-- pour : équipe -->

Pendant le mouvement, 2 ou 3 équipes d'infanterie d'une même case peuvent former un seul pion. Son feu augmente de 10 % par équipe ajoutée : 10 % à deux, 20 % à trois. Il a un point de moral de plus et avance au pas du plus lent, mais il reçoit tout le feu d'un tir et craque en entier.

## Assaut et corps à corps
<!-- pour : tous -->

On n'entre sur une case tenue par l'ennemi que pendant l'**avance**. Presque toutes les unités le peuvent, même après avoir bougé ou tiré dans le tour, si :

- elles sont sur une case voisine et ne sont pas démoralisées ;
- elles sont 3 au plus de leur camp à y entrer ;
- le terrain et la pente le permettent : pas de véhicule dans un bois ou une maison ;
- la case n'a pas de barbelés, pour ceux qui sont à pied.

Un civil ne donne pas l'assaut. Une pastille orange marque les unités qui peuvent le donner. Choisissez-en une : les positions à sa portée sont en rouge, avec ses chances de l'emporter d'après ce que vous voyez. Entrez à plusieurs : les forces s'additionnent. Le combat a lieu à la fin de l'avance.

Le défenseur frappe d'abord, puis l'attaquant, jusqu'à ce qu'il n'en reste qu'un. Chaque camp a 60 % de chances de toucher par assaut, et coûte au plus 1 homme par tranche de 3 points de feu.

Le camp touché peut lâcher et fuir sur une case voisine, plus souvent s'il est en infériorité. Sans issue, il est capturé. Un blindé résiste à une partie des coups, selon son blindage de flanc.

## Barbelés et mines
<!-- pour : pied, véhicule -->

Les barbelés coûtent 3 points de plus à pied, 1 en véhicule, et arrêtent l'avance à pied. Les mines ennemies sont cachées : elles sautent quand on entre dans la case, et restent dangereuses ensuite. Traverser des mines connues coûte 3 points de plus.

## Pièges
<!-- pour : pied -->

Un piège ennemi est caché et ne touche que les hommes à pied : une seule équipe, une seule fois, 3 hommes au plus. L'équipe s'arrête là. Les sapeurs et les éclaireurs repèrent les pièges des cases voisines ; un piège repéré ne se déclenche plus, mais le contourner coûte 3 points de plus à pied. Les sapeurs peuvent le retirer.

## Tunnels
<!-- pour : pied -->

L'entrée d'un tunnel est cachée à l'ennemi, sauf quand il s'arrête dessus ou que ses sapeurs passent à côté. Une unité à pied de son camp ressort par une autre entrée, à 10 cases au plus, pour 3 points. Elle se cache de nouveau si l'endroit le permet.

Des sapeurs, ou une charge d'explosif, détruisent une entrée connue : 70 % de réussite.

## Appui aérien
<!-- pour : général -->

Certains scénarios donnent des avions. On en demande un pendant son tir, sur une case que ses hommes voient. Il frappe après le mouvement, peut dévier d'une case, et n'épargne personne, amis compris.

Un chasseur mitraille 1 case. Un bombardier en touche 2 ou 3 en ligne, en s'éloignant de l'ami le plus proche : elles s'affichent en rouge avant de cliquer. Aucun abri ne protège du napalm.

Une frappe orbitale touche 1 case et se demande de la même façon. Rien ne peut l'abattre, et aucun abri n'en protège.

## Défense antiaérienne
<!-- pour : antiaérienne -->

Une pièce antiaérienne tire sur l'avion ennemi qui frappe à sa portée. Si elle l'abat, il ne frappe pas. Le risque connu s'affiche avant d'appeler l'avion.

Chaque pièce ne tire que sur un avion par phase : plusieurs avions ensemble ont plus de chances de passer. Démoralisée, ou à bord d'un véhicule, elle ne tire pas. Quand elle tire, elle est repérée.

## Nuit
<!-- pour : général -->

Certaines batailles commencent la nuit. On ne voit alors qu'à 3 cases, et l'infanterie ennemie reste invisible au-delà. Les moteurs s'entendent : les véhicules restent toujours repérés.

- **Tirer trahit** : la case d'une unité qui vient de tirer se voit de loin, comme en plein jour.
- **Fusée éclairante** : pendant son tir ou le tir de défense, à 12 cases au plus d'une unité valide. Elle éclaire sa case et tout ce qui est à 2 cases, jusqu'à la fin du tour de joueur suivant. Elle éclaire aussi vos hommes s'ils sont dessous.
- **Lunettes de nuit** : les armées modernes voient à 14 cases dans le noir, et les autres ne les voient pas.
- **Aube** : à partir d'un tour prévu, on voit de nouveau loin.

## Lunettes de nuit
<!-- pour : nocturne -->

La nuit, l'unité voit et tire jusqu'à 14 cases, là où les autres ne voient qu'à 3. Ceux qui sont sur sa case en profitent. Mais son tir la trahit, comme tout le monde.

## Vétérans d'une campagne
<!-- pour : général -->

Dans une campagne, une équipe qui finit une bataille gagnée avec au moins la moitié de ses hommes devient vétérane. Elle revient au complet dans la bataille suivante si celle-ci emploie le même type d'unité, à la place d'une recrue ; sinon, elle attend une autre bataille.

Un trait jaune sur le pion marque les vétérans, deux traits l'élite. Chaque trait donne 1 de moral et 10 % de feu en plus. Une équipe perdue, ou réduite à moins de la moitié, est remplacée par des recrues. Rejouer une bataille gagnée remplace ses vétérans.

## Renforts
<!-- pour : général -->

Des unités peuvent arriver en cours de partie, à un tour prévu. Si leur case est prise, elles arrivent à 3 cases au plus, ou attendent le tour suivant.

## Valeurs à régler
<!-- pour : réglage -->

Pour changer une option, il suffit de dire laquelle. Les valeurs du code sont dans `crates/rules/src`, celles des unités dans `data/`.

| Règle | Valeur actuelle | Où |
|---|---|---|
| Unités par case | 3 | `battle.rs`, `STACK_LIMIT` |
| Poids de l'abri dans le tir | 2 × l'abri | `fire.rs`, `COVER_WEIGHT` |
| Pertes par coup au but | 1 homme par 2 points de feu | `fire.rs`, `FIRE_PER_LOSS` |
| Réglage du tir, par tir | +25 % | `fire.rs`, `CORRECTION` |
| Réglage du tir, au plus | +75 % | `fire.rs`, `RANGED` |
| Ralliement : camarade | +20 points | `fire.rs`, `COMRADE` |
| Ralliement : chef | +30 points | `fire.rs`, `LEADER` |
| Jonction : tir, par équipe ajoutée | +10 % | `fire.rs`, `JOINED_FIRE` |
| Tir vers le bas | +10 % | `fire.rs`, `HIGH_FIRE` |
| Tir à bout portant | +50 % | `fire.rs`, `POINT_BLANK` |
| Embuscade | +100 %, à 3 cases | `fire.rs`, `AMBUSH`, `AMBUSH_RANGE` |
| Premier tir d'un tireur d'élite caché | +200 % | `fire.rs`, `FIRST_SHOT` |
| Montée, par niveau | +1 point à pied, +2 en véhicule | `map.rs`, `CLIMB` |
| Vue la nuit | 3 cases | `night.rs`, `NIGHT_SIGHT` |
| Vue avec des lunettes de nuit | 14 cases | `night.rs`, `NIGHT_VISION` |
| Lumière d'une fusée | 2 cases autour | `night.rs`, `FLARE_LIGHT` |
| Hauteur la plus grande | 3 | `map.rs`, `HIGHEST` |
| Hauteur d'un bois, d'une maison, de rochers | 1 niveau | `map.rs`, `top` |
| Chef : tir | +15 % | `fire.rs`, `LED_FIRE` |
| Chef : moral | +1 | `battle.rs`, `LED_MORALE` |
| Chef : mouvement | +1 | `battle.rs`, `LED_MOVEMENT` |
| Chef : pas de démoralisation | avant 50 % de pertes | `battle.rs`, `is_firm` |
| Corps à corps : toucher | 60 % | `assault.rs`, `STRIKE` |
| Canon tracté perdu avec son véhicule | 50 % | `transport.rs`, `GUN_LOST` |
| Dégager un obstacle | 70 % | `engineers.rs`, `CLEARING` |
| Barbelés à pied, mines connues | +3 points | `engineers.rs`, `SLOW` |
| Barbelés en véhicule | +1 point | `engineers.rs`, `CRUSHED` |
| Abri d'un retranchement | 2 | `engineers.rs`, `SHELTER` |
| Vétérans : tir, par trait | +10 % | `veterans.rs`, `VETERAN_FIRE` |
| Vétérans : traits au plus | 2 | `veterans.rs`, `ELITE` |
| Puissance d'un piège | 10 | `engineers.rs`, `TRAP_FIRE` |
| Piège : pertes au plus | 3 hommes | `engineers.rs`, `TRAP_WORST` |
| Puissance des mines | 8 | `engineers.rs`, `MINES_FIRE` |
| Explosif : réussite | 70 % | `building.rs`, `CHARGE` |
| Sabotage : pièces détruites au plus | 2 | `building.rs`, `SABOTAGE` |
| Construire un pont | 3 tours | `building.rs`, `BRIDGE` |
| Réparer un pont | 2 tours | `building.rs`, `REPAIR` |
| Renforts : distance d'arrivée | 3 cases | `battle.rs`, `ENTRY` |
| Partage du feu dans une pile | selon l'arme | `data/fire.toml` |
| Hommes, feu, portée, moral, charges… | selon l'unité | `data/units.toml` |
| Abri et coût des terrains | selon le terrain | `data/terrains.toml` |
| Avions | selon l'avion | `data/aircraft.toml` |
