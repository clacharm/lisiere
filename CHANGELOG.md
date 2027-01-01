# Changes

*[Version française](CHANGELOG_fr.md)*

## Unreleased

## 0.2.5 (2027-01-01)

- The game can be downloaded ready to play, for Mac, Windows and Linux: nothing to build any more.

## 0.2.4 (2027-01-01)

- Three battles were too easy for the attack. "Twenty years later": one Legion team fewer. "The breakout": without the last Shermans nor the tank destroyers of turn 3. "The great charge": without the Abrams that came as reinforcements, and a single Apache.

## 0.2.3 (2027-01-01)

- “The great crater” and “The mine” were too hard for the attack: the Swarm has five warriors fewer in the first, three fewer in the second.
- The booklet (PDF) is up to date and now exists in English too: the view in relief, hiding, the invasion, the twelve terrains of other worlds and every unit. New screenshots in both languages, in the booklets and in the README.

## 0.2.2 (2027-01-01)

- The computer hides its units too: snipers, commandos and scouts in cover disappear when that protects them better than a move, and wait there in ambush.

## 0.2.1 (2027-01-01)

- The game starts faster: lines of sight are only worked out on the map being played.

## 0.2.0 (2026-12-31)

- The invasion can be played from the first evening to the planet of the insects: five campaigns and twenty new battles, on the Earth, the Moon, Mars, an asteroid, aboard two ships, then on a moon of ice, a world of fire, a mauve planet and the mother planet.
- The Earth coalition: exoskeletons, scout robots, mechas, railguns, hover tanks, shuttles, fighters and orbital strikes.
- Civilians take up arms: villagers, gendarmes, American farmers and colonists.
- Nine worlds to draw in the map editor, and twelve new terrains: craters, crystals, lava, crevasses, giant mushrooms, towers, eggs, domes, bulkheads, doors, machines and void.

## 0.1.3 (2026-12-31)

- Flamethrowers: the German Flammenwerfer 35 and the American M1A1. No cover stops their fire, at the hex next door only. A battle, "The burning suburb", in October 1944.

## 0.1.2 (2026-12-31)

- The Swarm is complete: runners, spitters whose acid falls over the woods and eats through light armour, burrowers that wait under the ground even in the open, flyers, the colossus as large as a tank, and the matriarch.
- Two battles: "The second wave", where French and American troops defend two farms together, and "The nest", an assault by helicopter in the forest of French Guiana.

## 0.1.1 (2026-12-31)

- A new war, "The invasion", against creatures from elsewhere: the Swarm. Its first unit, the Warriors, never fires. They run, their shell stops 60% of the bullets, and they fight with their scythes. A first battle, "First contact", in 2031.
- Creatures are sculpted in volume: the counter and the statue come from the same shape.

## 0.1.0 (2026-12-31)

