# The rules of Lisière

The game shows this file: the menu and the help show all of it, and the “Rules” button of a unit shows only the parts about that unit. The last part, for those who tune the game, lists every value to adjust. The French text is in [RULES_fr.md](RULES_fr.md): both files have the same parts, in the same order.

## The aim
<!-- pour : général -->

The attacker wins if he holds every objective at the end of the last turn. Otherwise, the defender wins. A side without any unit, neither on the map nor as a reinforcement, has lost: the battle stops, but the player who has won can go on to take the remaining flags, until the last flag or the last turn. The victory is kept.

You hold an objective as soon as you are alone on it, and you keep it when you leave, until the enemy goes through it.

## The scale
<!-- pour : général -->

A hex is about 50 m wide. A counter is a team or a weapon. There are 3 units at most per hex.

## The turn
<!-- pour : général -->

Each side plays in turn, in eight phases:

- **Rally**: broken units try to recover.
- **Fire**: firing here prevents moving afterwards.
- **Movement**: move, board, unload, build, destroy.
- **Defensive fire**: the enemy fires.
- **Advancing fire**: those who have not fired yet do so, at half strength if they have moved.
- **Retreat**: broken units fall back.
- **Advance**: each unit may advance one hex, even into the enemy: that is an assault.
- **Close combat**: wherever both sides share a hex.

## Mortars and guns
<!-- pour : lourde -->

This weapon does not fire in a turn when it has moved.

If it stays in place, it ranges in: each shot at the same hex or the next one adds 25% of power to the following shot, up to 75%. Moving or aiming elsewhere loses the ranging.

## Firing over obstacles
<!-- pour : indirecte -->

The mortar fires without seeing the target, if a unit of its side sees it. It does not fire too close: 3 hexes at least.

## Sniper
<!-- pour : précise -->

He fires alone, at a single unit of the stack: the one that has just fired, otherwise the one on top. Cover no longer protects a unit that has just fired.

## Hiding
<!-- pour : discrète -->

The enemy does not see this unit until he has spotted it. It may be spotted in each turn when the enemy has a view of it, and each time it fires. An enemy unit in the next hex always spots it.

A sniper only hides in cover. Commandos and raiders also hide in the open, but less well.

**Hiding on order** (H key): during movement, a discreet unit or a rifle team in cover, which has neither moved nor fired, can hide instead of moving. If no enemy sees it, it disappears for sure. Otherwise it has the chance shown, and none with an enemy in the next hex. As long as it neither moves nor fires, it is twice as hard to spot.

## Spy
<!-- pour : espion -->

He passes for a civilian: only an enemy in the next hex spots him, even in the open. He is inconspicuous again in the next turn if he moves away.

He does not fire and takes no objective, but what he sees, your mortars and artillery can aim at.

## Leader
<!-- pour : chef, pied -->

As long as he is steady, foot units and guns in his hex are better led:

- **Fire**: 15% more power.
- **Morale**: 1 more point.
- **Movement**: 1 more point, if he is with them at the start of movement.
- **Steadiness**: a unit cannot be broken as long as it has lost less than half of its men. The only exception: bailing out of a destroyed vehicle. In close combat, the side does not give way as long as one of its units is in that case.

He also adds 30 points to the chance to rally, in his hex and the next ones. He can do nothing for vehicles or for another leader.

## Vehicles
<!-- pour : véhicule -->

A vehicle enters neither woods, nor houses, nor rocks. The road is its fastest terrain.

The yellow arrow shows its front. Turning costs one movement point per sixth of a turn.

Armour is thicker at the front than on the side. A weapon pierces armour equal to its piercing strength half the time, with 20 points of chance more or less per step of difference, and never more than 95%. Against armour 0, such as a truck, any bullet pierces. A weapon that does not pierce can do nothing, except in close combat.

## Other worlds
<!-- pour : général -->

On the Moon, on Mars and further away, and aboard ships, the rules stay the same. A few terrains are not crossed like the others:

- **Lava and crevasses**: only units that fly pass over them, and they may stop there. The view is clear.
- **Bulkheads of a ship**: nobody goes through, and neither does fire nor sight. You have to use the door.
- **Doors**: they cost 2 points to enter, on foot or with a vehicle. They block sight: you only see beyond once you are inside.
- **The void around a ship**: nobody goes there.

No obstacle can be laid on these hexes, except in a door. Crystals, giant mushrooms, towers of the Swarm and domes stop sight and vehicles, like a wood or a house.

## Transport
<!-- pour : transport -->

A truck or a half-track carries 2 foot units or guns at most. During movement, in the same hex: they board, it drives, they unload. A unit makes only one trip per turn.

If the vehicle is destroyed, its passengers lose men, and a towed gun is lost half the time.

## Landing craft
<!-- pour : barge -->

