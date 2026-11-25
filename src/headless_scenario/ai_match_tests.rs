//! The harness plays the match a player plays.
//!
//! The trainer measures a policy against the game the player meets, so the
//! match it plays starts the way a real match starts
//! (`app::loading::transitions`): every object's turn draws from its own
//! stream (`sim::world::turn_streams`), not from the shared one.

use super::*;

/// The match start leaves the turn streams separated, and the world's hash
/// says so.
#[test]
fn the_match_start_separates_the_turn_streams_the_game_uses() {
    let mut simulation = crate::sim::world::Simulation::new();
    assert!(!simulation.turn_streams_separate());
    let shared = simulation.state_hash();
    match_start(&mut simulation);
    assert!(simulation.turn_streams_separate());
    assert_ne!(simulation.state_hash(), shared);
}

/// The loaded match is the game's match: the world the trainer plays has the
/// turn streams separated.
#[test]
#[ignore = "slow; loads a retail map"]
fn the_loaded_match_separates_the_turn_streams_the_game_uses() {
    let (retail, _) = crate::rules::retail_ini_fixture::retail_assets().expect("retail RA2_DIR");
    let scenario = load(&retail, &AiMatchRequest::default()).expect("the retail map loads");
    assert!(scenario.runtime.simulation.turn_streams_separate());
}