- Every commando swims across water, and dives to hide there. Two boats: the Zodiac, which swimmers hide under the water, then blow up again to leave in the same turn (G key), and the ETRACO. A night battle, "The harbour at night".
- A French army of the 2000s: twenty units, among them the Foreign Legion, the marines and marine paras, para commandos and naval commandos, the Leclerc and the Tigre, with a battle, "Twenty years later".
- What is wrong in a map or a scenario, and `--help`, are now said in the language of the player.
- The rules give the highest chance to pierce armour, 95%.
- "The town under the bombs", "The base in the night" and "The convoy": more attackers, as these battles had become too easy to defend.
- Windows: `scripts/installer.ps1` installs the game, with an entry in the Start menu. Built and tested automatically, not yet played by anyone.
- Fire: 50% more fire point-blank, fire doubled in an ambush at 3 hexes or less, and fire tripled for the first shot of a hidden sniper, at any distance. The panel explains each chance (distance, cover, stack, movement) and gives the chance to hit at least one unit. Games under way may no longer be resumed.
- Assaults are shown: during the advance, an orange dot marks the units that can enter an enemy hex. The positions within their reach are in red, with the chance to win, on the hex and on a button. During movement, the game explains why you cannot enter yet.
- The spy: a civilian without a weapon whom only an enemy next door spots, and who observes for your mortars. A Resistance agent in the hedgerows of 1944, an undercover agent at the depots of Indochina and another at the canal of Vietnam. A game under way in one of these three battles can no longer be resumed.
- A “Hide” order (H key): during movement, snipers, commandos and rifle teams in cover can disappear instead of moving. The computer does not give this order yet.
- Between two battles of a campaign, a page sums things up: losses, veteran teams that go on, progress, and the briefing of the next battle. After a defeat, it offers to play again with the same teams. Each battle of a campaign opens on its mission.
- Once the enemy is eliminated, the battle is won but no longer closes: a button lets you take the remaining flags, as long as there are turns left.
- On Linux, the icon of the game shows in the applications menu and in the task bar.
- Each shot shows who fires at whom: a yellow frame around the shooter, a red one around the target. Mortar and artillery fire is drawn as a curve, direct fire as a straight line. A hidden enemy who fires is still not shown.
- High ground stops the view and direct fire even when the line runs along its edge. A game under way on a map with hills may no longer be resumed if one of its shots went that way.
- Flat counters turn too: their drawing looks at the enemy, to the left or to the right. Without an enemy in sight, the attacker looks right and the defender left. A vehicle follows its arrow. The figures and the emblem do not move.
- View in relief (B key, settings or `--relief`): soldiers, vehicles and aircraft in volume on their base, houses, huts, bridges and trees where the map shows them, hills, shadows and night. An occupied house loses its roof to show who is inside. The same clicks and the same rules; Alt and two fingers, Alt and the arrow keys or the middle button turn around it. The flat view is still the one at the start, and the one of the editors.
- The game in English: texts, rules, battles and units. The language is chosen in the settings or with `--langue`, and changes at once. Documents are in English by default; their French version ends with `_fr`.
- An outside AI can play the opponent: a model served by Ollama, to choose in the settings, or any program that answers at an address (`--ia`, `--modele`). It receives only what its side sees and chooses among the orders allowed. If it stops answering, the computer takes over. See `docs/API.md`.
- `lisiere-tool affronter` has an outside AI play a battle without a window; `lisiere-tool situation` shows what it receives.
- Three very large battles, to play on their own: “The breakout” (Normandy 1944, 5 × 3 km), “The great valley” (Vietnam, 4.5 × 3 km) and “The great charge” (Kuwait 1991, 6 × 4 km). Fifty-three battles in all.
- New counters: the 270 units are redrawn in colour, with the uniform and headgear of each army and a silhouette for each machine. `model`, `headgear` and `uniform`, in the data, set them.
- Document of the counters, `docs/COUNTERS.html`: each unit before and after, by era and by army, with its strong points, its weak points and how to use it.
- Booklet of the game as a PDF, made with bookai (`docs/livret`): rules, screen, first battle, terrains in pictures, battles and presentation of the troops.
- Maps up to 200 × 200 hexes (10 × 10 km), against 60 × 40 before in the editor, which also shows the size in kilometres. On very large ones, details are painted where you look, and the battle opens on your troops; Space shows the whole map.
- When the enemy fires at your troops, assaults or sends an aircraft, the view goes to the attack by itself, then comes back to where you were when it is your turn. Moving the map takes back control. An enemy who fires without being seen stays secret.
- Longer campaigns: five battles each, four in Kuwait and for “The gates”. Twenty-two battles and ten maps more, from May 1940 to the 2000s: fifty battles in all. The two American campaigns of Vietnam are now one.
- “Advice” button (C key): the best order that the computer finds at the hard level, without knowing more than you do, with the units already chosen, an arrow on the map and the tip that explains it.
- “Tips” page (I key): the best troops against each enemy in sight, and what each of yours is for.
- “Mission” button (O key): read again the briefing of the battle, what must be held and until when. “Show” shows an objective on the map.
- “My troops”: the unit chosen on the map is highlighted and brought into view, those in the same hex are circled in orange. A new order, “To play first”, puts at the top those that can still act.
- Campaigns in two steps: first the conflict, then its battles. They are played in order: a victory opens the next one.
- “New game” is now “Battles”: each battle is played on its own, in the order and on the side of your choice. They are sorted by date.
- “Indochina 1946-1954” extension: the Legion in green berets and the paratroopers in red berets, with post-war weapons, against the Viet Minh. Three battles and their campaign: a road, a post at night, a camp in a basin.
- Vietnam: two more campaigns, “The city and the canal” with the Americans (1968-1969) and “The road south” with the North Vietnamese (1972-1975), four battles in all.
- `beret`, in the description of a unit: the colour of the berets drawn on its counter instead of helmets.
- Eight campaigns, in the order of the conflicts: May 1940, Russian front, landing, Vietnam, Afghanistan in the 1980s, Kuwait, 2000s, then the gates between the eras. The menu also sorts the wars by date.
- Veterans: in a campaign, a team that keeps half of its men comes back at full strength in the next battle, with better morale and better fire. One yellow stripe marks it, two for the elite.
- Booby traps: hidden, they hit a single team, only once. Scouts and engineers spot them. “The valley of the clearings” has four, and the scenario editor offers them.
- Three more battles, the next steps of campaigns: “Holding the pass”, “The pursuit” and “A long day”.
- Arid country: `arid = true` in a map replaces grass with dry earth and tiled roofs with mud houses. A button of the map editor sets it. The maps of Afghanistan and Kuwait use it.
- “Kuwait 1991” extension: Americans (Abrams, Bradley, Apache, A-10) and French (AMX-10 RC, VAB, Milan, Gazelle) against Iraqis (T-72, T-55, BMP-1, ZSU-23-4). Eighteenth scenario, “Storm over the crossroads”, with an ally played by the computer.
- “Afghanistan 1979-1989” extension: Soviet army (AK-74, AGS-17, BMP-2, T-62, Mi-8, Mi-24, Su-25, Spetsnaz) against mujahideen, with their Stinger missiles against helicopters and aircraft. Sixteenth scenario, “The pass on the track”.
- The “2000s” extension has its button in the menu, an army of Afghan insurgents and its battle, “Raid before dawn”: the seventeenth scenario begins at night and ends in daylight.
- Night fighting: `night` in a scenario gives the number of night turns. You see only 3 hexes away, a shot gives away who fires, and the map darkens where nobody sees. Flares (`flares`, F key or button) light up an area. The scenario editor sets both.
- American army of the 2000s, for battles between eras: assault rifle with a sight, Minimi, M32 revolver grenade launcher, 12.7 mm McMillan rifle that reaches 1,200 m, Javelin missile, Humvee, Abrams tank, Black Hawk and Apache. Their night-vision goggles see 14 hexes away in the dark. Fifteenth scenario, “The gate, at night”.
- Weapons of the 1960s clearly stronger than those of 1944: assault rifles (fire 12 against 7), grenade launchers, tanks, armed helicopters, aircraft. “The gate” therefore sets a few well-armed Americans against a larger garrison.
- Fourteenth scenario, “The base in the night”: an American base attacked from three sides, with help at dawn.
- Extensions: another war fits in a `data/extensions/<name>/` folder, with the same files as the game. Its sides, units, terrains, maps and battles are added to those of the game without replacing anything. In the menu, a button for each war filters the battles, the campaigns and the scenario editor.
- “Between the eras”: armies of different wars can fight each other. The scenario editor offers the sides of every era, and the “Dimensional gate” terrain can be where reinforcements arrive. First battle, “The gate”: Americans of 1967 facing a German garrison of 1944.
- First extension, Vietnam: Americans, South Vietnamese, North Vietnamese and Viet Cong, 38 units, Skyraider and Phantom; jungle, rice paddies and thatched huts.
- Helicopters: they fly over everything, pick up and set down troops in clearings, and do not fear mortars. The computer uses them: it sets down, comes back for the others, then gets out of danger.
- Tunnels: a side goes from one hidden entrance to another. The enemy finds them by stopping on them or with his engineers, who destroy them.
- Napalm: no cover protects from it.
- In a scenario, `aboard = true` puts units in a vehicle of their hex, at the start or as reinforcements.
- Twelfth scenario, “The valley of the clearings”: a landing by helicopter on a 34 × 24 map.
- Anti-aircraft defence: a gun sometimes shoots down the enemy aircraft that strikes within its range. Each fires at only one aircraft per phase. The known risk is shown before the call, and an aircraft that is hit falls before the eyes of the player. One gun per army, an M16 half-track, and the warships.
- British army, 1942-1945: infantry, PIAT, 6, 17 and 25-pounder guns, Cromwell, Churchill, Sherman Firefly, carrier, commandos, landing craft and ships; Typhoon and Mosquito.
- Eleventh scenario, “The ridge of the guns”, on a 34 × 24 map.
- American landing craft for men and for tanks: they cross the water, beach on the sand and unload men or vehicles. In a scenario, a unit placed at sea is aboard the craft of its hex, reinforcements included.
- American counter-sniper.
- American warships: destroyer and cruiser stay offshore and fire very far, where a man sees the enemy.
- Bombers hit 2 or 3 hexes in a line, shown before the click; fighters strafe one. New aircraft: A-20 Havoc and Junkers 88.
- Aircraft fly over the map, and each strike shows its explosions and its losses. When two aircraft struck together, only the last impact was shown.
- Tenth scenario, “The beach with two exits”: a landing in five waves, supported by ships, fighters and bombers, on a 34 × 26 map.
- Loading: the map shows at once, a little blurred, then sharpens while you play. It is also painted three to four times faster.
- Editors: “Map” and “Scenario” tabs to go from one to the other without losing anything. What no longer has its place when the map changes is moved to the nearest spot, and the game says so. “Save” keeps both, each in its file.
- Editors: “Save” button, which confirms and says where to find the map or the scenario. Automatic saving remains.
- Buttons: an outline shows the one under the mouse, and a click leaves a mark that fades.
- Map editor, new panels: terrains as thumbnails, filtered by type (Europe, desert, mountain, sea, town; `landscapes` in `data/terrains.toml`), drawn heights, landscapes as pictures, sliders for the size and the content. The generated map follows each setting, unless you have drawn on it; shares that do not fit together shrink, instead of a refusal.
- Scenario editor: list of arrivals, with the turn of each group of units to set.
- Scenario editor, in the menu or with `cargo run -- --composer village`. On a map of the game or of the player, you set the sides, the units, the reinforcements, the obstacles, the aircraft, the objectives and the length; what is impossible is refused with the reason, and the editor lists what is missing before playing. The scenarios of the player are played, saved and resumed like the others. A map used by a scenario cannot be deleted.
- An objective placed in water is now reported as a mistake.
- Map editor, in the menu or with `cargo run -- --editer nouvelle`. You draw terrains and heights with the mouse, generate a whole map, or redo only the chosen hexes, with joins at the edges. Undo: button or Cmd + Z (Ctrl + Z on Linux), 50 changes at most. Each change is saved at once in the folder of the player, next to the games; the maps of the game are never changed, a copy is made. Generating a map after drawing opens a new file: the drawing is kept.
- Heights: each hex can have a height from 0 to 3 (`heights` in the map files, optional). From above, you see over a wood or a house that is lower; a crest hides what is behind. Climbing costs more, firing downwards gives 10% more fire, and a vehicle does not climb 2 levels at once. The map shows slopes and contour lines. The plateau and the wire line now have hills; the other maps stay flat.
- Map generator: hills, share of your choice with `--collines`.
- Joining: the group fires better, 10% more fire for each team added.
- Platoon leader: units on foot and guns in his hex have 15% more fire, 1 more point of morale and 1 more movement point, and are not broken before they have lost half of their men. The computer keeps its leaders with their men.
- Rules written in `docs/RULES.md`, and shown by the game: in the menu, in the help, and with a button on the chosen unit, which shows only what is about it.
- Ranging in: a mortar or a gun that does not move gains 25% power with each shot at the same hex or one next to it, up to 75%. Moving or aiming elsewhere cancels it. The panel shows the hex ranged in on. Games saved with version 0.0.1 cannot be resumed.