A landing craft only goes on deep water. It beaches on sand, stops there, and its passengers unload in its hex (E key). Empty, it goes back out to sea to make room. In open water, nobody unloads.

The landing craft carries 2 foot units or guns; the tank landing craft, 2 units or vehicles. A unit that the scenario places at sea is already aboard the landing craft of its hex.

If a landing craft sinks, its passengers lose men and reach the beach next to it. Far from the shore, all are lost, and a vehicle aboard always sinks with it.

## Creatures with claws
<!-- pour : griffes -->

They never fire. Their fire only counts in close combat: they run, stop next to the enemy, then throw themselves on them during the advance.

Otherwise most of them follow the rules of foot units. Hit them from afar, before they arrive: each creature lost is that much less strength at contact.

The shell of those on foot stops part of the fire, from 20% for runners to 70% for burrowers, unless the weapon can pierce armour: rocket launcher, gun, heavy rifle. It is of no use in close combat.

## Flying creatures
<!-- pour : volante -->

A flying creature passes over everything, even enemies, for 1 point per hex. It can throw itself on any hex next to it, a wood or a house included, but it never holds an objective.

No cover protects it and a bullet is enough to pierce it. Mortars can do nothing against it.

## Colossus and matriarch
<!-- pour : colosse -->

They follow the rules of vehicles: their shell is armour, thinner on the sides, and they do not enter where a tank cannot go. Rifles do nothing to them.

There is only one per counter: its strength counts the wounds it can still take. A hit that pierces makes one. Each wound also takes away part of its force.

The matriarch helps her own to rally, like a leader.

## Swimmers and Zodiacs
<!-- pour : nageur -->

Commandos cross deep water by swimming, for 3 points per hex. In the water, they do not fire, but they are hard to see: 15% per turn, half of that if they hide (H key). They dive and climb back on any bank.

The Zodiac carries 2 teams and runs aground on any bank where men can walk. Swimmers can leave it anywhere, even in open water.

Commandos in the water, in the hex of an empty Zodiac, can hide it under the water (G key). Nobody sees it any more, but an enemy boat that sails over it finds it. Later, they come back to the same hex and blow it up again with their bottles of air, for 1 point: they get aboard, and it leaves in the same turn.

The ETRACO is faster and carries a heavy machine gun, but it cannot be hidden, and only lands on a beach.

## Helicopters
<!-- pour : hélicoptère -->

A helicopter flies over everything, even enemies, for 1 point per hex, whatever the slopes, the wire and the mines. It never holds an objective. The shuttle of the Earth coalition follows the same rules.

It only picks up and drops its passengers in a clearing: a hex where a vehicle could go. It carries 2 foot units or guns.

No cover protects it, even above the jungle, but mortars can do nothing against it. A bullet is enough to pierce a transport helicopter; the gunship only fears heavy machine guns and rockets. If it goes down, its passengers lose men.

## Ships
<!-- pour : navire -->

A warship stays on deep water. Its guns reach very far, over obstacles, at a hex that one of its side sees. Like heavy weapons, it does not fire in a turn when it has moved.

## Flamethrowers
<!-- pour : flammes -->

No cover stops the flames: a house, a wood or a dug shelter does not protect at all. It aims at the hex next door, never further, except the one of the Earth coalition, which reaches 2 hexes. It can burn a light vehicle.

The team has two devices and is soon noticed. Bring it up under cover, while the others fire, against a position that nothing else dislodges.

## Engineers
<!-- pour : sapeur -->

They spot the mines of the next hexes. During movement, if they have neither moved nor fired, they work in their hex or the next one:

- **Clear** wire or mines: 70% success, without spending a charge.
- **Lay** wire or mines, or dig an entrenchment (cover 2): one charge.
- **Build a bridge**: 3 turns of work; repair one: 2. One charge per turn.

## Explosive charges
<!-- pour : charges -->

During movement, without having moved or fired, in its hex or the next one, a charge is used to:

- **Blow up a bridge**: 70% success, and those who are on it fall with it. A bridge that is an objective cannot be destroyed.
- **Sabotage** an enemy vehicle or gun: 70% success, 2 pieces destroyed at most.
- **Clear** an obstacle, for those who are not engineers.

Blowing up a bridge or sabotaging gives the unit away.

## Firing
<!-- pour : tous -->

Chance to hit = fire ÷ (fire + morale of the target + 2 × its cover). The fires of a stack add up.

Fire goes down with the men lost, and with distance: half at maximum range. At the next hex, point-blank, it goes up by 50%. A stack fired at shares the bullets between its units, but each one takes the full fire of a shell. Against the fire of an anti-tank gun or a heavy rifle, cover counts half as much.

A hit costs at most 1 man per 2 points of fire, at random.

## Ambush and first shot
<!-- pour : tous -->

