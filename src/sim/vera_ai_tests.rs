//! VERA's own computer player: the orders it gives, and the ones it does not.
//!
//! The player is off unless a game's rules carry a `[VeraAI]` section, so the
//! first case is the stock one: a house the player does not take keeps the
//! orders it had. The other two are the player's own: it sends its army onto
//! the enemy's base unit, and it waits at home until it has the army its
//! policy asks for.

use super::*;

use crate::rules::ini_parser::IniFile;
use crate::rules::ruleset::RuleSet;
use crate::sim::combat::Health;
use crate::sim::game_entity::GameEntity;
use crate::sim::house_state::HouseState;
use crate::sim::world::FrameEffects;

/// A foot type with a weapon, a building that is the enemy's base unit, and
/// a `[General] BaseUnit=` list that names it.
fn rules(policy_ini: &str) -> RuleSet {
    let ini = format!(
        "[General]\nBaseUnit=none,YARD\n\
         [InfantryTypes]\n0=FOOT\n\
         [VehicleTypes]\n\
         [AircraftTypes]\n\
         [BuildingTypes]\n0=YARD\n\
         [FOOT]\nPrimary=GUN\nStrength=100\n\
         [YARD]\nStrength=1000\n\
         {policy_ini}"
    );
    RuleSet::from_ini(&IniFile::from_str(&ini)).unwrap()
}

/// Two computer houses, `H0` and `H1`, with the frames at zero.
fn houses(count: usize) -> (Simulation, Vec<InternedId>) {
    let mut sim = Simulation::new();
    let names: Vec<InternedId> = (0..count)
        .map(|index| sim.interner.intern(&format!("H{index}")))
        .collect();
    for (index, &name) in names.iter().enumerate() {
        sim.houses
            .register(HouseState::new(name, index as i32, None, false, 0, 10));
    }
    sim.houses.reorder_for_test(&names);
    (sim, names)
}

/// An object on the map, out of limbo, with a cell of its own.
fn spawn(
    sim: &mut Simulation,
    owner: InternedId,
    type_id: &str,
    category: EntityCategory,
    health: i32,
) -> u64 {
    let id = sim.next_stable_object_id();
    let type_ref = sim.interner.intern(type_id);
    let mut entity = GameEntity::new_at_frame_zero_for_test(
        id,
        10,
        10,
        0,
        0,
        owner,
        Health::new(health),
        type_ref,
        category,
        0,
        5,
        false,
    );
    entity.lifecycle.set_in_limbo_for_test(false);
    entity.lifecycle.set_cell_marked_for_test(true);
    sim.substrate.entities.insert(entity);
    sim.set_next_stable_object_id_for_test(id + 1);
    id
}

/// The mission the object holds, and the target it holds.
fn orders(sim: &Simulation, id: u64) -> (Option<MissionType>, Option<TargetKind>) {
    let entity = sim.substrate.entities.get(id).unwrap();
    (
        entity.mission.current().known(),
        entity.attack_target.target(),
    )
}

/// The queued mission the object holds.
fn queued(sim: &Simulation, id: u64) -> Option<MissionType> {
    sim.substrate
        .entities
        .get(id)
        .and_then(|entity| entity.mission.queued().known())
}

/// A world with two houses, an army of `army` foot objects at `H0` and the
/// enemy's base unit at `H1`.
fn world(army: usize) -> (Simulation, Vec<InternedId>, u64, Vec<u64>) {
    let (mut sim, names) = houses(2);
    let owner = names[0];
    let enemy = names[1];
    sim.houses
        .get_mut(&owner)
        .unwrap()
        .set_base_center_for_test(Some((10, 10)));
    sim.houses
        .get_mut(&enemy)
        .unwrap()
        .set_base_center_for_test(Some((60, 60)));
    sim.session.set_binary_frame_for_test(0);
    let target = spawn(&mut sim, enemy, "YARD", EntityCategory::Structure, 1000);
    let mut units = Vec::new();
    for _ in 0..army {
        units.push(spawn(
            &mut sim,
            owner,
            "FOOT",
            EntityCategory::Infantry,
            100,
        ));
    }
    (sim, names, target, units)
}

#[test]
fn rules_without_vera_ai_leave_orders_untouched() {
    let rules = rules("");
    let (mut sim, names, _target, units) = world(2);
    update_vera_ai(&mut sim, &rules, names[0], &mut FrameEffects::default());
    for unit in &units {
        assert_eq!(orders(&sim, *unit), (None, None));
        assert_eq!(queued(&sim, *unit), None);
    }
}

#[test]
fn the_player_skips_a_limbo_building_and_attacks_the_human_base() {
    let rules = rules(
        "[VeraAI]\nEnabled=yes\nMaxHouses=1\nAttackThreshold=1\nHomeGuard=0\nAttackWaves=8\nOpeningDelay=0\n",
    );
    let (mut sim, names, limbo_target, units) = world(2);
    sim.houses
        .get_mut(&names[1])
        .unwrap()
        .set_is_human_for_test(true);
    sim.substrate
        .entities
        .get_mut(limbo_target)
        .unwrap()
        .lifecycle
        .set_in_limbo_for_test(true);
    let target = spawn(&mut sim, names[1], "YARD", EntityCategory::Structure, 1000);

    update_vera_ai(&mut sim, &rules, names[0], &mut FrameEffects::default());
    for unit in &units {
        assert_eq!(queued(&sim, *unit), Some(MissionType::Attack));
        assert_eq!(
            orders(&sim, *unit).1,
            Some(TargetKind::Entity(target)),
            "the unit attacks the enemy's base unit"
        );
    }
}

#[test]
fn the_army_waits_at_home_until_it_has_the_size_the_policy_asks_for() {
    let rules = rules(
        "[VeraAI]\nEnabled=yes\nMaxHouses=1\nAttackThreshold=8\nHomeGuard=0\nOpeningDelay=0\n",
    );
    let (mut sim, names, _target, units) = world(2);
    update_vera_ai(&mut sim, &rules, names[0], &mut FrameEffects::default());
    for unit in &units {
        assert_eq!(queued(&sim, *unit), Some(MissionType::AreaGuard));
        assert_eq!(orders(&sim, *unit).1, None);
    }
}
