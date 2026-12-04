//! Read-only ALL01 input diagnostic for the westward clicks that v78/v79 saw
//! redirected. Retail terrain, current zone topology and fog are inspected;
//! no path behavior is changed and no simulation tick is advanced.

use crate::rules::locomotor_type::MovementZone;
use crate::sim::movement::locomotor::MovementLayer;

#[test]
#[ignore = "slow; requires the retail install: loads ALL01UMD.MAP"]
fn all01_westward_click_diagnostic() {
    let Some((retail, _)) = crate::rules::retail_ini_fixture::retail_assets() else {
        return;
    };
    let profile: serde_json::Value = serde_json::from_str(crate::test_fixture::text(
        "tools/map_observation.building-opening.example.json",
    ))
    .unwrap();
    let mut launch = profile["launch"].clone();
    launch["selected_map_file"] = "ALL01UMD.MAP".into();
    let launch = serde_json::from_value(launch).unwrap();
    let descriptor =
        crate::sim::scenario_bootstrap::MatchLaunchDescriptor::from_resolved(launch).unwrap();
    let mut scene =
        crate::headless_scenario::load_with_launch(&retail, "ALL01UMD.MAP", 1, descriptor).unwrap();
    let runtime = &mut scene.runtime;
    let rules = runtime.resources.rules.clone();
    let sim = &mut runtime.simulation;
    let house = sim.session.current_house().unwrap();
    let owner = sim.resolve(house).to_string();
    let tank = sim.spawn_object("MTNK", &owner, 75, 86, 0, &rules).unwrap();
    let zones = sim
        .zone_grid
        .as_ref()
        .unwrap()
        .map_for(MovementZone::Normal)
        .unwrap();
    println!("Normal zones: x42..90, y50..90");
    for y in 50..=90u16 {
        println!(
            "y={y}: {:?}",
            (42..=90)
                .map(|x| zones.zone_at(x, y, MovementLayer::Ground))
                .collect::<Vec<_>>()
        );
    }
    for cell in [(54, 62), (56, 60), (57, 63), (58, 60), (61, 62), (63, 64), (66, 64), (56, 69), (57, 69)] {
        let terrain = sim.resolved_terrain.as_ref().unwrap().cell(cell.0, cell.1).unwrap();
        let path = sim.path_grid().unwrap().cell(cell.0, cell.1).unwrap();
        let infantry_walkable = sim.path_grid().unwrap().is_walkable_for_infantry(cell.0, cell.1);
        println!("cell {cell:?}: tile={} land={} slope={} ramp={} path_walkable={} infantry_path_walkable={infantry_walkable}", terrain.final_tile_index, terrain.land_type, terrain.slope_type, terrain.has_ramp, path.ground_walkable);
        for mz in [MovementZone::Normal, MovementZone::Infantry] {
            println!("  {mz:?} zone={}", sim.zone_grid.as_ref().unwrap().map_for(mz).unwrap().zone_at(cell.0, cell.1, MovementLayer::Ground));
        }
        let visible = sim.fog().is_cell_visible(house, cell.0, cell.1);
        let click = sim.cell_click_destination(house, tank, cell, false, &rules);
        println!("cell {cell:?}: visible={visible}, ordinary click={click:?}");
    }
}
