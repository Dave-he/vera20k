//! The admission a capture order passes.
//!
//! A campaign plan issues the capture order straight at the building its own
//! cell names, without the click producer a player goes through. That
//! producer owns the admission: it keeps a receiver the player may not
//! control out of the selection
//! ([`crate::sim::world::Simulation::click_order_receivers`]), and it checks
//! the engineer's control before it enqueues (Foot4D7716 calls Infantry+A0
//! and Techno700C40). The plan's order asks that producer, so a berserk or
//! an EMP'd engineer takes no order: the order itself is well formed, the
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

#[test]
fn an_emp_engineer_takes_no_capture_order() {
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
        super::capture_building_order(&sim, rules, engineer, power).is_some(),
        "a receiver under control takes the order"
    );
    // An engineer under EMP cannot be ordered: the producer's control check
    // (Infantry+A0, Techno700C40) refuses him before it enqueues.
    sim.entity_mut_for_test(engineer)
        .unwrap()
        .set_emp_remaining_for_test(30);
    assert!(
        super::capture_building_order(&sim, rules, engineer, power).is_none(),
        "an engineer under EMP takes no player order"
    );
}
