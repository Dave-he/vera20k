//! The admission a capture order passes.
//!
//! A campaign plan issues the capture order straight at the building its own
//! cell names, without the click producer a player goes through. That
//! producer keeps a receiver the player may not control out of the selection
//! ([`crate::sim::world::Simulation::click_order_receivers`]), so the capture
//! order refuses a berserk engineer: the order itself is well formed, the
//! receiver may not take it.

use super::retail_entry_tests::{arena, retail};
use crate::sim::command::Command;

#[test]
fn a_berserk_receiver_takes_no_capture_order() {
    let Some((retail, _registry)) = retail() else {
        return;
    };
    let rules = &retail.rules;
    let mut sim = arena(rules);
    let engineer = sim
        .spawn_object("ENGINEER", "Americans", 16, 16, 0, rules)
        .expect("engineer");
    let power = sim
        .spawn_object("NAPOWR", "Russians", 17, 16, 0, rules)
        .expect("russian power plant");
    assert!(
        matches!(
            super::capture_building_order(&sim, rules, engineer, power),
            Some(Command::CaptureBuilding { engineer_id, .. }) if engineer_id == engineer
        ),
        "a receiver under control takes the order"
    );
    sim.entity_mut_for_test(engineer)
        .unwrap()
        .berserk
        .set_active_for_test(true);
    assert!(
        super::capture_building_order(&sim, rules, engineer, power).is_none(),
        "a berserk receiver takes no player order"
    );
}
