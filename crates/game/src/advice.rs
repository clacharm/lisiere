//! Advice for the player: the order that the computer would give in the same place. It only knows
//! what the player sees. It thinks as hard as the best computer, aside: the window stays alive.

use std::thread::{self, JoinHandle};

use bevy::prelude::*;
use lisiere_rules::battle::{Battle, Order};
use lisiere_rules::computer::Level;
use lisiere_rules::data::GameData;
use lisiere_rules::hex::Hex;
use lisiere_rules::map::parse_position;
use lisiere_rules::turn::Phase;

use crate::landscape::height;
use crate::lang::Say;
use crate::layout::centre;
use crate::play::{Selection, THINKING, player_acts};
use crate::ui::Opened;
use crate::view::{Goal, Pointed};
use crate::{Game, texts, tips};

/// What to do next, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Advice {
    pub text: String,
    /// What makes it a good idea.
    pub why: Option<&'static str>,
    pub from: Option<Hex>,
    pub to: Option<Hex>,
    /// The orders given before: it is out of date after another one.
    orders: usize,
}

/// The advice on its way.
#[derive(Debug, Default, Resource)]
pub struct Adviser {
    pub asked: bool,
    /// The battle and the orders given when it was asked, then the thought.
    thought: Option<((u32, usize), JoinHandle<Order>)>,
}

impl Adviser {
    /// An adviser with something to do as soon as the window opens, or not.
    pub fn asking(asked: bool) -> Self {
        Self { asked, ..default() }
    }
}

/// The last advice, as long as nothing has been done since.
pub fn current(game: &Game) -> Option<&Advice> {
    let advice = game.advice.as_ref()?;
    (advice.orders == game.battle.orders.len()).then_some(advice)
}

/// Begins to think when the player asks, then gives the answer if it is still of use.
pub fn serve(
    keys: Res<ButtonInput<KeyCode>>,
    opened: Res<Opened>,
    mut game: ResMut<Game>,
    (mut selection, mut pointed): (ResMut<Selection>, ResMut<Pointed>),
    mut adviser: ResMut<Adviser>,
) {
    let key = keys.just_pressed(KeyCode::KeyC) && opened.page.is_none() && game.editing.is_none();
    let asked = std::mem::take(&mut adviser.asked) || key;
    let now = (game.number, game.battle.orders.len());
    if asked && adviser.thought.is_none() && game.playing && player_acts(&game) && !game.battle.is_over() {
        let (battle, data) = (game.battle.clone(), game.data.clone());
        let thought = thread::spawn(move || best(&battle, &data));
        adviser.thought = Some((now, thought));
        game.advice = Some(Advice {
            text: texts::THINKING.say().into(),
            why: None,
            from: None,
            to: None,
            orders: now.1,
        });
    }
    if adviser
        .thought
        .as_ref()
        .is_some_and(|(_, thought)| thought.is_finished())
        && let Some((then, thought)) = adviser.thought.take()
        && let Ok(order) = thought.join()
        && then == now
    {
        tell(&mut game, &mut selection, &mut pointed, &order);
    }
}

/// The best order that can be found.
fn best(battle: &Battle, data: &GameData) -> Order {
    let mut broken = (0..battle.units.len()).filter(|unit| {
        battle.units[*unit].side == battle.clock.acting && battle.rally_chance(data, *unit).is_ok()
    });
    match broken.next() {
        Some(unit) if battle.clock.phase == Phase::Rally => Order::Rally { unit },
        _ => battle.decide_with(data, Level::Hard, THINKING),
    }
}

/// Tells an order, and gets the units ready: a click on the place is enough.
fn tell(game: &mut Game, selection: &mut Selection, pointed: &mut Pointed, order: &Order) {
    let (units, to) = match order {
        Order::Move { units, to } => (units.clone(), Some(*to)),
        Order::Fire { units, at } => (units.clone(), Some(*at)),
        Order::Board { units, .. } | Order::Join { units } | Order::Hide { units } => (units.clone(), None),
        Order::Clear { unit, at } | Order::Work { unit, at, .. } => (game.battle.group(*unit), Some(*at)),
        Order::Rally { unit }
        | Order::Turn { unit, .. }
        | Order::Split { unit }
        | Order::Sink { unit, .. }
        | Order::Raise { unit, .. }
        | Order::Alight { carrier: unit } => (game.battle.group(*unit), None),
        Order::Strike { at, .. } | Order::Flare { at } => (Vec::new(), Some(*at)),
        Order::EndPhase | Order::Pursue => (Vec::new(), None),
    };
    let from = units.first().map(|unit| game.battle.units[*unit].hex);
    if units.is_empty() {
        *selection = Selection::default();
    } else {
        selection.choose(game, units.clone(), units);
    }
    let text = texts::advice(game, selection, order, goal(game, from, to));
    // Both ends in sight.
    if let Some((one, other)) = from.or(to).zip(to.or(from)) {
        pointed.focus = Some(Goal::Between(one, other));
    }
    game.advice = Some(Advice {
        text,
        why: tips::why(game, selection, order),
        from,
        to,
        orders: game.battle.orders.len(),
    });
}