- **Ambush**: a unit that the enemy does not see has its fire doubled at 3 hexes or less.
- **First shot of a hidden sniper**: fire tripled, at any distance within range, losing nothing with distance. He only fires when he is sure. His next shots are normal.

Surprise works only once per position: after a shot, the unit must change hex, without being seen, to surprise again. It does not add to point-blank fire, and is of no use to mortars and guns that fire over obstacles.

When you aim at a target, the panel says what helps or hinders the shot.

## Heights
<!-- pour : tous -->

A hex has a height from 0 to 3; a level is about 10 m. The height is written in the panel when the mouse is over the hex.

- **Seeing**: from above, you see over a lower wood or house, except just behind it. A ridge hides what is behind it, and the edge of a plateau hides what is at its foot from those who stay back. Direct fire (rifle, machine gun, tank) never goes through high ground, even along its edge; only mortars and artillery fire over it, if a comrade sees the target.
- **Firing**: 10% more fire at a lower hex.
- **Climbing**: 1 more movement point per level on foot, 2 in a vehicle. Going down costs nothing.
- **Steep slope**: a vehicle can neither climb nor go down 2 levels at once.

## Morale and rally
<!-- pour : tous -->

A unit that is hit holds with a 10% chance per point of morale. Otherwise it is broken: it no longer fires and can only retreat.

At the start of its turn, it has one try to rally: 10% per point of morale, halved in the open under the eyes of the enemy, plus 20 points with a steady comrade in the hex, and 30 with a leader in the hex or next to it. Never more than 95%.

## Joining
<!-- pour : équipe -->

During movement, 2 or 3 infantry teams in the same hex may form a single counter. Its fire grows by 10% per team added: 10% with two, 20% with three. It has one more point of morale and moves at the pace of the slowest, but it takes all the fire of a shot and breaks as a whole.

## Assault and close combat
<!-- pour : tous -->

A hex held by the enemy can only be entered during the **advance**. Almost every unit can do it, even after moving or firing in the turn, if:

- it is in the next hex and is not broken;
- no more than 3 units of its side enter;
- the terrain and the slope allow it: no vehicle in a wood or a house;
- the hex has no wire, for those on foot.

A civilian does not assault. An orange dot marks the units that can. Choose one: the positions within its reach are in red, with its chance to win from what you see. Enter with several: their strengths add up. The fight takes place at the end of the advance.

The defender strikes first, then the attacker, until only one is left. Each side has a 60% chance to hit per assault, and costs at most 1 man per 3 points of fire.

The side that is hit may give way and flee to a next hex, more often if it is outnumbered. With no way out, it is captured. An armoured vehicle withstands part of the blows, according to its side armour.

## Wire and mines
<!-- pour : pied, véhicule -->

Wire costs 3 more points on foot, 1 in a vehicle, and stops the advance on foot. Enemy mines are hidden: they go off when you enter the hex, and stay dangerous afterwards. Crossing known mines costs 3 more points.

## Traps
<!-- pour : pied -->

An enemy trap is hidden and only hits men on foot: a single team, a single time, 3 men at most. The team stops there. Engineers and scouts spot the traps of the next hexes; a spotted trap no longer goes off, but going round it costs 3 more points on foot. Engineers can remove it.

## Tunnels
<!-- pour : pied -->

The entrance of a tunnel is hidden from the enemy, except when he stops on it or when his engineers go next to it. A foot unit of its side comes out of another entrance, 10 hexes away at most, for 3 points. It hides again if the place allows it.

Engineers, or an explosive charge, destroy a known entrance: 70% success.

## Air support
<!-- pour : général -->

Some scenarios give aircraft. You call one during your fire, on a hex your men can see. It strikes after movement, may drift by one hex, and spares nobody, friends included.

A fighter strafes 1 hex. A bomber hits 2 or 3 in a line, going away from the nearest friend: they are shown in red before you click. No cover protects from napalm.

An orbital strike hits 1 hex and is called in the same way. Nothing can shoot it down, and no cover protects from it.

## Anti-aircraft defence
<!-- pour : antiaérienne -->

An anti-aircraft gun fires at the enemy aircraft that strikes within its range. If it shoots it down, the aircraft does not strike. The known risk is shown before you call the aircraft.

Each gun fires at only one aircraft per phase: several aircraft together are more likely to get through. Broken, or aboard a vehicle, it does not fire. When it fires, it is spotted.

## Night
<!-- pour : général -->

Some battles begin at night. You then see only 3 hexes away, and enemy infantry stays invisible beyond. Engines can be heard: vehicles always stay spotted.

- **Firing gives you away**: the hex of a unit that has just fired is seen from afar, as in daylight.
- **Flare**: during your fire or defensive fire, 12 hexes at most from a steady unit. It lights its hex and everything within 2 hexes, until the end of the next player turn. It also lights your men if they are under it.
- **Night-vision goggles**: modern armies see 14 hexes away in the dark, and the others do not see them.
- **Dawn**: from a set turn on, you can see far again.