## 0.0.1 (2026-12-29)

- First numbered version. `scripts/installer.sh` installs the game, with its icon: Lisière.app on Mac, an entry in the menu on Linux. The version number is shown in the menu.
- Works: during movement, engineers who have neither moved nor fired lay wire or mines, dig an entrenchment (cover 2), build a bridge in three turns of work or repair one in two. They can also blow up a bridge (70%): whoever is on it falls with it. Each work, each turn of work and each explosion takes a charge (`charges` in `data/units.toml`). A bridge that is an objective cannot be destroyed.
- Commandos, in the German, American, Soviet and Italian armies: they hide on every terrain, less well in the open (`open`), and their charges destroy bridges, obstacles, vehicles and guns next to them. The explosion gives them away. The French raiders have the same abilities.
- Scenario “The river crossing”, autumn 1943, on a 30 × 20 map: `cargo run -- crossing`. The computer builds, destroys and repairs too.
- Transport: trucks and half-tracks take aboard up to two units on foot or guns of their hex (E key or button), drive, then unload them. One trip only per turn and per unit. A destroyed vehicle costs its passengers men. A truck has neither weapon nor armour: one bullet is enough.
- Engineers: a scenario can place wire and mines (`works`). Wire slows down and stops the advance on foot; enemy mines are hidden and go off when someone enters. Engineers, new in the five armies, spot the mines next to them and clear mines and wire.
- Scenario “The wire line”, autumn 1944, on a 32 × 20 map: `cargo run -- line`. The computer uses trucks and engineers.
- Games saved with an earlier version cannot be resumed: the rules have changed.
- Air support: during its fire, a side asks for an aircraft on a hex that its men see (V key or button). It strikes after movement, before the assault, may drift by one hex and spares nobody. The scenario sets the aircraft available and their turn (`air`), and `data/aircraft.toml` describes the aircraft. The computer uses it too.
- Soviet army (T-34, KV-1, T-70, anti-tank rifle, 76 mm gun) and Italian army (bersaglieri, M14/41, L3 tankette, self-propelled 75 mm gun).
- Three scenarios with reinforcements and aircraft: “Two villages in the steppe” (Russian front, 1943), “The suburb” (street fighting, 1942) and “The desert well” (1942).
- Home page, with a picture painted by the program: new game (scenario and side of your choice), campaigns, saved games, settings, help. `cargo run` now opens this menu; `cargo run -- farm` opens “The farm at the edge of the wood” straight away.
- Saved games: F5 or the menu (F10) during the battle. The game under way is kept by itself after each order and can be resumed at the start, or with `--reprendre`. The last three games replaced by another one stay in the list.
- First campaign, “May 1940”: three battles, each victory opens the next one. Losses do not carry over from one to the next.
- American army from 1942 to 1945: infantry, bazooka, mortar, 57 mm gun, Sherman, Stuart, M10 tank destroyer and M8 armoured car.
- German army from 1942 to 1945: grenadiers, MG 42, Panzerfaust, Panzerschreck, 75 mm gun, long-barrelled Panzer IV, Panther and Tiger.
- Fourth scenario, “The bridge intact”, summer 1944, on a 30 × 20 map, with reinforcements on both sides: `cargo run -- bridge`.
- The computer goes round the tanks that it can only pierce from the side, and stakes everything on an objective in the last two turns.
- Reinforcements: a scenario can bring in units on a given turn (`turn` in its file). The window announces them, and “My troops” says when and where yours arrive. The computer does not know those of the enemy. A side that expects some is not beaten.
- “Tanks on the plateau”: a second German echelon and French help arrive during the game.
- Map generator, on the command line: plain, forest, river, coast, mountain, desert or town, size and shares of your choice. It also redoes only a part of a map, extending roads and rivers.
- New terrains: deep water, bridge, ford, rocks and sand. The computer goes round what blocks the way.
- `--carte` shows a map alone.
- Armour, on both sides: tanks and armoured cars. Front and side armour, piercing strength of weapons, facing of the vehicle (R key or buttons), woods and houses forbidden, roads faster. Infantry can only destroy them in close combat.
- Third scenario, “Tanks on the plateau”, on a 34 × 22 map: the player defends.
- Sounds, all worked out by the program: shots according to the weapon, explosions, steps, rally, losses, start of a turn, victory and defeat. Volume in the settings, M key or `--muet` to turn it off.
- Second scenario, “The crossroads village”, on a 26 × 20 map: `cargo run -- village`.
- Heavy support: mortar (fires over obstacles if a unit sees the target), infantry gun, anti-tank gun (cover protects half as much). These weapons do not fire in a turn when they have moved.
- Platoon leader: 30 more points to rally in his hex and the next hexes.
- Counter-sniper with a heavy rifle: 18 hexes, one bullet per turn, cover protects half as much, but he almost always gives himself away by firing.
- The list of troops shows the counter and a gauge of men for each unit, and it scrolls. A click chooses the unit and brings the map to it.
- The computer works faster, and the hard level thinks on four cores.
- Joining: during movement, 2 or 3 infantry teams of the same hex can form a single counter. The group acts as one and has one more point of morale, but it receives all the fire of a shot and breaks as a whole. It can be split.
- Retreat: broken units fall back to cover or out of sight. In the open in front of the enemy, they rally half as well.
- Rally played by hand: at the start of the turn, a click tries to rally a broken unit, with the chance shown. A steady comrade in the same hex adds 20 points. Ending the phase tries it for the others.
- Hidden units bear the word “hidden” on the map, in the list of troops and in the panel.
- Close combat: the side that is hit may give up and flee to the next hex, broken, more often if it is outnumbered. With no way out, it is captured.
- “The farm at the edge of the wood”: one more French rifle team, to keep the balance.
- Banner above the map: who plays, the turn and all the phases, the current one lit.
- Panel on the right arranged in cards: to do, selection, hex under the mouse, what has just happened.
- List of troops, to open on the left (button or T key): strength, position and what each unit can still do. A click chooses it.
- Settings (F2) and help (F1) in a separate window. The level of the computer is set there.
- Snipers: range of 12 hexes (600 m, at 50 m per hex).
- Three levels for the computer: easy, normal, hard (`--niveau`, or the settings). The hard one imagines what comes next before each order.
- `lisiere-tool simuler` sets the levels against each other (`--attaque`, `--defense`) and plays several games at once (`--taches`).
- Computer opponent: it fires, moves, defends or takes the objectives, without knowing the hidden units.
- Advance, assault and close combat; the attack wins if it holds every objective at the end.
- `lisiere-tool simuler`: the computer plays against itself to judge the balance of a scenario.
- Snipers and concealment: hidden units, spotted by chance, by firing or from close by; ambushes during movement.
- Assault, rifle and support teams, infantry and raiders: shots cost men, and fire drops with them.
- Fire: line of sight, range, cover, chances to hit shown before firing. A stack adds up its fire and shares what it receives according to the weapon (`data/fire.toml`). Broken units, losses and rally.
- Machine guns, one per side.
- Moving units with the mouse, alone or as a stack: outline of the area within reach, way and cost under the mouse, units still available marked, terrain costs points.
- Map painted by the program, seen from the air: woods tree by tree, roofs, wheat, tracks. Cardboard counters with silhouettes of soldiers.
- Stacks of units: 3 at most per hex.
- Window: drawn map, counters, objectives, information panel, zoom and moving around. `--capture` saves a picture.
- From 2 to 4 sides grouped in teams; each enemy plays its defensive fire.
- Files of the game in `data/`: nations, terrains, units, a map and a scenario; `lisiere-tool verifier` checks them and explains each mistake.
- The game is called Lisière, under the GPL-3.0-or-later licence.
- Three packages: rules, tool without a window, Bevy window.
- Hex board: neighbours and distances.
- Sequence of play: eight phases, turn number.
- Project created from the `modeles-projets` 1.1.0 template.