/// The objective that a move brings nearer, and whether it reaches it.
fn goal(game: &Game, from: Option<Hex>, to: Option<Hex>) -> Option<(&str, bool)> {
    let (from, to) = (from?, to?);
    let own = Some(game.battle.teams[game.viewer]);
    let goals = game.scenario.objectives.iter().filter_map(|goal| {
        let at = parse_position(&goal.at)?;
        let free = !game.battle.objectives.contains(&(at, own));
        (free && to.distance(at) < from.distance(at)).then_some((to.distance(at), goal.name.say()))
    });
    let (left, name) = goals.min_by_key(|(left, _)| *left)?;
    Some((name, left == 0))
}

/// Draws the way from the units to the place advised.
pub fn draw(game: Res<Game>, mut gizmos: Gizmos) {
    let Some(to) = current(&game).and_then(|advice| advice.to) else {
        return;
    };
    let color = Color::srgb_u8(0x3a, 0x8f, 0xe0);
    let above = |at: Vec2| at.extend(height(game.map(), at) + 5.0);
    for size in [30.0, 32.0, 34.0] {
        gizmos.circle(Isometry3d::from_translation(above(centre(to))), size, color);
    }
    let from = current(&game).and_then(|advice| advice.from);
    if let Some(from) = from.filter(|from| *from != to) {
        let (start, end) = (centre(from), centre(to));
        let end = end - (end - start).normalize_or_zero() * 34.0;
        for shift in [-1.0, 0.0, 1.0] {
            let shift = (end - start).perp().normalize_or_zero() * shift;
            gizmos
                .arrow(above(start + shift), above(end + shift), color)
                .with_tip_length(16.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn advice_can_be_followed_to_the_end_of_a_battle() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let battle = Battle::new(&data, &scenario, 3);
        let mut game = Game::new(data, scenario, battle);
        let (mut selection, mut pointed) = (Selection::default(), Pointed::default());
        let mut places = 0;
        while !game.battle.is_over() {
            if player_acts(&game) {
                let order = game.battle.decide(&game.data, Level::Normal);
                tell(&mut game, &mut selection, &mut pointed, &order);
                let advice = current(&game).expect("advice").clone();
                assert!(!advice.text.is_empty());
                if let (Phase::Movement, Some(to)) = (game.battle.clock.phase, advice.to) {
                    assert!(selection.reach.cost(to).is_some(), "ready to go");
                    places += 1;
                }
            }
            let Game { data, battle, .. } = &mut game;
            let order = battle.decide(data, Level::Normal);
            battle.apply(data, order).expect("a legal order");
            assert_eq!(current(&game), None, "out of date");
        }
        assert!(places > 0);
    }

    #[test]
    fn a_player_who_asks_gets_an_answer_and_can_go_on_meanwhile() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let data = GameData::load(&folder).expect("data folder");
        let scenario = data.scenarios["farm"].clone();
        let mut battle = Battle::new(&data, &scenario, 3);
        while battle.clock.phase != Phase::Movement {
            battle.apply(&data, Order::EndPhase).expect("next phase");
        }
        let mut app = App::new();
        app.insert_resource(Game::new(data, scenario, battle))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Opened>()
            .init_resource::<Selection>()
            .init_resource::<Pointed>()
            .init_resource::<Adviser>()
            .add_systems(Update, serve);
        let ask = |app: &mut App| {
            app.world_mut().resource_mut::<Adviser>().asked = true;
            app.update();
        };
        let wait = |app: &mut App| {
            while app.world().resource::<Adviser>().thought.is_some() {
                thread::sleep(std::time::Duration::from_millis(5));
                app.update();
            }
        };
        ask(&mut app);
        let text = |app: &App| current(app.world().resource::<Game>()).map(|advice| advice.text.clone());
        assert!(text(&app).is_some());
        wait(&mut app);
        assert!(text(&app).is_some_and(|text| text != texts::THINKING.say()));
        // Too late: the phase is over.
        ask(&mut app);
        let mut game = app.world_mut().resource_mut::<Game>();
        let Game { data, battle, .. } = &mut *game;
        battle.apply(data, Order::EndPhase).expect("next phase");
        wait(&mut app);
        assert_eq!(text(&app), None);
    }
}