## Night-vision goggles
<!-- pour : nocturne -->

At night, the unit sees and fires up to 14 hexes away, where the others only see 3. Those in its hex benefit from it. But its fire gives it away, like everybody else.

## Veterans of a campaign
<!-- pour : général -->

In a campaign, a team that ends a won battle with at least half of its men becomes veteran. It comes back at full strength in the next battle if that battle uses the same type of unit, in the place of a recruit; otherwise, it waits for another battle.

A yellow stripe on the counter marks veterans, two stripes the elite. Each stripe gives 1 more morale and 10% more fire. A team that is lost, or reduced to less than half, is replaced by recruits. Replaying a won battle replaces its veterans.

## Reinforcements
<!-- pour : général -->

Units may arrive during the game, at a set turn. If their hex is taken, they arrive 3 hexes away at most, or wait for the next turn.

## Values to tune
<!-- pour : réglage -->

To change an option, just say which one. The values of the code are in `crates/rules/src`, those of the units in `data/`.

| Rule | Present value | Where |
|---|---|---|
| Units per hex | 3 | `battle.rs`, `STACK_LIMIT` |
| Weight of cover in fire | 2 × the cover | `fire.rs`, `COVER_WEIGHT` |
| Losses per hit | 1 man per 2 points of fire | `fire.rs`, `FIRE_PER_LOSS` |
| Ranging, per shot | +25% | `fire.rs`, `CORRECTION` |
| Ranging, at most | +75% | `fire.rs`, `RANGED` |
| Rally: comrade | +20 points | `fire.rs`, `COMRADE` |
| Rally: leader | +30 points | `fire.rs`, `LEADER` |
| Joining: fire, per team added | +10% | `fire.rs`, `JOINED_FIRE` |
| Firing downwards | +10% | `fire.rs`, `HIGH_FIRE` |
| Point-blank fire | +50% | `fire.rs`, `POINT_BLANK` |
| Ambush | +100%, at 3 hexes | `fire.rs`, `AMBUSH`, `AMBUSH_RANGE` |
| First shot of a hidden sniper | +200% | `fire.rs`, `FIRST_SHOT` |
| Climbing, per level | +1 point on foot, +2 in a vehicle | `map.rs`, `CLIMB` |
| Sight at night | 3 hexes | `night.rs`, `NIGHT_SIGHT` |
| Sight with night-vision goggles | 14 hexes | `night.rs`, `NIGHT_VISION` |
| Light of a flare | 2 hexes around | `night.rs`, `FLARE_LIGHT` |
| Greatest height | 3 | `map.rs`, `HIGHEST` |
| Height of a wood, a house, rocks | 1 level | `map.rs`, `top` |
| Leader: fire | +15% | `fire.rs`, `LED_FIRE` |
| Leader: morale | +1 | `battle.rs`, `LED_MORALE` |
| Leader: movement | +1 | `battle.rs`, `LED_MOVEMENT` |
| Leader: no breaking | before 50% losses | `battle.rs`, `is_firm` |
| Close combat: hitting | 60% | `assault.rs`, `STRIKE` |
| Towed gun lost with its vehicle | 50% | `transport.rs`, `GUN_LOST` |
| Clearing an obstacle | 70% | `engineers.rs`, `CLEARING` |
| Wire on foot, known mines | +3 points | `engineers.rs`, `SLOW` |
| Wire in a vehicle | +1 point | `engineers.rs`, `CRUSHED` |
| Cover of an entrenchment | 2 | `engineers.rs`, `SHELTER` |
| Veterans: fire, per stripe | +10% | `veterans.rs`, `VETERAN_FIRE` |
| Veterans: stripes at most | 2 | `veterans.rs`, `ELITE` |
| Power of a trap | 10 | `engineers.rs`, `TRAP_FIRE` |
| Trap: losses at most | 3 men | `engineers.rs`, `TRAP_WORST` |
| Power of mines | 8 | `engineers.rs`, `MINES_FIRE` |
| Explosive: success | 70% | `building.rs`, `CHARGE` |
| Sabotage: pieces destroyed at most | 2 | `building.rs`, `SABOTAGE` |
| Building a bridge | 3 turns | `building.rs`, `BRIDGE` |
| Repairing a bridge | 2 turns | `building.rs`, `REPAIR` |
| Reinforcements: distance of arrival | 3 hexes | `battle.rs`, `ENTRY` |
| Sharing of fire in a stack | according to the weapon | `data/fire.toml` |
| Men, fire, range, morale, charges… | according to the unit | `data/units.toml` |
| Cover and cost of terrains | according to the terrain | `data/terrains.toml` |
| Aircraft | according to the aircraft | `data/aircraft.toml` |
