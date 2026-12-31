//! Terrains of other worlds that stop everyone, or all but those who fly.

use std::path::Path;

use lisiere_rules::battle::{Battle, Order, Refusal};
use lisiere_rules::building::Task;
use lisiere_rules::data::{GameData, Scenario};
use lisiere_rules::hex::Hex;
use lisiere_rules::map::parse_position;
use lisiere_rules::turn::Phase;

fn at(position: &str) -> Hex {
    parse_position(position).expect(position)
}

/// A strip of lava, then a wall with a door. Unit 0 walks, 1 swims, 2 digs and 3 flies.
fn ground() -> (GameData, Scenario) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut data = GameData::load(&folder).expect("data folder");
    let row = "..l..X...\n";
    let door = "..l..P...\n";
    let grid = [row, row, row, door, row, row].concat();
    let file = format!("name.fr = \"Essai\"\nworld = \"fire\"\ngrid = '''\n{grid}'''\n");
    let map = data.read_map(&file).expect("a map");
    data.maps.insert("strip".into(), map);
    let sides = [("A", "france_modern"), ("B", "insurgents")];
    let mut scenario = Scenario::blank("Essai", "strip", sides);
    for unit in ["frm_rifles", "frm_commando", "frm_engineers"] {
        scenario.put_unit(0, unit, 1, "B4");
    }
    scenario.put_unit(0, "frm_tigre", 1, "B2");
    scenario.put_unit(1, "ins_leader", 1, "I6");
    scenario.toggle_objective("La porte", "F4");
    (data, scenario)
}

fn moving(data: &GameData, scenario: &Scenario) -> Battle {
    assert_eq!(data.scenario_problems(scenario), []);
    let mut battle = Battle::new(data, scenario, 1);
    while battle.clock.phase != Phase::Movement {
        battle.apply(data, Order::EndPhase).expect("next phase");
    }
    battle
}

#[test]
fn only_those_who_fly_cross_the_lava() {
    let (data, scenario) = ground();
    let battle = moving(&data, &scenario);
    for unit in 0..3 {
        let reach = battle.reach(&data, &[unit]).expect("can move");
        assert!(!reach.crosses(at("C4")), "unit {unit} on the lava");
        assert!(!reach.crosses(at("D4")), "unit {unit} across the lava");
    }
    let reach = battle.reach(&data, &[3]).expect("can fly");
    assert!(reach.crosses(at("C2")) && reach.crosses(at("D2")));
}

#[test]
fn nobody_goes_through_a_wall_but_by_its_door() {
    let (data, scenario) = ground();
    let battle = moving(&data, &scenario);
    let reach = battle.reach(&data, &[3]).expect("can fly");
    assert!(!reach.crosses(at("F2")), "over the wall");
    assert!(reach.crosses(at("F4")) && reach.crosses(at("G2")));
}

#[test]
fn nothing_is_built_on_lava() {
    let (data, scenario) = ground();
    let battle = moving(&data, &scenario);
    let refused = Err(Refusal::NotHere);
    assert_eq!(battle.can_work(&data, 2, Task::Wire, at("C4")), refused);
}

#[test]
fn a_battle_puts_nobody_in_a_wall_nor_on_lava() {
    let (data, scenario) = ground();
    for (unit, place) in [("frm_rifles", "C2"), ("frm_commando", "C2"), ("frm_tigre", "F2")] {
        let mut wrong = scenario.clone();
        wrong.put_unit(0, unit, 1, place);
        assert!(!data.scenario_problems(&wrong).is_empty(), "{unit} at {place}");
    }
    let mut right = scenario;
    right.put_unit(0, "frm_tigre", 1, "C2");
    assert_eq!(data.scenario_problems(&right), []);
}
