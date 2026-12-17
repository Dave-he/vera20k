//! The existing campaign capture route continues through the actual app
//! runtime. Timer captures explicitly replay a later mission's parsed timer
//! actions after opening unlock; they do not claim those objectives were played.

use super::*;
use crate::app::input::{camera, hotkeys, keyboard};
use crate::app::match_runtime::sim_host::SimWrite;
use crate::app::match_runtime::sim_tick::{ExactStepError, ExactStepReceipt};
use crate::sim::intern::InternedId;
use crate::sim::mission::{MissionId, MissionType};
use crate::sim::world::Simulation;
use winit::event::{ElementState, MouseButton};
use winit::keyboard::{Key, KeyCode, KeyLocation, NamedKey};

mod aircraft;

/// The cells a trigger trace may name, in capture order.
pub type TraceCaptureCells = [(u16, u16); MAX_TRACE_CAPTURE_CELLS];

/// How many capture cells a trigger trace may name.
pub const MAX_TRACE_CAPTURE_CELLS: usize = 8;

/// The enemy objects a trigger trace may name, in the order it named them.
pub type TraceAttackCells = [(u16, u16); MAX_TRACE_ATTACK_CELLS];

/// How many enemy objects a trigger trace may name.
pub const MAX_TRACE_ATTACK_CELLS: usize = 32;

/// The legs a trigger trace may name: the tick each starts on and its cell.
pub type TraceLegs = [(u64, (u16, u16)); MAX_TRACE_LEGS];

/// How many legs a trigger trace may name.
pub const MAX_TRACE_LEGS: usize = 8;

/// How many bytes a unit or superweapon type name may hold.
pub const TRACE_TYPE_NAME_MAX: usize = 24;

/// How many unit types a trigger trace may train.
pub const MAX_TRACE_TRAIN: usize = 4;

/// A registered type name held inline so the trace target stays `Copy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TraceTypeName {
    bytes: [u8; TRACE_TYPE_NAME_MAX],
    len: u8,
}

impl TraceTypeName {
    /// Hold the name, if it fits.
    pub fn new(name: &str) -> Option<Self> {
        let bytes = name.as_bytes();
        if bytes.len() > TRACE_TYPE_NAME_MAX {
            return None;
        }
        let mut held = [0u8; TRACE_TYPE_NAME_MAX];
        held[..bytes.len()].copy_from_slice(bytes);
        Some(Self {
            bytes: held,
            len: bytes.len() as u8,
        })
    }

    /// The name as the type table spells it.
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len as usize]).unwrap_or("")
    }
}

/// The units a trigger trace trains: each type name and how many of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TraceTrain {
    entries: [(TraceTypeName, u32); MAX_TRACE_TRAIN],
    count: u8,
}

impl TraceTrain {
    /// The train orders, in the order they were named.
    pub fn iter<'a>(&'a self) -> impl Iterator<Item = (&'a str, u32)> + 'a {
        self.entries[..self.count as usize]
            .iter()
            .map(|(name, count)| (name.as_str(), *count))
    }

    /// Name one more type and how many of it, if the list has room.
    pub fn push(&mut self, name: TraceTypeName, count: u32) -> bool {
        let next = self.count as usize;
        if next >= MAX_TRACE_TRAIN {
            return false;
        }
        self.entries[next] = (name, count);
        self.count += 1;
        true
    }

    /// How many types the list names.
    pub fn count(&self) -> usize {
        self.count as usize
    }
}

/// How long a capture order may stay without reaching its engineer before
/// the probe treats it as dropped and frees the cell for the next building.
const CAPTURE_ORDER_GRACE_TICKS: u64 = 120;

/// The player orders a trigger trace plays.
///
/// `push` sends the player's armed units toward a cell. `capture` names the
/// buildings the probe captures, in order, as engineers become available.
/// `legs` names the cells the units attack toward in turn, each from its own
/// tick. `train` names the units the player trains, and `train_every` the
/// interval that batch repeats on. `capture_after` is the
/// tick the capture orders may first be issued on. `film_every` is the tick
/// interval the retail screenshot key is pressed on, so the run leaves the
/// pictures a player would take of the same battle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TraceOrders {
    /// The cell the armed force attacks toward.
    pub push: Option<(u16, u16)>,
    /// The buildings the probe captures, in the order they were named.
    pub capture: Option<(TraceCaptureCells, u8)>,
    /// The cells the force attacks toward in turn, each with its own tick.
    pub legs: Option<(TraceLegs, u8)>,
    /// The cells the force moves toward in turn, each with its own tick.
    /// A move, not an attack-move: the player's own right-click on the
    /// ground, which native admits into ground the player has not spotted.
    pub march: Option<(TraceLegs, u8)>,
    /// The unit types the player trains and how many of each.
    pub train: TraceTrain,
    /// The tick interval the training batch repeats on. Without it the
    /// batch is played once, on the first tick the player may order.
    pub train_every: Option<u64>,
    /// A superweapon to launch at the given cell once its cameo can fire.
    pub launch: Option<(TraceTypeName, (u16, u16))>,
    /// The tick the launch order may first be issued on.
    pub launch_after: Option<u64>,
    /// The cell of the building the probe sabotages.
    pub c4: Option<(u16, u16)>,
    /// The tick the sabotage order may first be issued on.
    pub c4_after: Option<u64>,
    /// The cells of the enemy buildings the player's units attack.
    pub attack: Option<(TraceAttackCells, u8)>,
    /// The tick the attack order may first be issued on.
    pub attack_after: Option<u64>,
    /// The tick interval the player's screenshot key is pressed on.
    pub film_every: Option<u64>,
    /// The tick the capture orders may first be issued on.
    pub capture_after: Option<u64>,
    /// The tick the mission is saved and immediately reloaded, so one traced
    /// run proves a mid-mission save and load kept the plan.
    pub save_at: Option<u64>,
    /// Whether the plan's own clicks may name a target the player has not
    /// spotted. The shroud gate of the pick is lifted; the orders stay the
    /// ordinary player orders.
    pub reveal: bool,
}

/// The trace's superweapon launch: the click it issued and what the
/// simulation did with it.
#[derive(Debug, Default, Clone)]
struct TraceLaunch {
    /// The tick the click was issued on.
    issue_tick: Option<u64>,
    /// The tick the trace first observed the charge differ from the read at
    /// the issue tick. The trace cannot attribute that change to its own
    /// click: a map trigger can reset the same superweapon.
    charge_change_tick: Option<u64>,
    /// Why the launch did not happen, when it did not.
    refusal: Option<String>,
    /// The charge the superweapon held when the click was issued.
    charge_at_issue: Option<i32>,
    /// Whether the superweapon was charged when the click was issued.
    ready_at_issue: bool,
    /// The charge the superweapon holds now.
    charge_now: Option<i32>,
    /// The rules section the click named, as the rules reader resolved it.
    section: Option<String>,
}

/// One sabotage order queued through the ordinary player command path.
struct C4Order {
    /// The tick the order was first issued on.
    tick: u64,
    /// The tick the order was last issued on.
    last_tick: u64,
    /// The infantryman that carries the order.
    planter: u64,
    /// The building the charge goes on.
    target: u64,
    /// The cell the building stands on.
    cell: (u16, u16),
    /// Each enqueue and the objects named by that order.
    issues: Vec<(u64, u64, u64)>,
}

/// The player's attack order on the building the plan names.
struct TraceAttack {
    /// The tick the order was last issued on.
    tick: u64,
    /// The buildings the order names.
    targets: Vec<TraceAttackTarget>,
}

/// One enemy building a trace order names.
struct TraceAttackTarget {
    /// The building the order names.
    target: u64,
    /// The cell the building stands on.
    cell: (u16, u16),
    /// The type name of the building.
    target_type: Option<String>,
    /// Units for which an attack command was accepted in this batch.
    attackers: Vec<u64>,
}

/// One accepted capture order and how it ended.
struct CaptureOrder {
    /// The tick the order was issued on.
    tick: u64,
    /// The engineer that carries the order.
    engineer: u64,
    /// The building the engineer was sent to capture.
    target: u64,
    /// The cell the building stands on.
    cell: (u16, u16),
    /// The tick the building changed hands.
    completed: Option<u64>,
    /// Where the engineer stood when the order was issued.
    start_cell: (u16, u16),
    /// Where the engineer stood the last time it was seen.
    last_cell: (u16, u16),
    /// The cells the engineer walked through, with the tick it reached them.
    route: Vec<(u64, (u16, u16))>,
    /// Why the order ended without the building changing hands.
    dropped: Option<&'static str>,
    /// The engineer's health each time it changed, with the tick it changed.
    health: Vec<(u64, i32)>,
    /// The hostile units next to the engineer when its health last changed.
    threats: Vec<String>,
}

/// The probe sends one capture at a time. Keep progress attached to the
/// individual attempt even if another order uses the same engineer or cell.
#[derive(Clone, Copy)]
struct CaptureInFlight {
    order: usize,
    carrying: bool,
}

/// An engineer the map is not using: it carries no order of its own. A
/// guarding engineer waits for orders; a scripted one does not.
fn engineer_is_free(current: MissionId, queued: MissionId, suspended: MissionId) -> bool {
    (current == MissionId::NONE || current.known() == Some(MissionType::Guard))
        && queued == MissionId::NONE
        && suspended == MissionId::NONE
}

/// The next building the probe captures: the first named cell that holds a
/// building the player does not own yet. The capture list is worked in the
/// order it was named, so a building whose capture is still running keeps
/// its place and the probe waits for it.
fn next_capture_cell(
    cells: &[(u16, u16)],
    mut building_at: impl FnMut((u16, u16)) -> Option<(u64, bool)>,
) -> Option<(u64, (u16, u16))> {
    for cell in cells {
        if let Some((id, owned)) = building_at(*cell)
            && !owned
        {
            return Some((id, *cell));
        }
    }
    None
}

/// The hostile units next to the watched engineer.
///
/// A hostile unit more than three cells away cannot have reached the
/// engineer in one step, so the list keeps what a bullet or a turret could
/// have hit. The engineer itself never appears in it.
fn select_threats(
    engineer: u64,
    engineer_cell: (u16, u16),
    candidates: &[(u64, String, (u16, u16), bool)],
) -> Vec<String> {
    let mut threats = Vec::new();
    for (id, type_name, cell, targeting) in candidates {
        if *id == engineer {
            continue;
        }
        let distance = cell
            .0
            .abs_diff(engineer_cell.0)
            .max(cell.1.abs_diff(engineer_cell.1));
        if distance > 3 {
            continue;
        }
        let mut line = format!("{type_name}#{id} at ({},{})", cell.0, cell.1);
        if *targeting {
            line.push_str(" targets the engineer");
        }
        threats.push(line);
        if threats.len() == 8 {
            break;
        }
    }
    threats
}

/// The hostile units next to the watched engineer, read from the world.
fn threats_near(
    sim: &Simulation,
    player: InternedId,
    engineer: u64,
    cell: (u16, u16),
) -> Vec<String> {
    let candidates = sim
        .entities()
        .iter_sorted()
        .filter(|(_, entity)| entity.owner() != player && entity.is_ai_alive())
        .map(|(id, entity)| {
            let targeting = matches!(
                entity.attack_target.target(),
                Some(crate::sim::combat::TargetKind::Entity(target)) if target == engineer
            );
            (
                id,
                sim.interner().resolve(entity.type_ref()).to_owned(),
                (entity.position.rx(), entity.position.ry()),
                targeting,
            )
        })
        .collect::<Vec<_>>();
    select_threats(engineer, cell, &candidates)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpeningTarget {
    Locked,
    CameraPan,
    Flash,
    Arrows,
    Unlocked,
    /// Let the normal wall-clock pacer and audio device run through SOV01.
    RealtimeUnlocked,
    RestoreUnlocked,
    /// ALL01, whose first authored action locks input: an unlocked save
    /// loaded from the Esc menu while a replay of the opening holds the lock.
    LoadUnlockedWhileLocked,
    /// A fixed committed production tick, for opening aircraft raster diagnosis.
    AlliedTick(u64),
    /// Observe the ordinary SOV01 simulation after its opening unlock.
    SovietTick(u64),
    /// Issue ordinary naval attack orders, then observe the committed tick.
    SovietNavy(u64),
    /// Stock SOV07: ordinary player attack-move toward the NE setpiece.
    SovietGroups(u64),
    /// Stock SOV02: ordinary player attack-move toward the Battle Fortresses.
    SovietFortresses(u64),
    /// SOV01 timer actions replayed after opening unlock, then ordinary expiry.
    TimerRunning,
    TimerExpired,
    /// SOV02's ordinary briefing Action55 creates a type-5 alert.
    RadarAlert,
    /// Any retail campaign mission run to a committed tick, recording every
    /// trigger Spring on the way, plus what a native replay of the trigger
    /// classes needs: the starting Tags, the poll and House-raise bounds,
    /// world raises, world-reading event results, attachment counts,
    /// variable writes and run-time Tags. Without `push` there is no player
    /// input unless a probe is requested. The `orders` are the player's
    /// orders the trace plays: `push` sends the player's armed units
    /// toward a cell, `capture` names the buildings the probe captures, in
    /// order, as engineers become available, `legs` names the cells the
    /// units attack toward in turn, `train` names the units the player
    /// trains, `train_every` the interval that batch repeats on, and
    /// `capture_after` is the tick the captures may start on.
    TriggerTrace {
        scenario: &'static str,
        tick: u64,
        orders: TraceOrders,
    },
    /// Save/load that naturally created alert, then present the restored radar.
    RadarRestored,
}

impl OpeningTarget {
    pub(super) fn phase(self) -> &'static str {
        match self {
            Self::Locked => "opening-locked",
            Self::CameraPan => "opening-pan",
            Self::Flash => "opening-flash",
            Self::Arrows => "opening-arrows",
            Self::Unlocked => "opening-unlocked",
            Self::RealtimeUnlocked => "opening-realtime-unlocked",
            Self::RestoreUnlocked => "opening-restore-unlocked",
            Self::LoadUnlockedWhileLocked => "opening-load-unlocked-while-locked",
            Self::AlliedTick(_) => "opening-allied-tick",
            Self::SovietTick(_) => "opening-soviet-tick",
            Self::SovietNavy(_) => "soviet-naval-encounter",
            Self::SovietGroups(_) => "sov07-group-encounter",
            Self::SovietFortresses(_) => "sov02-fortress-encounter",
            Self::TimerRunning => "opening-timer-running",
            Self::TimerExpired => "opening-timer-expired",
            Self::RadarAlert => "radar-alert",
            Self::RadarRestored => "radar-restored",
            Self::TriggerTrace { .. } => "trigger-trace",
        }
    }

    pub(crate) fn side(self) -> CampaignSide {
        match self {
            Self::LoadUnlockedWhileLocked | Self::AlliedTick(_) => CampaignSide::Allied,
            Self::TriggerTrace { scenario, .. } if scenario.starts_with("ALL") => {
                CampaignSide::Allied
            }
            _ => CampaignSide::Soviet,
        }
    }

    fn step_limit(self) -> usize {
        match self {
            Self::LoadUnlockedWhileLocked => 6_000,
            Self::SovietTick(tick)
            | Self::SovietNavy(tick)
            | Self::SovietGroups(tick)
            | Self::SovietFortresses(tick)
            | Self::TriggerTrace { tick, .. } => tick as usize + 1,
            Self::TimerRunning | Self::TimerExpired => 8_000,
            _ => 2_500,
        }
    }
}

/// Production steps run after the in-lock load before the readback.
const STEPS_AFTER_LOAD: u32 = 45;

pub(super) struct OpeningCapture {
    target: OpeningTarget,
    save_directory: PathBuf,
    initial_runtime: Option<Value>,
    steps: Vec<ExactStepReceipt>,
    observations: Vec<Value>,
    previous_projection: Option<Value>,
    saw_lock: bool,
    saw_unlock: bool,
    saw_countdown: bool,
    last_running_countdown: Option<Value>,
    timer_action_replay: Option<Value>,
    lock_probe: Option<Value>,
    unlock_probe: Option<Value>,
    locked_mouse_probe: Option<Value>,
    unlocked_mouse_probe: Option<Value>,
    restored: Option<Value>,
    /// LoadUnlockedWhileLocked: the save made before the first lock, the save
    /// made after its unlock, and the Esc-menu load made in the replayed lock.
    pre_lock_save: Option<PathBuf>,
    unlocked_save: Option<PathBuf>,
    load_while_locked: Option<Value>,
    steps_after_load: u32,
    /// The (tick, binary frame) a load installed, until the next step.
    loaded_frame: Option<(u64, u32)>,
    saved_radar: Option<crate::sim::snapshot::saved_local_view::SavedRadarEvents>,
    group_orders: Option<Value>,
    /// Trigger-trace push orders issued: tick and unit count of each.
    push_orders: Vec<(u64, usize)>,
    /// The cell the last push order named, so a new leg is sent at once.
    push_destination: Option<(u16, u16)>,
    /// Trigger-trace march orders issued: tick and unit count of each.
    march_orders: Vec<(u64, usize)>,
    /// The cell the last march order named, so a new march leg is sent at once.
    march_destination: Option<(u16, u16)>,
    /// The march order waiting for the sim to apply it, with its receivers.
    march_pending: Option<(u64, (u16, u16), Vec<u64>)>,
    /// What the march order did to the units, read a frame later.
    march_probe: Option<Value>,
    /// Accepted captures and their observed results, in issue order.
    capture_orders: Vec<CaptureOrder>,
    capture_in_flight: Option<CaptureInFlight>,
    /// The units the plan trains and how many of each.
    train: Vec<(String, u32)>,
    /// The tick interval the training batch repeats on, when the plan names
    /// one. A plan without it plays the batch once.
    train_every: Option<u64>,
    /// The tick the last training batch went out on.
    train_tick: Option<u64>,
    /// What each training batch asked for and how many copies the input
    /// queue accepted.
    train_orders: Vec<Value>,
    /// The trace's superweapon launch and what it did in the simulation.
    launch: TraceLaunch,
    c4_order: Option<C4Order>,
    /// Why the sabotage order was not queued, when it was not.
    c4_refusal: Option<String>,
    /// The sabotage order's progress in the simulation: the carrier's
    /// committed and queued missions, where it stands and what the target
    /// building carries, sampled while the order is running.
    c4_probe: Vec<Value>,
    /// The player's attack order on the building the plan names.
    attack_order: Option<TraceAttack>,
    /// The tick interval the player's screenshot key is pressed on.
    film_every: Option<u64>,
    /// The ticks a screenshot was requested on.
    film_ticks: Vec<u64>,
    /// What the click picks at every cell the plan names, and why the
    /// attack order was not issued there.
    attack_probe: Vec<Value>,
    /// The tick the capture orders may first be issued on.
    capture_after: Option<u64>,
    /// Whether the plan's own clicks may name a target the player has not
    /// spotted.
    reveal: bool,
    /// What the capture probe last saw: the named cells, their buildings,
    /// the engineer it picked and whether the order was accepted.
    capture_probe: Option<Value>,
    /// What the probe saw each time the capture state changed: the engineer
    /// it uses, where it stands, what it is doing and who owns the
    /// building. The list is the probe's record of the capture's progress.
    capture_log: Vec<Value>,
    trigger_springs: Vec<Value>,
    /// Poll and House-raise bounds, variable writes and run-time Tags.
    trigger_events: Vec<Value>,
    /// The trace's terminal outcome frame: a mission whose result was
    /// admitted inside the traced window admitted it on a frame native does
    /// not commit. The counters are the last committed ones; `admitting_tick`
    /// is the frame that admitted the result.
    outcome_frame: Option<Value>,
    /// The tick the plan saves and reloads on, if it asks for one.
    save_at: Option<u64>,
    /// What the mid-mission save and reload saw, once it ran.
    save_round_trip: Option<Value>,
    /// What the last attack attempt did with the armed group, so a plan that
    /// names a cell whose order never leaves says why.
    attack_attempt: Option<Value>,
}

impl OpeningCapture {
    pub(super) fn new(target: OpeningTarget, save_directory: PathBuf) -> Self {
        // The train order belongs to the capture, so the capture owns it
        // from here on.
        let mut train = Vec::new();
        let mut train_every = None;
        let mut capture_after = None;
        let mut film_every = None;
        let mut reveal = false;
        let mut save_at = None;
        if let OpeningTarget::TriggerTrace { orders, .. } = &target {
            train = orders
                .train
                .iter()
                .map(|(name, count)| (name.to_string(), count))
                .collect();
            train_every = orders.train_every;
            capture_after = orders.capture_after;
            film_every = orders.film_every;
            reveal = orders.reveal;
            save_at = orders.save_at;
        }
        Self {
            target,
            save_directory,
            initial_runtime: None,
            steps: Vec::new(),
            observations: Vec::new(),
            previous_projection: None,
            saw_lock: false,
            saw_unlock: false,
            saw_countdown: false,
            last_running_countdown: None,
            timer_action_replay: None,
            lock_probe: None,
            unlock_probe: None,
            locked_mouse_probe: None,
            unlocked_mouse_probe: None,
            restored: None,
            pre_lock_save: None,
            unlocked_save: None,
            load_while_locked: None,
            steps_after_load: 0,
            loaded_frame: None,
            saved_radar: None,
            group_orders: None,
            push_orders: Vec::new(),
            push_destination: None,
            march_orders: Vec::new(),
            march_destination: None,
            march_pending: None,
            march_probe: None,
            capture_orders: Vec::new(),
            capture_in_flight: None,
            capture_after,
            reveal,
            train,
            train_every,
            train_tick: None,
            train_orders: Vec::new(),
            launch: TraceLaunch::default(),
            c4_order: None,
            c4_refusal: None,
            c4_probe: Vec::new(),
            attack_order: None,
            film_every,
            film_ticks: Vec::new(),
            attack_probe: Vec::new(),
            capture_probe: None,
            capture_log: Vec::new(),
            trigger_springs: Vec::new(),
            trigger_events: Vec::new(),
            outcome_frame: None,
            save_at,
            save_round_trip: None,
            attack_attempt: None,
        }
    }

    pub(super) fn timeout(&self) -> Duration {
        Duration::from_secs(match self.target {
            OpeningTarget::LoadUnlockedWhileLocked
            | OpeningTarget::SovietTick(_)
            | OpeningTarget::SovietNavy(_)
            | OpeningTarget::SovietGroups(_)
            | OpeningTarget::SovietFortresses(_) => 600,
            OpeningTarget::TimerRunning | OpeningTarget::TimerExpired => 600,
            OpeningTarget::TriggerTrace { .. } => 3600,
            _ => 180,
        })
    }

    /// A trace whose mission ended is finished: the app leaves the in-game
    /// route for the victory tail, so the capture must not demand that route
    /// any more.
    pub(super) fn mission_ended(&self, match_state: &MatchState) -> bool {
        if !matches!(self.target, OpeningTarget::TriggerTrace { .. }) {
            return false;
        }
        trace_outcome(match_state).is_some()
    }

    pub(super) fn ready(
        &self,
        platform: &PlatformState,
        renderer: &RendererState,
        screen: &GameScreen,
        match_state: &MatchState,
        settings: &RetailOptionsProfile,
    ) -> Result<bool> {
        if matches!(
            self.target,
            OpeningTarget::RadarAlert | OpeningTarget::RadarRestored
        ) {
            let Some(expected) = self.saved_radar.as_ref() else {
                return Ok(false);
            };
            let radar = match_state
                .match_presentation
                .minimap
                .as_ref()
                .context("restored radar")?;
            let actual = radar.saved_radar_events();
            // after_present may have just resumed the first gameplay frame
            // after load. Wait for its minimap draw before comparing it.
            if actual.last_advanced_frame < expected.last_advanced_frame {
                return Ok(false);
            }
            ensure!(
                actual == *expected,
                "first radar redraw changed the retained alert state: actual={actual:?}, expected={expected:?}"
            );
            let visible = match_state
                .match_presentation
                .radar_anim
                .as_ref()
                .is_none_or(|radar| radar.is_minimap_visible());
            return Ok(
                visible && (self.target == OpeningTarget::RadarAlert || self.restored.is_some())
            );
        }
        let sim = &match_state
            .sim_runtime
            .runtime()
            .context("campaign opening has no installed runtime")?
            .simulation;
        if let OpeningTarget::TriggerTrace { tick, .. } = self.target {
            // A mission that ends first stops the trace on its outcome frame.
            return Ok(trace_outcome(match_state).is_some() || sim.session().tick() == tick);
        }
        let locked = sim.session().input_locked();
        let view = camera::saved_tactical_view(platform, renderer, screen, match_state, settings);
        Ok(self.saw_lock
            && match self.target {
                OpeningTarget::Locked => locked,
                OpeningTarget::CameraPan => mid_pan(&view),
                OpeningTarget::Flash => sim.entities().iter_sorted().any(|(id, entity)| {
                    entity.is_active()
                        && sim
                            .entities()
                            .flashing(id)
                            .is_some_and(|flashing| flashing.flashed())
                }),
                OpeningTarget::Arrows => sim.anims().any(|(_, anim)| anim.no_effects()),
                OpeningTarget::Unlocked | OpeningTarget::RealtimeUnlocked => {
                    self.saw_unlock && !locked
                }
                OpeningTarget::RestoreUnlocked => {
                    self.saw_unlock && !locked && self.restored.is_some()
                }
                OpeningTarget::LoadUnlockedWhileLocked => {
                    self.load_while_locked.is_some() && self.steps_after_load >= STEPS_AFTER_LOAD
                }
                OpeningTarget::AlliedTick(tick)
                | OpeningTarget::SovietTick(tick)
                | OpeningTarget::SovietNavy(tick)
                | OpeningTarget::SovietGroups(tick)
                | OpeningTarget::SovietFortresses(tick) => sim.session().tick() == tick,
                OpeningTarget::TimerRunning => sim.session().scenario_timer_view().is_some(),
                OpeningTarget::TimerExpired => {
                    self.saw_countdown && sim.session().scenario_timer_view().is_none()
                }
                OpeningTarget::RadarAlert
                | OpeningTarget::RadarRestored
                | OpeningTarget::TriggerTrace { .. } => unreachable!(),
            })
    }

    pub(super) fn after_present(&mut self, state: &mut AppState) -> Result<()> {
        if self.initial_runtime.is_none() {
            if self.target == OpeningTarget::RealtimeUnlocked {
                ensure!(
                    state.audio.sfx_player.is_some(),
                    "realtime opening requires audio output"
                );
            }
            self.initial_runtime = Some(if self.target == OpeningTarget::RealtimeUnlocked {
                installed_campaign_runtime_receipt(
                    &state.platform,
                    &state.renderer,
                    &state.frontend.screen,
                    &state.match_state,
                    &state.settings,
                )?
            } else {
                campaign_runtime_receipt(
                    &state.platform,
                    &state.renderer,
                    &state.frontend.screen,
                    &state.match_state,
                    &state.settings,
                )?
            });
            if let OpeningTarget::TriggerTrace { .. } = self.target {
                #[cfg(feature = "dev-overlays")]
                state
                    .match_state
                    .sim_runtime
                    .write_sim(SimWrite::Debug)
                    .context("trigger trace has no installed runtime")?
                    .simulation
                    .record_trigger_springs(true);
                #[cfg(not(feature = "dev-overlays"))]
                bail!("trigger traces need dev-overlays");
            }
            // A real pointer press before the first authored lock. Action46
            // must cancel its capture while preserving physical button state.
            if !matches!(
                self.target,
                OpeningTarget::RadarAlert
                    | OpeningTarget::RadarRestored
                    | OpeningTarget::TriggerTrace { .. }
            ) {
                crate::app::input::dispatch::handle_mouse_input(
                    state,
                    MouseButton::Left,
                    ElementState::Pressed,
                );
            }
        }
        let rules = crate::app::shell_rules::active_rules(
            crate::app::shell_rules::RulesSource::of(
                state.frontend.shell_route,
                &state.frontend.screen,
            ),
            &state.shell_rules,
            &state.match_state.sim_runtime,
        );
        self.observe(
            &state.platform,
            &state.renderer,
            &state.frontend,
            &state.match_state,
            rules,
            &state.audio.sfx_player,
            &state.settings,
            state.config.high_terrain_building_lift(),
        )?;
        if let OpeningTarget::TriggerTrace { .. } = self.target {
            self.request_film_frames(state)?;
        }
        if let OpeningTarget::TriggerTrace {
            orders: TraceOrders {
                capture: Some(_), ..
            },
            ..
        } = self.target
        {
            // The capture orders are followed on every frame, the last one
            // included: the readback below returns before the capture block
            // runs, and a capture that landed on the final frame still has
            // to be in the receipt.
            self.note_capture_progress(state);
        }
        if matches!(
            self.target,
            OpeningTarget::RadarAlert | OpeningTarget::RadarRestored
        ) {
            self.capture_radar_load(state)?;
            if self.saved_radar.is_some() {
                return Ok(());
            }
        }
        let locked = crate::app::input::campaign_input::is_locked(&state.match_state);
        let probes = !matches!(
            self.target,
            OpeningTarget::RadarAlert
                | OpeningTarget::RadarRestored
                | OpeningTarget::TriggerTrace { .. }
        );
        if probes && locked && self.lock_probe.is_none() {
            self.lock_probe = Some(probe_arrow_edge(state, true)?);
            self.locked_mouse_probe = Some(probe_locked_mouse_edges(state)?);
        } else if probes && self.saw_unlock && !locked && self.unlock_probe.is_none() {
            self.unlock_probe = Some(probe_arrow_edge(state, false)?);
            self.unlocked_mouse_probe = Some(probe_unlocked_mouse_edges(state)?);
        }
        // Readback is submitted before this hook. Keep its receipt on the
        // exact state that was drawn, including the first unlocked frame.
        if self.ready(
            &state.platform,
            &state.renderer,
            &state.frontend.screen,
            &state.match_state,
            &state.settings,
        )? {
            return Ok(());
        }
        if self.target == OpeningTarget::RealtimeUnlocked {
            return Ok(());
        }
        if matches!(self.target, OpeningTarget::SovietNavy(_)) && self.saw_unlock && !locked {
            self.issue_naval_orders(&mut state.match_state.sim_runtime)?;
        }
        if matches!(
            self.target,
            OpeningTarget::SovietGroups(_) | OpeningTarget::SovietFortresses(_)
        ) && !locked
        {
            let rules_source = crate::app::shell_rules::RulesSource::of(
                state.frontend.shell_route,
                &state.frontend.screen,
            );
            self.issue_campaign_encounter_orders(
                &state.platform,
                &state.renderer,
                &state.frontend,
                &mut state.match_state,
                rules_source,
                &state.shell_rules,
                &state.settings,
            )?;
        }
        // The first simulation tick can publish the briefing's input lock.
        // Let it commit before the trace sends any player orders.
        let (push, capture, march) = match &self.target {
            OpeningTarget::TriggerTrace { orders, .. } => {
                (orders.push, orders.capture, orders.march)
            }
            _ => (None, None, None),
        };
        // The plan's own mid-mission save and load: the ordinary production
        // save, then the ordinary Esc-menu load, before this tick's orders.
        if matches!(self.target, OpeningTarget::TriggerTrace { .. })
            && !locked
            && self.save_round_trip.is_none()
            && let Some(at) = self.save_at
            && state
                .match_state
                .sim_runtime
                .runtime()
                .is_some_and(|runtime| runtime.simulation.session().tick() >= at)
        {
            self.save_and_reload(state, at)?;
        }
        if let OpeningTarget::TriggerTrace { orders, .. } = self.target
            && !locked
            && (push.is_some() || capture.is_some() || march.is_some())
            && state
                .match_state
                .sim_runtime
                .runtime()
                .is_some_and(|runtime| runtime.simulation.session().tick() > 0)
        {
            let rules_source = crate::app::shell_rules::RulesSource::of(
                state.frontend.shell_route,
                &state.frontend.screen,
            );
            if let Some(cell) = orders.c4 {
                let tick = state
                    .match_state
                    .sim_runtime
                    .runtime()
                    .map(|runtime| runtime.simulation.session().tick());
                if tick.is_some_and(|tick| tick >= orders.c4_after.unwrap_or(0)) {
                    self.issue_trace_c4(state, cell)?;
                    self.note_c4_progress(state);
                }
            }
            self.issue_trace_push_orders(
                &mut state.match_state,
                rules_source,
                &state.shell_rules,
            )?;
            self.issue_trace_march_orders(
                &mut state.match_state,
                rules_source,
                &state.shell_rules,
            )?;
            self.note_march_progress(&state.match_state);
            if let Some((cells, len)) = orders.attack {
                let tick = state
                    .match_state
                    .sim_runtime
                    .runtime()
                    .map(|runtime| runtime.simulation.session().tick());
                if tick.is_some_and(|tick| tick >= orders.attack_after.unwrap_or(0)) {
                    self.issue_trace_attack(state, &cells[..len as usize])?;
                }
            }
            if !self.train.is_empty() {
                let mut sounds = crate::app::ui_sound::UiSounds::default();
                // A plan without an interval plays the batch once. A plan
                // with one plays it again on every interval, so a base the
                // map builds later still gets the order.
                let tick = state
                    .match_state
                    .sim_runtime
                    .runtime()
                    .map(|runtime| runtime.simulation.session().tick());
                let due = match (self.train_tick, self.train_every) {
                    (None, _) => true,
                    (Some(last), Some(every)) => {
                        tick.is_some_and(|tick| tick >= last.saturating_add(every))
                    }
                    (Some(_), None) => false,
                };
                // Without a tick there is no interval to count, so the batch
                // waits for one instead of going out on every frame.
                if due && tick.is_some() {
                    self.train_tick = tick;
                    for (type_id, count) in self.train.clone() {
                        let queued = crate::app::input::commands::queue_build_by_type(
                            &state.platform,
                            &state.renderer,
                            &state.diag,
                            &state.frontend,
                            &mut state.match_state,
                            rules_source,
                            &state.shell_rules,
                            &state.strings,
                            &mut sounds,
                            &state.settings,
                            &type_id,
                            count,
                        );
                        // The input queue is bounded, so a batch can come up
                        // short. The receipt says what was asked for and what
                        // was accepted, so a missing copy is never silent.
                        self.train_orders.push(json!({
                            "tick": self.train_tick,
                            "type": type_id,
                            "requested": count,
                            "queued": queued,
                        }));
                    }
                }
            }
            if let Some((cells, len)) = orders.capture {
                self.issue_trace_capture(state, &cells[..len as usize])?;
            }
            self.issue_trace_superweapon(state)?;
        }
        if matches!(
            self.target,
            OpeningTarget::TimerRunning | OpeningTarget::TimerExpired
        ) && self.saw_unlock
            && !locked
            && self.timer_action_replay.is_none()
        {
            self.replay_timer_actions(&mut state.match_state.sim_runtime)?;
            let rules = crate::app::shell_rules::active_rules(
                crate::app::shell_rules::RulesSource::of(
                    state.frontend.shell_route,
                    &state.frontend.screen,
                ),
                &state.shell_rules,
                &state.match_state.sim_runtime,
            );
            self.observe(
                &state.platform,
                &state.renderer,
                &state.frontend,
                &state.match_state,
                rules,
                &state.audio.sfx_player,
                &state.settings,
                state.config.high_terrain_building_lift(),
            )?;
        }
        if self.target == OpeningTarget::RestoreUnlocked
            && self.restored.is_none()
            && mid_pan(&camera::saved_tactical_view(
                &state.platform,
                &state.renderer,
                &state.frontend.screen,
                &state.match_state,
                &state.settings,
            ))
        {
            state
                .persistence
                .isolate_capture_saves(&self.save_directory)
                .context("create isolated campaign capture save directory")?;
            let before = camera::saved_tactical_view(
                &state.platform,
                &state.renderer,
                &state.frontend.screen,
                &state.match_state,
                &state.settings,
            );
            let depth = state.match_state.input.cursor_visibility.level();
            let saved_runtime = installed_campaign_runtime_receipt(
                &state.platform,
                &state.renderer,
                &state.frontend.screen,
                &state.match_state,
                &state.settings,
            )?;
            let path = crate::app::persistence::commands::save_game(
                &state.platform,
                &state.renderer,
                &state.frontend.screen,
                &mut state.match_state,
                &state.persistence,
                &state.settings,
                &state.audio,
                &state.diag,
                &state.process_assets,
                "SOV01 opening pan",
                None,
            )
            .context("save through ordinary production command")?;
            let saved_bytes = std::fs::read(&path).context("read saved capture bytes")?;
            crate::app::persistence::commands::try_load_save_file(state, &path)
                .context("load through ordinary prepared-load/commit owners")?;
            let after = camera::saved_tactical_view(
                &state.platform,
                &state.renderer,
                &state.frontend.screen,
                &state.match_state,
                &state.settings,
            );
            ensure!(
                before == after,
                "ordinary load changed the retained pan trajectory"
            );
            ensure!(
                state.match_state.input.cursor_visibility.level() == depth,
                "ordinary load changed outgoing cursor display depth"
            );
            let loaded_runtime = installed_campaign_runtime_receipt(
                &state.platform,
                &state.renderer,
                &state.frontend.screen,
                &state.match_state,
                &state.settings,
            )?;
            ensure!(
                saved_runtime["tick"] == loaded_runtime["tick"]
                    && saved_runtime["binary_frame"] == loaded_runtime["binary_frame"],
                "ordinary load changed the saved simulation frame"
            );
            self.restored = Some(json!({
                "path": path, "byte_length": saved_bytes.len(),
                "sha256": crate::util::sha256::sha256_hex(&saved_bytes),
                "view_before": before, "view_after": after,
                "cursor_depth_before": depth,
                "cursor_depth_after": state.match_state.input.cursor_visibility.level(),
                "saved_runtime": saved_runtime, "loaded_runtime": loaded_runtime,
                "rng_limit": "LoadScenario resets Scenario RNG; Main and MapGen are retained by their existing owners",
                "format": "VERA snapshot; native SAV wire compatibility is not claimed",
            }));
            let rules = crate::app::shell_rules::active_rules(
                crate::app::shell_rules::RulesSource::of(
                    state.frontend.shell_route,
                    &state.frontend.screen,
                ),
                &state.shell_rules,
                &state.match_state.sim_runtime,
            );
            self.observe(
                &state.platform,
                &state.renderer,
                &state.frontend,
                &state.match_state,
                rules,
                &state.audio.sfx_player,
                &state.settings,
                state.config.high_terrain_building_lift(),
            )?;
        }
        if self.target == OpeningTarget::LoadUnlockedWhileLocked {
            self.drive_load_while_locked(state)?;
        }
        let limit = self.target.step_limit();
        ensure!(
            self.steps.len() < limit,
            "campaign opening did not reach {:?} within {limit} production steps",
            self.target
        );
        let receipt = match crate::app::match_runtime::sim_tick::advance_in_game_runtime_exact_step(
            state,
        ) {
            Ok(receipt) => receipt,
            Err(error) => {
                // A mission that ends inside the traced window admits its
                // result on a frame native does not commit: Main_Tick
                // (0x0055DE4F..0x0055DEC8) skips commit and deferred
                // destruction while the outcome waits. The trace stops on
                // that outcome frame instead of failing the step.
                let stops = state
                    .match_state
                    .sim_runtime
                    .runtime()
                    .map(|runtime| {
                        let sim = &runtime.simulation;
                        trace_stops_on_outcome_frame(
                            &self.target,
                            &error,
                            sim,
                            local_owner(sim, &state.match_state),
                        )
                    })
                    .unwrap_or(false);
                if !stops {
                    log::error!(
                        "trigger trace step failed: error={error} outcome={:?} pending_wait={:?}",
                        trace_outcome(&state.match_state),
                        state
                            .match_state
                            .sim_runtime
                            .runtime()
                            .map(|runtime| runtime.simulation.pending_outcome_wait())
                    );
                    return Err(error).context("advance exact ordinary campaign production frame");
                }
                let (tick, binary_frame) = installed_frame(&state.match_state.sim_runtime)?;
                self.collect_trigger_trace(state)?;
                let rules = crate::app::shell_rules::active_rules(
                    crate::app::shell_rules::RulesSource::of(
                        state.frontend.shell_route,
                        &state.frontend.screen,
                    ),
                    &state.shell_rules,
                    &state.match_state.sim_runtime,
                );
                self.observe(
                    &state.platform,
                    &state.renderer,
                    &state.frontend,
                    &state.match_state,
                    rules,
                    &state.audio.sfx_player,
                    &state.settings,
                    state.config.high_terrain_building_lift(),
                )?;
                self.outcome_frame = Some(json!({
                    "outcome": trace_outcome(&state.match_state),
                    "tick": tick,
                    "binary_frame": binary_frame,
                    // The frame that admitted the result never commits: the
                    // session's counters still show the frame before it.
                    "admitting_tick": tick.saturating_add(1),
                    "stop": "the mission's result was admitted inside the traced window",
                }));
                return Ok(());
            }
        };
        // A load installs another frame; the next step starts exactly there.
        let expected = self.loaded_frame.take().or_else(|| {
            self.steps
                .last()
                .map(|previous| (previous.tick_after, previous.binary_frame_after))
        });
        if let Some((tick, binary_frame)) = expected {
            ensure!(
                tick == receipt.tick_before && binary_frame == receipt.binary_frame_before,
                "campaign capture lost its contiguous runtime frame sequence"
            );
        }
        self.steps.push(receipt);
        self.collect_trigger_trace(state)?;
        let rules = crate::app::shell_rules::active_rules(
            crate::app::shell_rules::RulesSource::of(
                state.frontend.shell_route,
                &state.frontend.screen,
            ),
            &state.shell_rules,
            &state.match_state.sim_runtime,
        );
        self.observe(
            &state.platform,
            &state.renderer,
            &state.frontend,
            &state.match_state,
            rules,
            &state.audio.sfx_player,
            &state.settings,
            state.config.high_terrain_building_lift(),
        )?;
        Ok(())
    }

    /// Take the trigger trace the runtime recorded since the last collection.
    #[cfg(feature = "dev-overlays")]
    fn collect_trigger_trace(&mut self, state: &mut AppState) -> Result<()> {
        if !matches!(self.target, OpeningTarget::TriggerTrace { .. }) {
            return Ok(());
        }
        let sim = &mut state
            .match_state
            .sim_runtime
            .write_sim(SimWrite::Debug)
            .context("trigger trace lost its runtime")?
            .simulation;
        let (springs, events) = sim.take_trigger_trace();
        self.trigger_springs
            .extend(springs.into_iter().map(|spring| json!(spring)));
        self.trigger_events
            .extend(events.into_iter().map(|event| json!(event)));
        Ok(())
    }

    /// Without the overlay the runtime records no trigger trace at all, and
    /// the capture has already refused the trigger trace itself.
    #[cfg(not(feature = "dev-overlays"))]
    fn collect_trigger_trace(&self, _state: &mut AppState) -> Result<()> {
        Ok(())
    }

    fn capture_radar_load(&mut self, state: &mut AppState) -> Result<()> {
        if self.saved_radar.is_some() {
            return Ok(());
        }
        let Some(minimap) = state.match_state.match_presentation.minimap.as_ref() else {
            return Ok(());
        };
        let before = minimap.saved_radar_events();
        // SOV02's ordinary briefing: Action55 type5 at waypoint1=(80,58).
        // No radar request or gameplay order is injected by this capture.
        if !before.events.iter().any(|event| {
            event.event_type == crate::sim::radar::RadarEventType::EnemyObjectSensed
                && event.cell == (80, 58)
                && event.needs_draw
        }) {
            return Ok(());
        }
        self.saved_radar = Some(before.clone());
        if self.target == OpeningTarget::RadarAlert {
            return Ok(());
        }
        state
            .persistence
            .isolate_capture_saves(&self.save_directory)?;
        let ring_before = state
            .match_state
            .match_presentation
            .minimap
            .as_mut()
            .unwrap()
            .cycle_radar_event(Instant::now());
        ensure!(
            ring_before.is_some(),
            "authored alert did not enter the review ring"
        );
        let path = crate::app::persistence::commands::save_game(
            &state.platform,
            &state.renderer,
            &state.frontend.screen,
            &mut state.match_state,
            &state.persistence,
            &state.settings,
            &state.audio,
            &state.diag,
            &state.process_assets,
            "SOV02 live radar alert",
            None,
        )?;
        crate::app::persistence::commands::try_load_save_file(state, &path)?;
        let minimap = state
            .match_state
            .match_presentation
            .minimap
            .as_mut()
            .context("incoming saved radar")?;
        let after = minimap.saved_radar_events();
        ensure!(
            before == after,
            "ordinary load discarded saved radar alerts"
        );
        ensure!(
            minimap.cycle_radar_event(Instant::now()).is_none(),
            "load retained outgoing Spacebar history"
        );
        // The ordinary post-load frame refreshes House-derived radar
        // availability. Freezing before it leaves the newly installed radar
        // housing offline, even though its live alert array loaded correctly.
        let receipt =
            crate::app::match_runtime::sim_tick::advance_in_game_runtime_exact_step(state)?;
        let mut expected = crate::render::radar::ClientRadarEvents::from_saved(before.clone())?;
        expected.advance_to_frame(
            receipt.tick_after,
            &crate::app::shell_rules::active_rules(
                crate::app::shell_rules::RulesSource::of(
                    state.frontend.shell_route,
                    &state.frontend.screen,
                ),
                &state.shell_rules,
                &state.match_state.sim_runtime,
            )
            .context("restored radar rules")?
            .radar_event_config,
        );
        self.saved_radar = Some(expected.saved());
        self.steps.push(receipt);
        self.restored = Some(
            json!({"path":path,"radar_before":before,"radar_after_load":after,
            "ring_before":ring_before,"ring_after":null,
            "first_resumed_frame":receipt,
            "scope":"ordinary SOV02 briefing Action55 type5 at waypoint1; explicit campaign admission, no preceding mission completion; normal VERA save/load; first radar redraw checked separately"}),
        );
        Ok(())
    }

    #[cfg(feature = "dev-overlays")]
    fn replay_timer_actions(&mut self, sim_runtime: &mut SimHost) -> Result<()> {
        let runtime = sim_runtime
            .write_sim(SimWrite::Debug)
            .context("timer replay has no runtime")?;
        let sim = &mut runtime.simulation;
        let count = sim
            .dev_replay_scenario_timer_actions(&runtime.resources.rules, "0952F87C")
            .context("SOV01 has no parsed timer actions")?;
        ensure!(
            count == 3 && sim.session().scenario_timer_view() == Some((1800, "MISSION:TmeTimer")),
            "SOV01 timer replay differs from its retail actions"
        );
        self.timer_action_replay = Some(json!({
            "mode": "retail-timer-actions-after-opening-unlock", "trigger": "0952F87C",
            "action_count": count, "tick": sim.session().tick(),
            "binary_frame": sim.session().binary_frame(),
            "scope": "later time-machine/power/Jurassic objectives were not played; only timer actions27/23/103 were replayed",
        }));
        Ok(())
    }

    #[cfg(not(feature = "dev-overlays"))]
    fn replay_timer_actions(&mut self, _: &mut SimHost) -> Result<()> {
        anyhow::bail!("timer action replay requires dev-overlays")
    }

    /// Save before ALL01's first authored lock and again after its unlock,
    /// replay the opening from the first save, then load the unlocked save the
    /// way the Esc menu's Load does (`apply_saved_game_outcome`: open B5, load,
    /// close the menu) while the replayed lock holds.
    fn drive_load_while_locked(&mut self, state: &mut AppState) -> Result<()> {
        use crate::app::persistence::commands::{save_game, try_load_save_file};
        use crate::ui::pause_menu::InGameMenuState;
        if self.load_while_locked.is_some() {
            self.steps_after_load += 1;
            return Ok(());
        }
        let locked = crate::app::input::campaign_input::is_locked(&state.match_state);
        let Some(pre_lock) = self.pre_lock_save.clone() else {
            ensure!(
                !locked,
                "ALL01 locked input before its first presented frame"
            );
            state
                .persistence
                .isolate_capture_saves(&self.save_directory)
                .context("create isolated campaign capture save directory")?;
            let path = save_game(
                &state.platform,
                &state.renderer,
                &state.frontend.screen,
                &mut state.match_state,
                &state.persistence,
                &state.settings,
                &state.audio,
                &state.diag,
                &state.process_assets,
                "ALL01 before opening lock",
                None,
            )
            .context("save before the opening lock")?;
            self.pre_lock_save = Some(path);
            return Ok(());
        };
        let Some(unlocked) = self.unlocked_save.clone() else {
            if self.saw_unlock && !locked {
                let path = save_game(
                    &state.platform,
                    &state.renderer,
                    &state.frontend.screen,
                    &mut state.match_state,
                    &state.persistence,
                    &state.settings,
                    &state.audio,
                    &state.diag,
                    &state.process_assets,
                    "ALL01 after opening unlock",
                    None,
                )
                .context("save after the opening unlock")?;
                self.unlocked_save = Some(path);
                try_load_save_file(state, &pre_lock)
                    .context("replay the opening from the pre-lock save")?;
                self.loaded_frame = Some(installed_frame(&state.match_state.sim_runtime)?);
                let rules = crate::app::shell_rules::active_rules(
                    crate::app::shell_rules::RulesSource::of(
                        state.frontend.shell_route,
                        &state.frontend.screen,
                    ),
                    &state.shell_rules,
                    &state.match_state.sim_runtime,
                );
                self.observe(
                    &state.platform,
                    &state.renderer,
                    &state.frontend,
                    &state.match_state,
                    rules,
                    &state.audio.sfx_player,
                    &state.settings,
                    state.config.high_terrain_building_lift(),
                )?;
            }
            return Ok(());
        };
        let depth_before = state.match_state.input.cursor_visibility.level();
        if !locked || depth_before >= 0 {
            return Ok(());
        }
        let rules_source = crate::app::shell_rules::RulesSource::of(
            state.frontend.shell_route,
            &state.frontend.screen,
        );
        App::enter_in_game_menu_state(
            &mut state.platform,
            &state.config,
            &state.renderer,
            &mut state.shell_art,
            &mut state.frontend,
            &mut state.dialogs,
            &state.shell_layout,
            &mut state.match_state,
            rules_source,
            &state.shell_rules,
            &state.process_assets,
            &state.strings,
            &mut state.audio,
            &state.persistence,
            &mut state.settings,
            InGameMenuState::Menu,
        );
        try_load_save_file(state, &unlocked).context("load the unlocked save in the lock")?;
        let rules_source = crate::app::shell_rules::RulesSource::of(
            state.frontend.shell_route,
            &state.frontend.screen,
        );
        App::enter_in_game_menu_state(
            &mut state.platform,
            &state.config,
            &state.renderer,
            &mut state.shell_art,
            &mut state.frontend,
            &mut state.dialogs,
            &state.shell_layout,
            &mut state.match_state,
            rules_source,
            &state.shell_rules,
            &state.process_assets,
            &state.strings,
            &mut state.audio,
            &state.persistence,
            &mut state.settings,
            InGameMenuState::Closed,
        );
        self.loaded_frame = Some(installed_frame(&state.match_state.sim_runtime)?);
        let locked_after = crate::app::input::campaign_input::is_locked(&state.match_state);
        let depth_after = state.match_state.input.cursor_visibility.level();
        let rules = crate::app::shell_rules::active_rules(
            crate::app::shell_rules::RulesSource::of(
                state.frontend.shell_route,
                &state.frontend.screen,
            ),
            &state.shell_rules,
            &state.match_state.sim_runtime,
        );
        let cursor_targets_after = crate::app::input::cursor::CursorTargets::read(
            &state.config,
            &state.match_state,
            rules,
        );
        let rules_source = crate::app::shell_rules::RulesSource::of(
            state.frontend.shell_route,
            &state.frontend.screen,
        );
        let cursor_instances_after =
            crate::app::presentation::ui_overlays::build_software_cursor_instances(
                &state.platform,
                &state.config,
                &state.renderer,
                &state.shell_art,
                &state.frontend,
                &mut state.match_state,
                rules_source,
                &state.shell_rules,
                &state.settings,
                &cursor_targets_after,
            )
            .0
            .len();
        ensure!(
            !locked_after && depth_after == 0 && cursor_instances_after == 1,
            "the unlocked save loaded in the lock left the pointer hidden \
             (locked {locked_after}, depth {depth_after}, {cursor_instances_after} cursor sprites)"
        );
        self.load_while_locked = Some(json!({
            "depth_before": depth_before, "locked_after": locked_after,
            "depth_after": depth_after, "cursor_instances_after": cursor_instances_after,
            "right_drag_pans_after": probe_right_drag_pans(state),
        }));
        let rules = crate::app::shell_rules::active_rules(
            crate::app::shell_rules::RulesSource::of(
                state.frontend.shell_route,
                &state.frontend.screen,
            ),
            &state.shell_rules,
            &state.match_state.sim_runtime,
        );
        self.observe(
            &state.platform,
            &state.renderer,
            &state.frontend,
            &state.match_state,
            rules,
            &state.audio.sfx_player,
            &state.settings,
            state.config.high_terrain_building_lift(),
        )?;
        Ok(())
    }

    fn observe(
        &mut self,
        platform: &PlatformState,
        renderer: &RendererState,
        frontend: &FrontendState,
        match_state: &MatchState,
        rules: Option<&crate::rules::ruleset::RuleSet>,
        sfx_player: &Option<SfxPlayer>,
        settings: &RetailOptionsProfile,
        high_terrain: crate::render::locomotor_visual::HighTerrainLift,
    ) -> Result<()> {
        let facts = opening_observation(
            platform,
            renderer,
            frontend,
            match_state,
            rules,
            sfx_player,
            settings,
            high_terrain,
        )?;
        if self.target == OpeningTarget::RealtimeUnlocked {
            ensure!(
                facts["game_speed"] == 2,
                "ordinary campaign lost its native speed"
            );
            ensure!(
                facts["eva_event"].as_str().is_none_or(|event| !event.eq_ignore_ascii_case("EVA_PsychicDominatorDetected")),
                "unpowered SOV01 Dominator warning interrupted the opening"
            );
        }
        let locked = facts["input_locked"]
            .as_bool()
            .context("lock observation missing")?;
        self.saw_unlock |= self.saw_lock && !locked;
        self.saw_lock |= locked;
        self.saw_countdown |= !facts["scenario_timer"].is_null();
        if let OpeningTarget::TriggerTrace { .. } = self.target {
            return Ok(());
        }
        if !facts["scenario_timer"].is_null() {
            self.last_running_countdown = Some(json!({
                "tick": facts["tick"], "binary_frame": facts["binary_frame"],
                "timer": facts["scenario_timer"],
            }));
        }
        if matches!(
            self.target,
            OpeningTarget::SovietTick(_) | OpeningTarget::SovietNavy(_)
        ) && self.saw_unlock
            && facts["tick"].as_u64().is_some_and(|tick| tick % 120 != 0)
            && self
                .observations
                .last()
                .is_some_and(|last| last["input_locked"] == facts["input_locked"])
        {
            return Ok(());
        }
        // Simulation time is attached to changes; it does not make every
        // moving pixel or every countdown visit into a new observation row.
        let mut projection = facts.clone();
        projection
            .as_object_mut()
            .expect("observation object")
            .remove("tick");
        projection
            .as_object_mut()
            .expect("observation object")
            .remove("binary_frame");
        projection
            .as_object_mut()
            .expect("observation object")
            .remove("wall_ms");
        if let Some(timer) = projection["scenario_timer"].as_object_mut() {
            timer.remove("remaining");
        }
        projection["camera"]
            .as_object_mut()
            .expect("camera object")
            .remove("focus_progress_bits");
        projection["camera"]
            .as_object_mut()
            .expect("camera object")
            .remove("view_center_world_pixels");
        projection["camera"]
            .as_object_mut()
            .expect("camera object")
            .remove("last_ai_frame");
        for building in projection["building_receivers"]
            .as_array_mut()
            .expect("building observations")
        {
            for slot in building["anim_slots"]
                .as_array_mut()
                .expect("animation slot observations")
            {
                slot.as_object_mut().expect("slot object").remove("frame");
            }
        }
        for timer in projection["super_timers"]
            .as_array_mut()
            .expect("super timer observations")
        {
            timer
                .as_object_mut()
                .expect("timer object")
                .remove("remaining");
        }
        if self.previous_projection.as_ref() != Some(&projection) {
            self.previous_projection = Some(projection);
            self.observations.push(facts);
        }
        Ok(())
    }

    /// A bounded play input for the first retail objective. It uses the client
    /// command queue; damage, navigation, reinforcements and triggers remain
    /// entirely in the ordinary simulation.
    fn issue_naval_orders(&mut self, sim_runtime: &mut SimHost) -> Result<()> {
        use crate::sim::command::Command;
        let sim = &mut sim_runtime
            .write_sim(SimWrite::Debug)
            .context("naval runtime")?
            .simulation;
        let tick = sim.session().tick();
        if tick < 1100 || tick % 30 != 0 {
            return Ok(());
        }
        let viewer = sim.session().current_house().context("campaign player")?;
        let cells = sim
            .resolved_terrain()
            .map(crate::map::resolved_terrain::NativeCellQuery::isolated)
            .context("campaign terrain")?;
        let mut orders = Vec::new();
        for (id, actor) in sim.entities().iter_sorted() {
            if !actor.is_active()
                || actor.lifecycle.in_limbo()
                || sim.interner().resolve(actor.owner()) != "Russians"
                || actor.attack_target.target().is_some()
            {
                continue;
            }
            let kind = sim.interner().resolve(actor.type_ref());
            if !matches!(kind, "SUB" | "SQD" | "DRED") {
                continue;
            }
            let target = sim
                .entities()
                .iter_sorted()
                .filter(|(_, enemy)| enemy.is_active() && !enemy.lifecycle.in_limbo())
                .filter(|(_, enemy)| {
                    !crate::sim::vision::cell_is_shrouded(
                        sim.fog(),
                        &cells,
                        viewer,
                        (enemy.position.rx(), enemy.position.ry()),
                    )
                })
                .filter(|(_, enemy)| {
                    let owner = sim.interner().resolve(enemy.owner());
                    let ty = sim.interner().resolve(enemy.type_ref());
                    if kind == "DRED" {
                        owner == "Alliance" && ty == "GTGCAN"
                    } else {
                        owner == "Americans" && matches!(ty, "CARRIER" | "DEST")
                    }
                })
                .min_by_key(|(_, enemy)| {
                    let dx = i64::from(actor.position.rx()) - i64::from(enemy.position.rx());
                    let dy = i64::from(actor.position.ry()) - i64::from(enemy.position.ry());
                    dx * dx + dy * dy
                })
                .map(|(id, _)| id);
            if let Some(target_id) = target {
                orders.push(Command::Attack {
                    attacker_id: id,
                    target_id,
                });
            }
        }
        for order in orders {
            log::info!("SOV01 capture ordinary player order at {tick}: {order:?}");
            ensure!(
                crate::app::input::commands::schedule_command_in_sim(sim, "Russians", order)
                    .is_some(),
                "naval order rejected"
            );
        }
        Ok(())
    }

    /// Player input only. The stock map owns discovery, creation, recruitment,
    /// movement, damage and cleanup. No Tag or AI action is called here.
    fn issue_campaign_encounter_orders(
        &mut self,
        platform: &PlatformState,
        renderer: &RendererState,
        frontend: &FrontendState,
        match_state: &mut MatchState,
        rules_source: crate::app::shell_rules::RulesSource,
        shell_rules: &crate::app::shell_rules::ShellRules,
        settings: &RetailOptionsProfile,
    ) -> Result<()> {
        use crate::sim::combat::TargetKind;
        use crate::sim::command::Command;
        if self.group_orders.is_some() {
            return Ok(());
        }
        let (tick, owner, ids) = armed_player_units(
            match_state,
            crate::app::shell_rules::active_rules(
                rules_source,
                shell_rules,
                &match_state.sim_runtime,
            ),
            false,
        )?;
        if tick < 300 || ids.is_empty() {
            return Ok(());
        }
        let (target, group) = match self.target {
            OpeningTarget::SovietGroups(_) => ((141, 92), Some(0)),
            OpeningTarget::SovietFortresses(_) => ((112, 81), None),
            _ => unreachable!("encounter inputs require a selected stock encounter"),
        };
        if let Some(group) = group {
            ensure!(
                crate::app::input::commands::try_schedule_command(
                    match_state,
                    &owner,
                    Command::AssignControlGroup {
                        group,
                        entity_ids: ids.clone()
                    }
                )
                .is_some(),
                "group input rejected"
            );
        }
        for &entity_id in &ids {
            ensure!(
                crate::app::input::commands::try_schedule_command(
                    match_state,
                    &owner,
                    Command::AttackMove {
                        entity_id,
                        target: None,
                        destination: Some(TargetKind::Cell(target.0, target.1))
                    }
                )
                .is_some(),
                "attack-move input rejected"
            );
        }
        self.group_orders = Some(json!({"tick": tick, "owner": owner, "ids": ids,
            "requested_native_group": group, "attack_move_cell": target}));
        if group.is_some() {
            camera::center_camera_on_cell(
                platform,
                renderer,
                &frontend.screen,
                match_state,
                settings,
                target.0,
                target.1,
            );
        }
        Ok(())
    }

    /// The plan's mid-mission save and load: the ordinary production save and
    /// the ordinary Esc-menu load, on the same tick, so the plan carries on
    /// with the same world and its own orders.
    fn save_and_reload(&mut self, state: &mut AppState, at: u64) -> Result<()> {
        state
            .persistence
            .isolate_capture_saves(&self.save_directory)
            .context("create isolated campaign capture save directory")?;
        let tick_before = state
            .match_state
            .sim_runtime
            .runtime()
            .context("campaign runtime")?
            .simulation
            .session()
            .tick();
        let map_before = state.match_state.map_basic.name.clone();
        let path = crate::app::persistence::commands::save_game(
            &state.platform,
            &state.renderer,
            &state.frontend.screen,
            &mut state.match_state,
            &state.persistence,
            &state.settings,
            &state.audio,
            &state.diag,
            &state.process_assets,
            "Campaign trigger trace",
            None,
        )
        .context("save through the ordinary production command")?;
        crate::app::persistence::commands::try_load_save_file(state, &path)
            .context("load through the ordinary prepared-load/commit owners")?;
        let tick_after = state
            .match_state
            .sim_runtime
            .runtime()
            .context("campaign runtime after load")?
            .simulation
            .session()
            .tick();
        ensure!(
            tick_after == tick_before,
            "the ordinary load changed the traced tick ({tick_before} -> {tick_after})"
        );
        ensure!(
            state.match_state.map_basic.name == map_before,
            "the ordinary load changed the traced mission"
        );
        // The load installs a runtime whose trace recorder is cold, so every
        // tick past the save would be invisible. Start a fresh trace on the
        // installed runtime; its Init records the loaded state at this frame,
        // the only base a resumed replay can have.
        #[cfg(feature = "dev-overlays")]
        state
            .match_state
            .sim_runtime
            .write_sim(SimWrite::Debug)
            .context("reloaded campaign trace has no installed runtime")?
            .simulation
            .record_trigger_springs(true);
        #[cfg(not(feature = "dev-overlays"))]
        bail!("trigger traces need dev-overlays");
        // A load installs another frame; the next step starts exactly there.
        self.loaded_frame = Some(installed_frame(&state.match_state.sim_runtime)?);
        self.save_round_trip = Some(json!({
            "tick": at,
            "saved_tick": tick_before,
            "loaded_tick": tick_after,
            "path": path,
            "restored": state.match_state.startup.restored(),
        }));
        Ok(())
    }

    /// Trigger trace `-push-<X>-<Y>`: like a player sending the whole armed
    /// force, every armed unit attack-moves toward one Cell, again each game
    /// minute so new and idle units follow. Player input only.
    fn issue_trace_push_orders(
        &mut self,
        match_state: &mut MatchState,
        rules_source: crate::app::shell_rules::RulesSource,
        shell_rules: &crate::app::shell_rules::ShellRules,
    ) -> Result<()> {
        use crate::sim::combat::TargetKind;
        const PERIOD_TICKS: u64 = 900;
        // Engineers carry their own capture orders. The DefuseKit can make
        // them eligible for the armed group, whose attack-move replaces those orders.
        let reserve_engineers = matches!(
            self.target,
            OpeningTarget::TriggerTrace { orders, .. } if orders.capture.is_some()
        );
        let (tick, owner, mut ids) = armed_player_units(
            match_state,
            crate::app::shell_rules::active_rules(
                rules_source,
                shell_rules,
                &match_state.sim_runtime,
            ),
            reserve_engineers,
        )?;
        if let Some(order) = &self.c4_order
            && self.c4_carrier_is_planting(match_state, order)
        {
            // Refreshing the group's attack-move would cancel the planter's
            // order. The carrier rejoins the group once its sabotage is no
            // longer the mission it holds.
            ids.retain(|&id| id != order.planter);
        }
        if let Some(order) = &self.attack_order
            && let Some(runtime) = match_state.sim_runtime.runtime()
        {
            ids.retain(|&id| {
                let sim = &runtime.simulation;
                !order.targets.iter().any(|target| {
                    sim.entities()
                        .get(target.target)
                        .is_some_and(|entity| entity.is_ai_alive())
                        && holds_building_attack(sim, id, target.target)
                })
            });
        }
        let Some(cell) = self.trace_destination(tick) else {
            return Ok(());
        };
        let changed = self.push_destination != Some(cell);
        if ids.is_empty()
            || (!changed
                && self
                    .push_orders
                    .last()
                    .is_some_and(|&(last, _)| tick < last + PERIOD_TICKS))
        {
            return Ok(());
        }
        // The march is the player's own attack-move click: the receiver
        // filter the selection applies, and the producer that promotes the
        // move per object. A receiver the player may not order takes no
        // order.
        let orders = {
            let runtime = match_state
                .sim_runtime
                .runtime()
                .context("campaign runtime")?;
            let sim = &runtime.simulation;
            let rules = &runtime.resources.rules;
            sim.click_order_receivers(&ids, rules.ares())
                .into_iter()
                .map(|entity_id| {
                    crate::app::input::context_order::attack_move_click_command(
                        sim,
                        rules,
                        entity_id,
                        TargetKind::Cell(cell.0, cell.1),
                    )
                })
                .collect::<Vec<_>>()
        };
        let mut refused = 0usize;
        for command in orders {
            if crate::app::input::commands::try_schedule_command(match_state, &owner, command)
                .is_none()
            {
                refused += 1;
            }
        }
        self.push_destination = Some(cell);
        self.push_orders.push((tick, ids.len()));
        if refused > 0 {
            log::info!("push attack-move refused for {refused} receivers at tick {tick}");
        }
        Ok(())
    }

    /// Trigger trace `-march-<tick>-<X>-<Y>`: the player's own right-click
    /// on the ground, which native admits into ground the player has not
    /// spotted, where the attack-move the legs send is refused.
    fn issue_trace_march_orders(
        &mut self,
        match_state: &mut MatchState,
        rules_source: crate::app::shell_rules::RulesSource,
        shell_rules: &crate::app::shell_rules::ShellRules,
    ) -> Result<()> {
        use crate::sim::combat::TargetKind;
        const PERIOD_TICKS: u64 = 900;
        let OpeningTarget::TriggerTrace { orders, .. } = &self.target else {
            return Ok(());
        };
        let Some((legs, count)) = &orders.march else {
            return Ok(());
        };
        // Engineers carry their own capture orders; the march keeps them.
        let reserve_engineers = orders.capture.is_some();
        let (tick, owner, ids) = armed_player_units(
            match_state,
            crate::app::shell_rules::active_rules(
                rules_source,
                shell_rules,
                &match_state.sim_runtime,
            ),
            reserve_engineers,
        )?;
        let Some(cell) = legs
            .iter()
            .take(*count as usize)
            .filter(|(at, _)| *at <= tick)
            .last()
            .map(|(_, cell)| *cell)
        else {
            return Ok(());
        };
        let changed = self.march_destination != Some(cell);
        if ids.is_empty()
            || (!changed
                && self
                    .march_orders
                    .last()
                    .is_some_and(|&(last, _)| tick < last + PERIOD_TICKS))
        {
            return Ok(());
        }
        let orders = {
            let runtime = match_state
                .sim_runtime
                .runtime()
                .context("campaign runtime")?;
            let sim = &runtime.simulation;
            let rules = &runtime.resources.rules;
            sim.click_order_receivers(&ids, rules.ares())
                .into_iter()
                .map(|entity_id| {
                    crate::app::input::context_order::plain_move_click_command(
                        sim,
                        rules,
                        entity_id,
                        TargetKind::Cell(cell.0, cell.1),
                    )
                })
                .collect::<Vec<_>>()
        };
        let mut refused = 0usize;
        for command in orders {
            if crate::app::input::commands::try_schedule_command(match_state, &owner, command)
                .is_none()
            {
                refused += 1;
            }
        }
        self.march_destination = Some(cell);
        self.march_orders.push((tick, ids.len()));
        // The sim applies the order on the next frame, so the probe waits a
        // frame and reads what the units do with it: their own mission and
        // the cell they stand on.
        self.march_pending = Some((tick, cell, ids.clone()));
        if refused > 0 {
            log::info!("march move refused for {refused} receivers at tick {tick}");
        }
        Ok(())
    }

    /// What the march order did to the units: the frame after the order, the
    /// units' own mission and where they stand.
    fn note_march_progress(&mut self, match_state: &MatchState) {
        let Some((tick, cell, ids)) = self.march_pending.take() else {
            return;
        };
        let Some(runtime) = match_state.sim_runtime.runtime() else {
            return;
        };
        let sim = &runtime.simulation;
        // The sim applies the order on the next tick, so the probe waits for
        // the tick after the order's own.
        if sim.session().tick() <= tick {
            self.march_pending = Some((tick, cell, ids));
            return;
        }
        let viewer = sim.session().current_house();
        let units = ids
            .iter()
            .filter_map(|id| {
                let entity = sim.entities().get(*id)?;
                Some(json!({
                    "id": entity.stable_id(),
                    "type": sim.interner().resolve(entity.type_ref()),
                    "cell": [entity.position.rx(), entity.position.ry()],
                    "mission": entity.mission.effective().known().map(|mission| format!("{mission:?}")),
                }))
            })
            .collect::<Vec<_>>();
        self.march_probe = Some(json!({
            "tick": tick,
            "destination": cell,
            "revealed": viewer.is_some_and(|viewer| {
                sim.fog().is_cell_revealed(viewer, cell.0, cell.1)
            }),
            "shrouded": viewer.map(|viewer| {
                match sim.clicked_cell_is_shrouded(viewer, cell) {
                    Ok(shrouded) => Value::Bool(shrouded),
                    Err(cause) => Value::String(cause),
                }
            }),
            "units": units,
        }));
    }

    /// Trigger trace `-film-<TICKS>`: the retail screenshot key, pressed on
    /// the interval the plan names. The pictures are the player's own view of
    /// the battle, taken by the ordinary screenshot path.
    fn request_film_frames(&mut self, state: &mut AppState) -> Result<()> {
        let Some(every) = self.film_every else {
            return Ok(());
        };
        let tick = {
            let runtime = state
                .match_state
                .sim_runtime
                .runtime()
                .context("campaign runtime")?;
            runtime.simulation.session().tick()
        };
        if tick % every != 0 || self.film_ticks.last() == Some(&tick) {
            return Ok(());
        }
        state.match_state.input.retail_screenshot_requested = true;
        self.film_ticks.push(tick);
        Ok(())
    }

    /// The cell the trace's armed force attacks toward. A plan that names
    /// legs moves the force along them: the last leg whose tick has come
    /// names the cell, and no order is sent before the first leg starts.
    /// A plan without legs keeps the push cell.
    fn trace_destination(&self, tick: u64) -> Option<(u16, u16)> {
        Self::destination_for(&self.target, tick)
    }

    /// The cell a trace's armed force attacks toward at a tick.
    fn destination_for(target: &OpeningTarget, tick: u64) -> Option<(u16, u16)> {
        let OpeningTarget::TriggerTrace { orders, .. } = target else {
            return None;
        };
        let Some((legs, count)) = &orders.legs else {
            return orders.push;
        };
        legs.iter()
            .take(*count as usize)
            .filter(|(at, _)| *at <= tick)
            .last()
            .map(|(_, cell)| *cell)
    }

    fn issue_trace_superweapon(&mut self, state: &mut AppState) -> Result<()> {
        use crate::app::input::commands::{
            PlaceAction, queue_super_weapon_click, special_place_type,
        };
        use crate::sim::superweapon::superweapon_views_for_owner;

        let OpeningTarget::TriggerTrace { orders, .. } = self.target else {
            return Ok(());
        };
        let Some((name, cell)) = orders.launch else {
            return Ok(());
        };
        let runtime = state
            .match_state
            .sim_runtime
            .runtime()
            .context("campaign runtime")?;
        let sim = &runtime.simulation;
        let rules = &runtime.resources.rules;
        let owner = sim.session().current_house().context("campaign player")?;
        let requested = name.as_str();
        // The rules reader resolves a section name without regard to case, so
        // the trace's own comparison follows it.
        let Some(sw_type) = rules.super_weapon(requested) else {
            self.launch.refusal = Some(format!("unknown superweapon {requested}"));
            return Ok(());
        };
        let views = superweapon_views_for_owner(sim, rules, &owner);
        let Some(view) = views.iter().find(|view| {
            sim.interner()
                .resolve(view.type_id)
                .eq_ignore_ascii_case(requested)
        }) else {
            if self.launch.issue_tick.is_none() {
                self.launch.refusal =
                    Some("the player has no active superweapon of this type".into());
            }
            return Ok(());
        };
        let type_id = view.type_id;
        let section = sim.interner().resolve(type_id).to_owned();
        // The charge timer the house holds for this super, read through the
        // shared projection the sidebar draws from.
        let timer = crate::sim::superweapon::super_timer_views(sim, rules)
            .into_iter()
            .find(|timer| timer.owner() == owner && timer.sw_type() == type_id);
        let charge = timer.map(|timer| timer.frames_left());
        let ready = view.is_ready;
        if self.launch.issue_tick.is_some() {
            // Observe charge changes separately from queuing the click.
            // A stock ClickFire restarts the timer at `0x006CBA72..0x006CBB8A`.
            self.launch.charge_now = charge;
            if self.launch.charge_change_tick.is_none()
                && (self
                    .launch
                    .charge_at_issue
                    .is_some_and(|before| charge.is_some_and(|now| now > before))
                    || (self.launch.ready_at_issue && !ready))
            {
                self.launch.charge_change_tick = Some(sim.session().tick());
            }
            return Ok(());
        }
        let tick = sim.session().tick();
        if orders.launch_after.is_some_and(|after| tick < after) {
            self.launch.refusal = Some("waiting for the requested tick".into());
            return Ok(());
        }
        if !view.can_fire || !view.is_online || !view.sidebar_enabled() {
            self.launch.refusal = Some("sidebar cameo is unavailable".into());
            return Ok(());
        }
        if !i16::try_from(cell.0)
            .ok()
            .zip(i16::try_from(cell.1).ok())
            .is_some_and(|cell| sim.map_cell_in_bounds(cell))
        {
            self.launch.refusal = Some(format!("target cell {cell:?} is off the map"));
            return Ok(());
        }
        let action = PlaceAction::Stock(sw_type.action.as_deref().unwrap_or("None"));
        if !special_place_type(rules, &section, action)
            .is_some_and(|resolved| resolved.eq_ignore_ascii_case(&section))
        {
            self.launch.refusal =
                Some("the stock click resolves to a different rule section".into());
            return Ok(());
        }
        // The tactical click's pointer gate (`0x006CEF80`) admits a Force
        // Shield only over an allied Building. The trace clicks a cell, so
        // the building on that cell is what the gate reads.
        if !crate::app::input::commands::super_weapon_cell_target_is_valid(
            &state.config,
            &state.match_state,
            Some(rules),
            &section,
            cell,
        ) {
            self.launch.refusal = Some("the type's pointer gate refuses this target".into());
            return Ok(());
        }
        let owner_text = sim.interner().resolve(owner).to_owned();
        if queue_super_weapon_click(&mut state.match_state, &owner_text, type_id, cell).is_some() {
            self.launch.issue_tick = Some(tick);
            self.launch.charge_at_issue = charge;
            self.launch.section = Some(section);
            self.launch.ready_at_issue = ready;
            self.launch.refusal = None;
        } else {
            self.launch.refusal = Some("the input queue refused the click".into());
        }
        Ok(())
    }

    /// Whether the C4 carrier still holds the sabotage order. The order is
    /// the carrier's mission 17 (`0x004C71F6`), which the simulation gives
    /// it when the queued command runs. Until then the command is still in
    /// the queue, and a marching order issued after it would cancel it, so
    /// the carrier stays out of the group for the queueing tick and the two
    /// after it. Once the mission is another one the order is over, refused
    /// or finished, and the carrier may march with the group again.
    fn c4_carrier_is_planting(&self, match_state: &MatchState, order: &C4Order) -> bool {
        use crate::sim::mission::MissionType;
        let Some(runtime) = match_state.sim_runtime.runtime() else {
            return false;
        };
        let tick = runtime.simulation.session().tick();
        if tick <= order.last_tick + 2 {
            return true;
        }
        runtime
            .simulation
            .entities()
            .get(order.planter)
            .is_some_and(|entity| {
                entity.mission.effective().raw() == MissionType::Sabotage as i32
                    // A charge still queued behind the carrier's own march is
                    // the carrier's order too: the group's attack-move would
                    // replace it.
                    || entity.mission.queued().raw() == MissionType::Sabotage as i32
            })
    }

    /// Queue the same Sabotage (mission 17) order as the building click at
    /// `0x004D7788`. The order itself comes from the ordinary click path, so
    /// it is refused where the click would refuse it: a building that cannot
    /// be C4'd, one that is invisible, and a friendly one that would need the
    /// force-fire modifier. The simulation owns walking, planting and
    /// detonation.
    ///
    /// The order is a queued mission: the click reaches
    /// `MissionClass::Queue_Mission @ 0x005B35E0` with the literal 0, so the
    /// queued selector is written without a promotion, and the carrier takes
    /// it when it stands still and the per-object AI promotes the queue.
    /// `InfantryClass::Enter_Idle_Mode @ 0x0051CBA0` assigns Guard or Move
    /// over a queued mission when the carrier's current mission ends, so an
    /// order given to a carrier that is still walking is lost with that
    /// mission. A carrier that already guards keeps the queued sabotage: that
    /// arm returns without queueing anything.
    fn issue_trace_c4(&mut self, state: &mut AppState, cell: (u16, u16)) -> Result<()> {
        use crate::map::entities::EntityCategory;
        use crate::sim::movement::locomotor::MovementLayer;

        let reveal = self.reveal;

        /// The click a player repeats: the order is given again once the
        /// charge's own period is over, so a charge that was lost with the
        /// mission it was queued behind is given again.
        const C4_REPEAT_TICKS: u64 = 150;
        let runtime = state
            .match_state
            .sim_runtime
            .runtime()
            .context("campaign runtime")?;
        let tick = runtime.simulation.session().tick();
        if let Some(order) = &self.c4_order
            && tick < order.last_tick + C4_REPEAT_TICKS
        {
            return Ok(());
        }
        let sim = &runtime.simulation;
        let rules = &runtime.resources.rules;
        let player = sim.session().current_house().context("campaign player")?;
        // The carrier of a sabotage order must be free: an order that
        // replaces a queued one or a walk in flight is not the click a
        // player makes.
        let mut refusal = "the player has no free sabotage carrier";
        let mut carrier = None;
        for (id, entity) in sim.entities().iter_sorted() {
            if !(entity.is_ai_alive()
                && !entity.lifecycle.in_limbo()
                && entity.owner() == player
                && entity.category() == EntityCategory::Infantry
                && rules
                    .object(sim.interner().resolve(entity.type_ref()))
                    .is_some_and(|object| object.c4))
            {
                continue;
            }
            if entity.navigation.nav_com().is_some() {
                refusal = "the sabotage carrier still walks somewhere";
                continue;
            }
            if entity.mission.queued() != MissionId::NONE {
                refusal = "the sabotage carrier has a queued order";
                continue;
            }
            carrier = Some(id);
            break;
        }
        let Some(planter) = carrier else {
            if self.c4_order.is_none() {
                self.c4_refusal = Some(refusal.into());
            }
            return Ok(());
        };
        let Some(target) = sim
            .occupancy()
            .first_building_on_layer(cell.0, cell.1, MovementLayer::Ground)
            .filter(|&id| {
                sim.entities()
                    .get(id)
                    .is_some_and(|entity| entity.is_ai_alive())
            })
        else {
            if self.c4_order.is_none() {
                self.c4_refusal = Some("no building stands on the cell the plan names".into());
            }
            return Ok(());
        };
        if plan_pick(&state.config, &state.match_state, Some(rules), reveal, cell) != Some(target) {
            if self.c4_order.is_none() {
                self.c4_refusal = Some("the tactical click did not pick this building".into());
            }
            return Ok(());
        }
        let owner = sim.interner().resolve(player).to_owned();
        let Some(command @ crate::sim::command::Command::PlantC4 { .. }) =
            crate::app::input::commands::normal_object_order(
                &state.match_state,
                Some(rules),
                planter,
                target,
            )
        else {
            if self.c4_order.is_none() {
                self.c4_refusal =
                    Some("the ordinary click would not order a sabotage on this building".into());
            }
            return Ok(());
        };
        if crate::app::input::commands::try_schedule_command(
            &mut state.match_state,
            &owner,
            command,
        )
        .is_some()
        {
            match &mut self.c4_order {
                Some(order) => {
                    order.last_tick = tick;
                    // A carrier that died is replaced by the next one the
                    // plan finds, so the order follows the carrier that
                    // holds it now.
                    order.planter = planter;
                    order.target = target;
                    order.cell = cell;
                    order.issues.push((tick, planter, target));
                }
                None => {
                    self.c4_order = Some(C4Order {
                        tick,
                        last_tick: tick,
                        planter,
                        target,
                        cell,
                        issues: vec![(tick, planter, target)],
                    });
                }
            }
            self.c4_refusal = None;
        } else if self.c4_order.is_none() {
            self.c4_refusal = Some("the input queue refused the order".into());
        }
        Ok(())
    }

    /// Sample the sabotage order's progress in the simulation.
    ///
    /// The order's own state lives in the simulation: the carrier's
    /// committed and queued missions, the destination it walks to, and the
    /// charge the building carries once it is planted. A sample every
    /// `C4_PROBE_INTERVAL` ticks shows whether the order was admitted at
    /// all, when it commenced, and what stopped it afterwards.
    fn note_c4_progress(&mut self, state: &AppState) {
        const C4_PROBE_INTERVAL: u64 = 10;
        /// The window right after the order is sampled every tick: the
        /// admission of the order and the frame it is lost on are both
        /// inside it.
        const C4_PROBE_DENSE_TICKS: u64 = 120;
        /// The window right after a repeated order is sampled every tick as
        /// well: a repeated order is a fresh admission.
        const C4_PROBE_REPEAT_DENSE_TICKS: u64 = 30;
        const C4_PROBE_SAMPLES: usize = 1200;
        let Some(order) = self.c4_order.as_ref() else {
            return;
        };
        if self.c4_probe.len() >= C4_PROBE_SAMPLES {
            return;
        }
        let Some(runtime) = state.match_state.sim_runtime.runtime() else {
            return;
        };
        let sim = &runtime.simulation;
        let tick = sim.session().tick();
        if tick < order.tick {
            return;
        }
        let since = tick - order.tick;
        let since_last = tick.saturating_sub(order.last_tick);
        let interval = if since < C4_PROBE_DENSE_TICKS || since_last < C4_PROBE_REPEAT_DENSE_TICKS {
            1
        } else {
            C4_PROBE_INTERVAL
        };
        if since % interval != 0 {
            return;
        }
        let planter = sim.entities().get(order.planter);
        let target = sim.entities().get(order.target);
        let rules = &runtime.resources.rules;
        let planter_type = planter.map(|entity| {
            let name = sim.interner().resolve(entity.type_ref()).to_owned();
            let object = rules.object(&name);
            json!({
                "name": name,
                "c4": object.is_some_and(|object| object.c4),
                "owner": sim.interner().resolve(entity.owner()).to_owned(),
            })
        });
        let target_type = target.map(|entity| {
            let name = sim.interner().resolve(entity.type_ref()).to_owned();
            let object = rules.object(&name);
            json!({
                "name": name,
                "can_c4": object.is_some_and(|object| object.can_c4),
                "invisible": object.is_some_and(|object| object.invisible_in_game),
                "owner": sim.interner().resolve(entity.owner()).to_owned(),
            })
        });
        self.c4_probe.push(json!({
            "tick": tick,
            "planter": planter.map(|entity| json!({
                "cell": [entity.position.rx(), entity.position.ry()],
                "health": entity.health.current(),
                "alive": entity.is_ai_alive(),
                "current": entity.mission.current().raw(),
                "queued": entity.mission.queued().raw(),
                "suspended": entity.mission.suspended().raw(),
                "nav_com": entity.navigation.nav_com(),
                "attack_target": entity.attack_target.target(),
                "doing": entity.infantry_deploy_doing(),
            })),
            "planter_id": order.planter,
            "target_id": order.target,
            "planter_type": planter_type,
            "target": target.map(|entity| json!({
                "alive": entity.is_ai_alive(),
                "health": entity.health.current(),
            })),
            "target_type": target_type,
        }));
    }

    /// Order the player's units to attack the buildings on the named cells.
    ///
    /// The order is the ordinary object click's `Command::Attack`, the same
    /// one the naval orders use: native lets a player name any enemy
    /// building, while the passive scan that finds a target on its own
    /// (`Greatest_Threat`) never offers an unarmed one. The units that
    /// already hold the order are left alone, so the trace repeats only the
    /// click a player repeats.
    ///
    /// Distribute the armed group across surviving target buildings. Resolve
    /// each order through the ordinary object action and reserve the current
    /// sabotage carrier, whose queued mission would be replaced by Attack.
    fn issue_trace_attack(&mut self, state: &mut AppState, cells: &[(u16, u16)]) -> Result<()> {
        use crate::sim::command::Command;
        use crate::sim::movement::locomotor::MovementLayer;

        let reveal = self.reveal;

        // The click a player repeats: the order is given again once the
        // march's period is over, not every frame.
        const ATTACK_REPEAT_TICKS: u64 = 900;
        let tick = state
            .match_state
            .sim_runtime
            .runtime()
            .context("campaign runtime")?
            .simulation
            .session()
            .tick();
        let (targets, probe) = {
            let runtime = state
                .match_state
                .sim_runtime
                .runtime()
                .context("campaign runtime")?;
            let sim = &runtime.simulation;
            let viewer = sim.session().current_house();
            let type_name = |id: Option<u64>| -> Value {
                id.and_then(|id| sim.entities().get(id))
                    .map(|entity| json!(sim.interner().resolve(entity.type_ref())))
                    .unwrap_or(Value::Null)
            };
            let mut targets = Vec::new();
            let mut probe = Vec::new();
            for &cell in cells {
                let building =
                    sim.occupancy()
                        .first_building_on_layer(cell.0, cell.1, MovementLayer::Ground);
                let picked = plan_pick(
                    &state.config,
                    &state.match_state,
                    Some(&runtime.resources.rules),
                    reveal,
                    cell,
                );
                let facts = |id: u64| {
                    sim.entities().get(id).map(|entity| PlanObject {
                        id,
                        alive: entity.is_ai_alive(),
                        structure: entity.category()
                            == crate::map::entities::EntityCategory::Structure,
                        own: Some(entity.owner()) == viewer,
                    })
                };
                let target =
                    plan_attack_target(building.and_then(&facts), picked.and_then(&facts));
                let duplicate = targets.iter().any(|(id, _, _)| Some(*id) == target);
                let reason = if building.is_none() && picked.is_none() {
                    "nothing on the cell"
                } else if target.is_none() {
                    "the object on the cell is not alive"
                } else if picked != target {
                    "the click does not pick this object"
                } else if duplicate {
                    "the cell names an object another cell already names"
                } else {
                    "admitted"
                };
                probe.push(json!({
                    "cell": cell,
                    "building": building,
                    "building_type": type_name(building),
                    "picked": picked,
                    "picked_type": type_name(picked),
                    "reason": reason,
                }));
                let Some(target) = target else {
                    continue;
                };
                if picked != Some(target) || duplicate {
                    continue;
                }
                let target_type = sim
                    .entities()
                    .get(target)
                    .map(|entity| sim.interner().resolve(entity.type_ref()).to_owned());
                targets.push((target, cell, target_type));
            }
            (targets, probe)
        };
        self.attack_probe = probe;
        if targets.is_empty() {
            return Ok(());
        }
        let reserve_engineers = matches!(
            self.target,
            OpeningTarget::TriggerTrace { orders, .. } if orders.capture.is_some()
        );
        let (_, owner, ids) = {
            let runtime = state
                .match_state
                .sim_runtime
                .runtime()
                .context("campaign runtime")?;
            armed_player_units(
                &state.match_state,
                Some(&runtime.resources.rules),
                reserve_engineers,
            )?
        };
        if let Some(order) = &self.attack_order
            && order
                .targets
                .iter()
                .map(|target| target.target)
                .eq(targets.iter().map(|target| target.0))
            && tick < order.tick + ATTACK_REPEAT_TICKS
        {
            return Ok(());
        }
        // The carrier of a sabotage order keeps it: the attack mission would
        // replace the queued Sabotage.
        let planter = self
            .c4_order
            .as_ref()
            .filter(|order| self.c4_carrier_is_planting(&state.match_state, order))
            .map(|order| order.planter);
        let mut attackers = vec![Vec::new(); targets.len()];
        let armed = ids.len();
        let mut already = 0usize;
        let mut no_order = 0usize;
        let mut refused = 0usize;
        for (index, id) in ids
            .into_iter()
            .filter(|id| Some(*id) != planter)
            .enumerate()
        {
            let held = {
                let runtime = state
                    .match_state
                    .sim_runtime
                    .runtime()
                    .context("campaign runtime")?;
                let sim = &runtime.simulation;
                targets
                    .iter()
                    .any(|&(target, _, _)| holds_building_attack(sim, id, target))
            };
            let found = if held {
                None
            } else {
                let runtime = state
                    .match_state
                    .sim_runtime
                    .runtime()
                    .context("campaign runtime")?;
                targets
                    .iter()
                    .enumerate()
                    .cycle()
                    .skip(index % targets.len())
                    .take(targets.len())
                    .find_map(|(slot, &(target, _, _))| {
                        let command = crate::app::input::commands::normal_object_order(
                            &state.match_state,
                            Some(&runtime.resources.rules),
                            id,
                            target,
                        )?;
                        matches!(command, Command::Attack { .. }).then_some((slot, command))
                    })
            };
            let Some((slot, command)) = found else {
                if held {
                    already += 1;
                } else {
                    no_order += 1;
                }
                continue;
            };
            if crate::app::input::commands::try_schedule_command(
                &mut state.match_state,
                &owner,
                command,
            )
            .is_some()
            {
                attackers[slot].push(id);
            } else {
                refused += 1;
            }
        }
        self.attack_attempt = Some(json!({
            "tick": tick,
            "armed": armed,
            "already_attacking": already,
            "no_attack_order": no_order,
            "schedule_refused": refused,
            "scheduled": attackers.iter().map(Vec::len).sum::<usize>(),
        }));
        if attackers.iter().all(|attackers| attackers.is_empty()) {
            return Ok(());
        }
        self.attack_order = Some(TraceAttack {
            tick,
            targets: targets
                .into_iter()
                .zip(attackers)
                .map(
                    |((target, cell, target_type), attackers)| TraceAttackTarget {
                        target,
                        cell,
                        target_type,
                        attackers,
                    },
                )
                .collect(),
        });
        Ok(())
    }

    fn issue_trace_capture(&mut self, state: &mut AppState, cells: &[(u16, u16)]) -> Result<()> {
        use crate::map::entities::EntityCategory;
        use crate::sim::world::EngineerBuildingAction;

        let reveal = self.reveal;

        let runtime = state
            .match_state
            .sim_runtime
            .runtime()
            .context("campaign runtime")?;
        let sim = &runtime.simulation;
        let rules = &runtime.resources.rules;
        let player = sim.session().current_house().context("campaign player")?;
        // The receipt lists map objectives even before the player can pick
        // them. The click admission below gates the actual capture orders.
        let building_at = |(x, y)| {
            let id = sim.occupancy().first_building_on_layer(
                x,
                y,
                crate::sim::movement::locomotor::MovementLayer::Ground,
            )?;
            sim.entities()
                .get(id)
                .filter(|entity| entity.is_ai_alive())
                .map(|entity| (id, entity))
        };
        let tick = sim.session().tick();
        // The capture waits for the armed force to clear the way.
        if self.capture_after.is_some_and(|after| tick < after) {
            return Ok(());
        }
        // Every named cell is reported, so the receipt shows the whole
        // objective and not only the building the probe is after.
        let cell_observations = cells
            .iter()
            .map(|&cell| match building_at(cell) {
                Some((id, entity)) => json!({
                    "id": id,
                    "cell": cell,
                    "type": sim.interner().resolve(entity.type_ref()),
                    "owner": sim.interner().resolve(entity.owner()),
                    "visible": sim.fog().is_cell_visible(player, cell.0, cell.1),
                    "picked": plan_pick(
                        &state.config,
                        &state.match_state,
                        Some(rules),
                        reveal,
                        cell,
                    ),
                }),
                None => json!({"cell": cell, "building": Value::Null}),
            })
            .collect::<Vec<_>>();
        let mut probe = json!({"cells": cell_observations});
        // The capture list is worked in the order it was named: the first
        // building the player does not own is the next one.
        // A building an order already claims is not offered again, so a
        // running capture keeps its place in the list.
        let claimed: Vec<u64> = self
            .capture_in_flight
            .iter()
            .filter_map(|entry| self.capture_orders.get(entry.order))
            .map(|order| order.target)
            .collect();
        let target = next_capture_cell(cells, |cell| {
            building_at(cell).map(|(id, entity)| {
                (
                    id,
                    entity.owner() == player
                        || claimed.contains(&id)
                        || plan_pick(
                            &state.config,
                            &state.match_state,
                            Some(rules),
                            reveal,
                            cell,
                        ) != Some(id),
                )
            })
        });
        let in_flight = self.capture_in_flight.is_some();
        let engineers = || {
            sim.entities().iter_sorted().filter(|(_, entity)| {
                entity.is_ai_alive()
                    && entity.owner() == player
                    && entity.category() == EntityCategory::Infantry
                    && rules
                        .object(sim.interner().resolve(entity.type_ref()))
                        .is_some_and(|object| object.engineer)
            })
        };
        probe["engineers"] = json!(
            engineers()
                .map(|(id, entity)| {
                    json!({
                        "id": id,
                        "cell": [entity.position.rx(), entity.position.ry()],
                        "mission": format!("{:?}", entity.passive_acquire_mission()),
                    })
                })
                .collect::<Vec<_>>()
        );
        let engineer = if in_flight {
            None
        } else {
            target.and_then(|(target, _)| {
                engineers().find_map(|(id, entity)| {
                    (!entity.lifecycle.in_limbo()
                        && engineer_is_free(
                            entity.mission.current(),
                            entity.mission.queued(),
                            entity.mission.suspended(),
                        )
                        && sim.engineer_building_action(id, target, rules)
                            == Some(EngineerBuildingAction::Capture))
                    .then_some((
                        id,
                        entity.position.rx(),
                        entity.position.ry(),
                        entity.passive_acquire_mission(),
                    ))
                })
            })
        };
        // The engineer the probe watches is the one it ordered, or the one
        // that still carries an order.
        let watched = if in_flight {
            self.capture_in_flight.and_then(|entry| {
                let order = self.capture_orders.get(entry.order)?;
                sim.entities().get(order.engineer).map(|entity| {
                    (
                        order.engineer,
                        entity.position.rx(),
                        entity.position.ry(),
                        entity.passive_acquire_mission(),
                    )
                })
            })
        } else {
            engineer
        };
        let target_owner = target.and_then(|(id, _)| {
            sim.entities()
                .get(id)
                .map(|entity| sim.interner().resolve(entity.owner()).to_owned())
        });
        probe["target"] = match target {
            Some((id, cell)) => json!({"id": id, "cell": [cell.0, cell.1]}),
            None => Value::Null,
        };
        probe["engineer"] = match watched {
            Some((id, x, y, mission)) => json!({
                "id": id, "cell": [x, y], "mission": format!("{mission:?}")}),
            None => Value::Null,
        };
        let has_target = target.is_some();
        let has_engineer = engineer.is_some();
        let mut accepted = false;
        if let (Some((target, cell)), Some((engineer, x, y, _))) = (target, engineer) {
            let owner = sim.interner().resolve(player).to_owned();
            // The engineer's click must pick this building, and the
            // engineer must take an order at all. The capture order itself
            // carries the walk to the building.
            if crate::app::input::commands::picked_object_at_cell(
                &state.config,
                &state.match_state,
                Some(rules),
                cell,
            ) == Some(target)
                && let Some(command) = crate::app::input::context_order::capture_building_order(
                    sim, rules, engineer, target,
                )
            {
                accepted = crate::app::input::commands::try_schedule_command(
                    &mut state.match_state,
                    &owner,
                    command,
                )
                .is_some();
            }
            if accepted {
                let start_cell = (x, y);
                self.capture_in_flight = Some(CaptureInFlight {
                    order: self.capture_orders.len(),
                    carrying: false,
                });
                self.capture_orders.push(CaptureOrder {
                    tick,
                    engineer,
                    target,
                    cell,
                    completed: None,
                    start_cell,
                    last_cell: start_cell,
                    route: vec![(tick, start_cell)],
                    dropped: None,
                    health: Vec::new(),
                    threats: Vec::new(),
                });
            }
        }
        let waiting = if !has_target {
            "no named building is left to capture"
        } else if in_flight {
            "the named building's capture order is still running"
        } else if !has_engineer {
            "no engineer of the player waits for orders"
        } else if !accepted {
            "the capture order was refused"
        } else {
            "capture order issued"
        };
        probe["accepted"] = json!(accepted);
        probe["waiting"] = json!(waiting);
        if !in_flight {
            self.append_capture_log(
                tick,
                json!({
                    "engineer": probe["engineer"],
                    "target": probe["target"],
                    "target_owner": target_owner,
                    "waiting": waiting,
                }),
            );
        }
        self.capture_probe = Some(probe);
        Ok(())
    }

    fn append_capture_log(&mut self, tick: u64, mut entry: Value) {
        if self.capture_log.last().is_some_and(|last| {
            entry.as_object().is_some_and(|fields| {
                fields
                    .iter()
                    .all(|(key, value)| last.get(key) == Some(value))
            })
        }) {
            return;
        }
        entry["tick"] = json!(tick);
        self.capture_log.push(entry);
    }

    /// Update only the active attempt, including on the terminal frame.
    fn note_capture_progress(&mut self, state: &AppState) {
        let Some(mut in_flight) = self.capture_in_flight else {
            return;
        };
        let Some(runtime) = state.match_state.sim_runtime.runtime() else {
            return;
        };
        let sim = &runtime.simulation;
        let Some(player) = sim.session().current_house() else {
            return;
        };
        let Some(order) = self.capture_orders.get_mut(in_flight.order) else {
            return;
        };
        let tick = sim.session().tick();
        let target = sim.entities().get(order.target);
        let engineer = sim.entities().get(order.engineer);
        let mission = engineer.map(|entity| entity.passive_acquire_mission());
        // The walk's own state: the cell the engineer walks to, the steps
        // left in its route and the coordinate the building answers as a
        // navigation goal. They say whether the order kept a goal and
        // whether the route ran out before it.
        let walk_goal = engineer.and_then(|entity| {
            entity
                .locomotor
                .as_ref()
                .and_then(|locomotor| locomotor.walk_destination())
                .map(|cell| ((cell.x / 256) as u16, (cell.y / 256) as u16))
        });
        let steps_left = engineer.map(|entity| {
            entity
                .navigation
                .path_replay()
                .remaining_directions()
                .len()
        });
        let nav_goal = sim
            .navigation_target_coordinate(
                crate::sim::components::NavTargetRef::object(order.target),
                Some(order.engineer),
                &runtime.resources.rules,
            )
            .ok()
            .map(|coord| {
                (
                    (coord.x / 256) as i16 as u16,
                    (coord.y / 256) as i16 as u16,
                )
            });
        if let Some(entity) = engineer {
            order.last_cell = (entity.position.rx(), entity.position.ry());
            // The walk is the evidence for how the order ended: the route
            // shows the cells the engineer passed and the threats the
            // receipt names are the ones next to it when it was hit.
            if order
                .route
                .last()
                .is_none_or(|&(_, cell)| cell != order.last_cell)
            {
                order.route.push((tick, order.last_cell));
                if order.route.len() > 64 {
                    order.route.remove(0);
                }
            }
            // The engineer's health and the units next to it are the
            // evidence for how the order ended: infantry leave the world
            // at death, so the last reading is what killed them.
            let health = entity.health.current();
            if order.health.last().map(|&(_, value)| value) != Some(health) {
                order.health.push((tick, health));
                if order.health.len() > 12 {
                    order.health.remove(0);
                }
                order.threats = threats_near(sim, player, order.engineer, order.last_cell);
            }
        }
        let waiting = if target.is_some_and(|entity| entity.owner() == player) {
            order.completed = Some(tick);
            "the building changed hands"
        } else {
            // The engineer carries the order while it lives. The walk to the
            // building reports the mission the walk runs, not the capture
            // order, so only the engineer's own end ends the attempt.
            let dropped = match engineer {
                _ if target.is_none_or(|entity| !entity.is_ai_alive()) => {
                    Some("the building is gone")
                }
                None => Some("the engineer is gone"),
                Some(entity) if !entity.is_ai_alive() => Some("the engineer died"),
                Some(entity) if entity.owner() != player => Some("the engineer changed sides"),
                Some(entity) if entity.lifecycle.in_limbo() => Some("the engineer left the field"),
                Some(_) if mission == Some(MissionType::Capture) => {
                    in_flight.carrying = true;
                    None
                }
                Some(_)
                    if mission == Some(MissionType::None)
                        && tick.saturating_sub(order.tick) > CAPTURE_ORDER_GRACE_TICKS =>
                {
                    Some("the order never reached the engineer")
                }
                Some(_) => None,
            };
            order.dropped = dropped;
            dropped.unwrap_or("the named building's capture order is still running")
        };
        let entry = json!({
            "engineer": {
                "id": order.engineer,
                "cell": order.last_cell,
                "mission": mission.map(|mission| format!("{mission:?}")),
                "health": order.health.last().map(|&(_, value)| value),
                "walk_goal": walk_goal.map(|(x, y)| json!([x, y])),
                "steps_left": steps_left,
            },
            "target": {"id": order.target, "cell": order.cell},
            "nav_goal": nav_goal.map(|(x, y)| json!([x, y])),
            "target_owner": target.map(|entity| sim.interner().resolve(entity.owner())),
            "capture_mission": in_flight.carrying,
            "waiting": waiting,
        });
        self.capture_in_flight =
            (order.completed.is_none() && order.dropped.is_none()).then_some(in_flight);
        self.append_capture_log(tick, entry);
    }

    pub(super) fn receipt(
        &self,
        platform: &PlatformState,
        renderer: &RendererState,
        frontend: &FrontendState,
        match_state: &MatchState,
        rules: Option<&crate::rules::ruleset::RuleSet>,
        process_assets: &ProcessAssets,
        sfx_player: &Option<SfxPlayer>,
        settings: &RetailOptionsProfile,
        high_terrain: crate::render::locomotor_visual::HighTerrainLift,
    ) -> Result<Value> {
        ensure!(
            self.ready(platform, renderer, &frontend.screen, match_state, settings)?,
            "opening readback missed its selected checkpoint"
        );
        let mut receipt = json!({
            "target": self.target.phase(), "initial_runtime": self.initial_runtime,
            "exact_steps": self.steps, "observations": self.observations,
            "saw_lock": self.saw_lock, "saw_unlock": self.saw_unlock,
            "saw_countdown": self.saw_countdown,
            "last_running_countdown": self.last_running_countdown,
            "timer_action_replay": self.timer_action_replay,
            "locked_arrow_probe": self.lock_probe, "unlocked_arrow_probe": self.unlock_probe,
            "locked_mouse_probe": self.locked_mouse_probe,
            "unlocked_mouse_probe": self.unlocked_mouse_probe,
            "save_restore": self.restored, "current": opening_observation(platform, renderer, frontend, match_state, rules, sfx_player, settings, high_terrain)?,
            "retained_radar": self.saved_radar,
            "radar_display": match_state.match_presentation.radar_anim.as_ref()
                .map(|radar| json!({"phase": format!("{:?}", radar.phase()),
                    "minimap_visible": radar.is_minimap_visible()})),
            "pre_lock_save": self.pre_lock_save, "unlocked_save": self.unlocked_save,
            "load_while_locked": self.load_while_locked,
            "group_orders": self.group_orders,
            "requested_tick": match self.target { OpeningTarget::AlliedTick(tick) | OpeningTarget::SovietTick(tick) | OpeningTarget::SovietNavy(tick) | OpeningTarget::SovietGroups(tick) | OpeningTarget::SovietFortresses(tick) | OpeningTarget::TriggerTrace { tick, .. } => Some(tick), _ => None },
            "trigger_springs": self.trigger_springs,
            "trigger_events": self.trigger_events,
            "push_orders": self.push_orders,
            "outcome": trace_outcome(match_state),
            "outcome_frame": self.outcome_frame,
            "houses": if matches!(self.target, OpeningTarget::TriggerTrace { .. }) {
                Some(trace_houses(&match_state.sim_runtime)?)
            } else { None },
            "encounter_entities": if matches!(self.target, OpeningTarget::SovietTick(_) | OpeningTarget::SovietNavy(_) | OpeningTarget::SovietGroups(_) | OpeningTarget::SovietFortresses(_)) {
                let sim = &match_state.sim_runtime.runtime().context("encounter runtime")?.simulation;
                Some(sim.entities().iter_sorted().map(|(_, entity)| json!({
                    "id": entity.stable_id(), "type": sim.interner().resolve(entity.type_ref()),
                    "owner": sim.interner().resolve(entity.owner()), "active": entity.is_active(),
                    "limbo": entity.lifecycle.in_limbo(),
                    "cell": [entity.position.rx(), entity.position.ry()],
                    "health": entity.health.current(), "mission": format!("{:?}", entity.mission),
                    "group": entity.object_group(),
                    "target": format!("{:?}", entity.attack_target),
                    "spawn_manager": entity.spawn_manager(),
                })).collect::<Vec<_>>())
            } else { None },
            "aircraft_raster": if matches!(self.target, OpeningTarget::AlliedTick(_)) {
                Some(aircraft::observe(platform, renderer, frontend, match_state, rules, process_assets, settings, &self.save_directory)?)
            } else { None },
            "clock_domain": if self.target == OpeningTarget::RealtimeUnlocked {
                "ordinary wall-clock frame pacing and audio service"
            } else {
                "one exact production sim/app frame per presented game frame; audio/message service uses its ordinary wall clock"
            },
        });
        // Assigned after the object literal: one more entry field would push
        // the `json!` recursion past the crate's limit.
        receipt["save_reload"] = self.save_round_trip.clone().unwrap_or(Value::Null);
        if !self.capture_orders.is_empty() {
            let sim = &match_state
                .sim_runtime
                .runtime()
                .context("campaign runtime")?
                .simulation;
            let mut captures = Vec::new();
            for order in &self.capture_orders {
                let building = sim.entities().get(order.target);
                captures.push(json!({
                    "tick": order.tick,
                    "engineer_id": order.engineer,
                    "target_id": order.target,
                    "cell": [order.cell.0, order.cell.1],
                    "completed_tick": order.completed,
                    "engineer_start_cell": [order.start_cell.0, order.start_cell.1],
                    "engineer_last_cell": [order.last_cell.0, order.last_cell.1],
                    "route": order.route.iter().map(|&(tick, cell)| json!({"tick": tick, "cell": [cell.0, cell.1]})).collect::<Vec<_>>(),
                    "dropped": order.dropped,
                    "health": order.health.iter().map(|&(tick, value)| json!({"tick": tick, "value": value})).collect::<Vec<_>>(),
                    "threats": order.threats,
                    "final_owner": building.map(|entity| sim.interner().resolve(entity.owner())),
                    "type": building.map(|entity| sim.interner().resolve(entity.type_ref())),
                }));
            }
            receipt["captures"] = json!(captures);
            if let Some(last) = captures.last() {
                receipt["capture"] = last.clone();
            }
        }
        if let Some(probe) = &self.capture_probe {
            receipt["capture_probe"] = probe.clone();
        }
        if let OpeningTarget::TriggerTrace {
            orders:
                TraceOrders {
                    legs: Some((legs, count)),
                    ..
                },
            ..
        } = &self.target
        {
            receipt["push_legs"] = json!(
                legs.iter()
                    .take(*count as usize)
                    .map(|(at, cell)| json!({"tick": at, "cell": cell}))
                    .collect::<Vec<_>>()
            );
        }
        if !self.capture_log.is_empty() {
            receipt["capture_log"] = json!(self.capture_log);
        }
        if !self.film_ticks.is_empty() {
            receipt["film_ticks"] = json!(self.film_ticks);
        }
        if let OpeningTarget::TriggerTrace { orders, .. } = self.target
            && let Some((name, cell)) = orders.launch
        {
            // The status says what the trace did, not what the simulation
            // made of it: a charge that differs from the read at the issue
            // tick is an observation, and another trigger can reset the same
            // superweapon.
            let status = if self.launch.issue_tick.is_some() {
                "issued"
            } else {
                "not-launched"
            };
            receipt["superweapon_launch"] = json!({
                "type": name.as_str(),
                "section": self.launch.section,
                "cell": cell,
                "status": status,
                "issue_tick": self.launch.issue_tick,
                "charge_changed_tick": self.launch.charge_change_tick,
                "charge_at_issue": self.launch.charge_at_issue,
                "charge_now": self.launch.charge_now,
                "refusal": self.launch.refusal,
            });
        }
        if let OpeningTarget::TriggerTrace { orders, .. } = self.target
            && let Some(cell) = orders.c4
        {
            let sim = &match_state
                .sim_runtime
                .runtime()
                .context("campaign runtime")?
                .simulation;
            receipt["c4_order"] = self.c4_order.as_ref().map_or_else(
                || {
                    json!({
                        "cell": cell,
                        "issue_tick": null,
                        "refusal": self.c4_refusal,
                    })
                },
                |order| {
                    let planter = sim.entities().get(order.planter);
                    let target = sim.entities().get(order.target);
                    json!({
                        "cell": order.cell,
                        "issue_tick": order.last_tick,
                        "issue_ticks": order.issues.iter().map(|&(tick, _, _)| tick).collect::<Vec<_>>(),
                        "issues": order.issues.iter().map(|&(tick, planter, target)| json!({
                            "tick": tick,
                            "planter_id": planter,
                            "target_id": target,
                        })).collect::<Vec<_>>(),
                        "planter_id": order.planter,
                        "planter": planter.map(|entity| json!({
                            "type": sim.interner().resolve(entity.type_ref()),
                            "cell": [entity.position.rx(), entity.position.ry()],
                            "health": entity.health.current(),
                            "mission": format!("{:?}", entity.mission.current()),
                        })),
                        "target_id": order.target,
                        "target_type": target
                            .map(|entity| sim.interner().resolve(entity.type_ref())),
                        "target_alive": target.is_some_and(|entity| entity.is_ai_alive()),
                        "target_health": target.map(|entity| entity.health.current()),
                        "refusal": self.c4_refusal,
                    })
                },
            );
            if !self.c4_probe.is_empty() {
                receipt["c4_probe"] = json!(self.c4_probe);
            }
        }
        if let OpeningTarget::TriggerTrace { orders, .. } = self.target
            && let Some((cells, len)) = orders.attack
        {
            let cells = &cells[..len as usize];
            receipt["attack_order"] = self.attack_order.as_ref().map_or_else(
                || json!({"cells": cells, "issue_tick": null, "targets": []}),
                |order| {
                    json!({
                        "cells": cells,
                        "issue_tick": order.tick,
                        "targets": order.targets.iter().map(|target| json!({
                            "cell": target.cell,
                            "target_id": target.target,
                            "target_type": target.target_type,
                            "attackers": target.attackers,
                        })).collect::<Vec<_>>(),
                    })
                },
            );
            if !self.attack_probe.is_empty() {
                receipt["attack_probe"] = json!(self.attack_probe);
            }
            if let Some(attempt) = &self.attack_attempt {
                receipt["attack_attempt"] = attempt.clone();
            }
        }
        if !self.march_orders.is_empty() {
            receipt["march_orders"] = json!(self.march_orders);
        }
        if matches!(self.target, OpeningTarget::TriggerTrace { .. }) {
            let trace_sim = &match_state
                .sim_runtime
                .runtime()
                .context("campaign runtime")?
                .simulation;
            receipt["terrain"] = json!(terrain_ascii(trace_sim));
            // DIAGNOSTIC (temporary): signed cell levels and slope bytes for
            // the infantry height-step analysis of the amphibious C4 walk.
            if let Some(grid) = trace_sim.resolved_terrain() {
                let mut levels = Vec::with_capacity(grid.height() as usize);
                let mut slopes = Vec::with_capacity(grid.height() as usize);
                let mut zones = Vec::with_capacity(grid.height() as usize);
                for y in 0..grid.height() {
                    let (mut level_row, mut slope_row, mut zone_row) = (
                        Vec::with_capacity(grid.width() as usize),
                        Vec::with_capacity(grid.width() as usize),
                        Vec::with_capacity(grid.width() as usize),
                    );
                    for x in 0..grid.width() {
                        match grid.cell(x, y) {
                            Some(cell) => {
                                level_row.push(cell.level as i8);
                                slope_row.push(cell.slope_type);
                                // DIAGNOSTIC (temporary): reduced RecalcZoneType
                                // (0..7) for the exact movement-matrix lookup.
                                zone_row.push(cell.zone_type);
                            }
                            None => {
                                level_row.push(-1);
                                slope_row.push(0);
                                zone_row.push(7);
                            }
                        }
                    }
                    levels.push(level_row);
                    slopes.push(slope_row);
                    zones.push(zone_row);
                }
                receipt["terrain_levels"] = json!(levels);
                receipt["terrain_slopes"] = json!(slopes);
                receipt["terrain_zones"] = json!(zones);
            }
        }
        if let Some(probe) = &self.march_probe {
            receipt["march_probe"] = probe.clone();
        }
        if !self.film_ticks.is_empty() {
            receipt["film_ticks"] = json!(self.film_ticks);
        }
        if !self.train_orders.is_empty() {
            receipt["train_orders"] = json!(self.train_orders);
        }
        if matches!(
            self.target,
            OpeningTarget::TriggerTrace {
                orders: TraceOrders {
                    capture: Some(_),
                    ..
                },
                ..
            }
        ) {
            let sim = &match_state
                .sim_runtime
                .runtime()
                .context("campaign runtime")?
                .simulation;
            if let Some(player) = sim.session().current_house()
                && let Some(power) = sim.power_states().get(&player)
            {
                receipt["power"] = json!({
                    "house": sim.interner().resolve(player),
                    "output": power.total_output(),
                    "drain": power.total_drain(),
                    "low_power": power.is_low_power(),
                });
            }
        }
        Ok(receipt)
    }
}

fn installed_frame(sim_runtime: &SimHost) -> Result<(u64, u32)> {
    let session = &sim_runtime
        .runtime()
        .context("no installed runtime")?
        .simulation
        .session();
    Ok((session.tick(), session.binary_frame()))
}

fn mid_pan(view: &crate::sim::snapshot::SavedTacticalView) -> bool {
    let progress = f32::from_bits(view.focus_progress_bits);
    view.focus_rate_bits != 0 && (0.25..1.0).contains(&progress)
}

fn opening_observation(
    platform: &PlatformState,
    renderer: &RendererState,
    frontend: &FrontendState,
    match_state: &MatchState,
    rules: Option<&crate::rules::ruleset::RuleSet>,
    sfx_player: &Option<SfxPlayer>,
    settings: &RetailOptionsProfile,
    high_terrain: crate::render::locomotor_visual::HighTerrainLift,
) -> Result<Value> {
    let sim = &match_state
        .sim_runtime
        .runtime()
        .context("opening observation has no runtime")?
        .simulation;
    let viewer = crate::app::input::commands::preferred_local_owner_name(match_state)
        .and_then(|name| sim.interner().get(&name));
    // Read the same CellClass shroud owner as world drawing. Diagnostic misses
    // retain a separate Dummy, so observing a capture never changes the sim.
    let cells = sim
        .resolved_terrain()
        .map(crate::map::resolved_terrain::NativeCellQuery::isolated);
    let cell_shrouded = |cell| {
        viewer.zip(cells.as_ref()).map(|(viewer, cells)| {
            crate::sim::vision::cell_is_shrouded(sim.fog(), cells, viewer, cell)
        })
    };
    let mut active_types = std::collections::BTreeMap::<String, usize>::new();
    let mut flashing = Vec::new();
    let mut building_receivers = Vec::new();
    let mut aircraft = Vec::new();
    // Where the player's own units stand, so a receipt shows whether the
    // army reached the cells the plan ordered it to.
    let mut player_units = Vec::new();
    for (_, entity) in sim
        .entities()
        .iter_sorted()
        .filter(|(_, entity)| entity.is_active())
    {
        let name = sim.interner().resolve(entity.type_ref()).to_owned();
        *active_types.entry(name.clone()).or_default() += 1;
        if entity.category() == crate::map::entities::EntityCategory::Aircraft {
            aircraft.push(json!({
                "id": entity.stable_id(), "type": name,
                "cell": [entity.position.rx(), entity.position.ry()],
                "world_z": entity.position.exact_z_leptons(),
                "anchor": crate::render::locomotor_visual::screen_position(entity, high_terrain),
                "voxel": entity.is_voxel(),
                "display_layer": sim.display_layers().layer_of(entity.stable_id()).map(|layer| layer.index()),
                "crashing": entity.crash.is_crashing(),
                "health": entity.health.current(),
            }));
        }
        if entity.category() == crate::map::entities::EntityCategory::Structure {
            // Observe existing damage/power owners after exact production
            // frames; this must never substitute a receiver or recalculate power.
            building_receivers.push(json!({
                "id": entity.stable_id(), "type": name,
                "owner": sim.interner().resolve(entity.owner()),
                "cell": [entity.position.rx(), entity.position.ry()],
                "health": entity.health.current(),
                "estimated_health": sim
                    .entities()
                    .estimated_health(entity.stable_id())
                    .map_or(0, |h| h.get()),
                "sampled_power_health": entity.building_power_health_sample(),
                "damaged_mode": entity.building_art.damage_state_active(),
                "damage_smoke_system": entity.seldom.damage_smoke_system_id,
                "anim_slots": entity.building_art.anim_slots().iter().enumerate()
                    .filter_map(|(slot, id)| {
                        let id = (*id)?;
                        let anim = sim.anim(id)?;
                        Some(json!({"slot": slot, "id": id,
                            "type": sim.interner().resolve(anim.type_id()),
                            "frame": anim.runtime().current_frame,
                            "paused": anim.runtime().paused}))
                    }).collect::<Vec<_>>(),
                "house_power": sim.power_states().get(&entity.owner()).map(|power| json!({
                    "output": power.total_output(), "drain": power.total_drain(),
                    "low_power": power.is_low_power(),
                })),
            }));
        }
        if viewer.is_some_and(|viewer| entity.owner() == viewer)
            && entity.category() != crate::map::entities::EntityCategory::Structure
        {
            player_units.push(json!({
                "id": entity.stable_id(), "type": name,
                "cell": [entity.position.rx(), entity.position.ry()],
                "health": entity.health.current(),
            }));
        }
        if sim
            .entities()
            .flashing(entity.stable_id())
            .is_some_and(|flashing| flashing.flashed())
        {
            let cell = (entity.position.rx(), entity.position.ry());
            flashing.push(json!({"id": entity.stable_id(), "type": name,
                "cell": cell, "cell_shrouded": cell_shrouded(cell)}));
        }
    }
    let markers = sim
        .anims()
        .filter(|(_, anim)| anim.no_effects())
        .map(|(id, anim)| {
            let cell = (
                crate::util::lepton::lepton_to_cell_packed(anim.world_coord().x) as u16,
                crate::util::lepton::lepton_to_cell_packed(anim.world_coord().y) as u16,
            );
            json!({"id": id, "type": sim.interner().resolve(anim.type_id()),
            "coord": [anim.world_coord().x, anim.world_coord().y, anim.world_coord().z],
            "z_adjust": anim.z_adjust(), "cell": cell,
            "cell_shrouded": cell_shrouded(cell)})
        })
        .collect::<Vec<_>>();
    let teams = sim
        .team_script_vm()
        .teams_in_order()
        .map(|team| {
            json!({
                "id": team.id(), "type": team.team_type_id().map(|id| sim.interner().resolve(id)),
                "script": sim.interner().resolve(team.script_id()), "cursor": team.cursor(),
                "members": team.members().collect::<Vec<_>>(),
                "transports": team.members().filter_map(|id| {
                    let entity = sim.entities().get(id)?;
                    let cargo = entity.passenger_role().cargo()?;
                    Some(json!({"id": id, "cell": [entity.position.rx(), entity.position.ry()],
                        "passengers": cargo.passengers()}))
                }).collect::<Vec<_>>(),
            })
        })
        .collect::<Vec<_>>();
    let messages = match_state.match_presentation.message_list.messages().iter()
        .map(|message| json!({"text": message.text, "rgb": message.rgb, "deadline_ms": message.deadline_ms}))
        .collect::<Vec<_>>();
    Ok(json!({
        "tick": sim.session().tick(), "binary_frame": sim.session().binary_frame(),
        "input_locked": sim.session().input_locked(),
        "scenario_timer": sim.session().scenario_timer_view().map(|(remaining, caption)|
            json!({"remaining": remaining, "caption": caption})),
        "cursor_depth": match_state.input.cursor_visibility.level(),
        "camera": camera::saved_tactical_view(platform, renderer, &frontend.screen, match_state, settings),
        "camera_origin": [match_state.input.camera_x, match_state.input.camera_y],
        "fog_viewer": viewer.map(|viewer| sim.interner().resolve(viewer)),
        "active_types": active_types, "flashing": flashing, "no_effects_anims": markers,
        "building_receivers": building_receivers, "aircraft": aircraft,
        "player_units": player_units,
        "super_timers": rules.map(|rules|
            crate::sim::superweapon::super_timer_views(sim, rules).into_iter().map(|view|
                json!({"owner": sim.interner().resolve(view.owner()),
                    "type": sim.interner().resolve(view.sw_type()),
                    "remaining": view.frames_left(), "held": view.on_hold(),
                    "recharge": view.recharge_frames(), "place": view.place()}))
                .collect::<Vec<_>>()).unwrap_or_default(),
        "teams": teams, "messages": messages,
        "eva_active": sfx_player.as_ref().is_some_and(|sfx| sfx.voices_active()),
        "eva_event": sfx_player.as_ref().and_then(|sfx| sfx.current_eva_event()),
        "game_speed": sim.session().game_options().game_speed,
        "wall_ms": crate::app::match_runtime::frame_pacer::wall_clock_ms(),
    }))
}

/// Use the same literal-key entry point as a window event. A changed user
/// binding is reported rather than invoking its unrelated gameplay command.
fn probe_arrow_edge(state: &mut AppState, locked: bool) -> Result<Value> {
    let key = Key::Named(NamedKey::ArrowRight);
    let resolution = state.match_state.input.hotkey_bindings.resolve_event(
        &key,
        KeyLocation::Standard,
        state.match_state.input.hotkey_modifiers,
    );
    let Some(scroll_key) = hotkeys::fallback_scroll_key(resolution) else {
        return Ok(json!({"locked": locked, "custom_binding": true}));
    };
    for edge_state in [ElementState::Pressed, ElementState::Released] {
        keyboard::in_game_key_edge(
            state,
            keyboard::InGameKeyEdge {
                physical: KeyCode::ArrowRight,
                logical: &key,
                unmodified: &key,
                location: KeyLocation::Standard,
                state: edge_state,
                repeat: false,
                text: None,
            },
            false,
        );
        if edge_state.is_pressed() {
            ensure!(
                state.match_state.input.keys_held.contains(&scroll_key) == !locked,
                "ordinary arrow press admission differs from the Scenario lock"
            );
        }
    }
    ensure!(
        !state.match_state.input.keys_held.contains(&scroll_key),
        "ordinary arrow release retained its scroll latch"
    );
    Ok(json!({"locked": locked, "press_admitted": !locked,
        "release_cleared": true, "custom_binding": false}))
}

/// Ordinary pointer edges remain physical input even when6930A0 refuses the
/// tactical message. The native per-frame consumer692F30 reads live buttons
/// through54F5C0->53EC90; fast_scroll.json update_cases pins its priority.
fn probe_locked_mouse_edges(state: &mut AppState) -> Result<Value> {
    use crate::app::input::dispatch::handle_mouse_input;
    ensure!(
        state.match_state.input.tactical_mouse.left_held(),
        "authored lock discarded the pre-lock physical left press"
    );
    ensure!(
        !state.match_state.input.tactical_mouse.captured
            && !state.match_state.input.selection_state.is_band_box_active(),
        "authored lock retained the pre-lock tactical gesture"
    );
    handle_mouse_input(state, MouseButton::Left, ElementState::Released);
    ensure!(
        !state.match_state.input.tactical_mouse.left_held(),
        "physical left release during the input lock was discarded"
    );
    handle_mouse_input(state, MouseButton::Left, ElementState::Pressed);
    ensure!(
        state.match_state.input.tactical_mouse.left_held()
            && !state.match_state.input.tactical_mouse.captured,
        "locked left press must update physical state without taking capture"
    );
    handle_mouse_input(state, MouseButton::Right, ElementState::Pressed);
    ensure!(
        state.match_state.input.tactical_mouse.right_held()
            && !state.match_state.input.tactical_mouse.captured,
        "locked right press must update physical state without taking capture"
    );
    handle_mouse_input(state, MouseButton::Right, ElementState::Released);
    ensure!(
        !state.match_state.input.tactical_mouse.right_held(),
        "physical right release during the input lock was discarded"
    );
    Ok(
        json!({"pre_lock_capture_cancelled": true, "locked_release_cleared": true,
        "locked_press_recorded": true, "left_held_until_unlock": true,
        "locked_press_captured": false}),
    )
}

/// Whether an ordinary right drag over the battlefield requests a pan, that
/// is, whether the mouse reaches the tactical view.
fn probe_right_drag_pans(state: &mut AppState) -> bool {
    use crate::app::input::dispatch::{handle_cursor_moved_in_game, handle_mouse_input};
    let cursor = (
        state.match_state.input.cursor_x,
        state.match_state.input.cursor_y,
    );
    state.match_state.input.cursor_x = 200.0;
    state.match_state.input.cursor_y = 200.0;
    handle_cursor_moved_in_game(state);
    handle_mouse_input(state, MouseButton::Right, ElementState::Pressed);
    state.match_state.input.cursor_x = 280.0;
    handle_cursor_moved_in_game(state);
    let rules_source = crate::app::shell_rules::RulesSource::of(
        state.frontend.shell_route,
        &state.frontend.screen,
    );
    let pan = camera::poll_mouse_scroll(
        &state.platform,
        &state.renderer,
        &state.frontend,
        &mut state.match_state,
        rules_source,
        &state.shell_rules,
        &state.settings,
    );
    handle_mouse_input(state, MouseButton::Right, ElementState::Released);
    (
        state.match_state.input.cursor_x,
        state.match_state.input.cursor_y,
    ) = cursor;
    handle_cursor_moved_in_game(state);
    pan != (0.0, 0.0)
}

fn probe_unlocked_mouse_edges(state: &mut AppState) -> Result<Value> {
    use crate::app::input::dispatch::{handle_cursor_moved_in_game, handle_mouse_input};
    ensure!(
        state.match_state.input.tactical_mouse.left_held(),
        "physical left press did not survive until authored unlock"
    );
    let cursor = (
        state.match_state.input.cursor_x,
        state.match_state.input.cursor_y,
    );
    state.match_state.input.cursor_x = 200.0;
    state.match_state.input.cursor_y = 200.0;
    handle_cursor_moved_in_game(state);
    handle_mouse_input(state, MouseButton::Right, ElementState::Pressed);
    state.match_state.input.cursor_x = 240.0;
    handle_cursor_moved_in_game(state);
    let rules_source = crate::app::shell_rules::RulesSource::of(
        state.frontend.shell_route,
        &state.frontend.screen,
    );
    ensure!(
        camera::poll_mouse_scroll(
            &state.platform,
            &state.renderer,
            &state.frontend,
            &mut state.match_state,
            rules_source,
            &state.shell_rules,
            &state.settings,
        ) == (0.0, 0.0),
        "right drag panned despite the left button held across unlock"
    );
    handle_mouse_input(state, MouseButton::Right, ElementState::Released);
    handle_mouse_input(state, MouseButton::Left, ElementState::Released);
    handle_mouse_input(state, MouseButton::Right, ElementState::Pressed);
    state.match_state.input.cursor_x = 280.0;
    handle_cursor_moved_in_game(state);
    let rules_source = crate::app::shell_rules::RulesSource::of(
        state.frontend.shell_route,
        &state.frontend.screen,
    );
    let pan = camera::poll_mouse_scroll(
        &state.platform,
        &state.renderer,
        &state.frontend,
        &mut state.match_state,
        rules_source,
        &state.shell_rules,
        &state.settings,
    );
    ensure!(
        pan.0 != 0.0 || pan.1 != 0.0,
        "ordinary right drag remained blocked after physical releases"
    );
    handle_mouse_input(state, MouseButton::Right, ElementState::Released);
    ensure!(
        !state.match_state.input.tactical_mouse.captured
            && !state.match_state.input.tactical_mouse.left_held()
            && !state.match_state.input.tactical_mouse.right_held(),
        "pointer regression probe retained a physical button or capture"
    );
    (
        state.match_state.input.cursor_x,
        state.match_state.input.cursor_y,
    ) = cursor;
    handle_cursor_moved_in_game(state);
    Ok(json!({"held_left_blocks_right_pan": true,
        "released_buttons_admit_right_pan": true, "capture_released": true,
        "camera_request_committed": false}))
}

/// The current tick, the player's House name and the active, on-map units a
/// player would send: no buildings or harvesters, and no unarmed unit except
/// the demolition carrier, which carries no weapon but takes the plan's
/// orders like any other of the player's men.
///
/// `reserve_engineers` keeps the engineers out of the group: they carry the
/// plan's capture orders, and the group's attack-move would replace them.
fn holds_building_attack(sim: &Simulation, id: u64, target: u64) -> bool {
    sim.entities().get(id).is_some_and(|entity| {
        let attack = MissionId::from_known(MissionType::Attack);
        let queued = entity.mission.queued();
        (queued == attack || (queued == MissionId::NONE && entity.mission.effective() == attack))
            && entity.attack_target.target() == Some(crate::sim::combat::TargetKind::Entity(target))
    })
}

/// The object the plan's own click picks at the cell. A plan that reveals
/// may name a target the player has not spotted: the shroud gate of the
/// pick is lifted and the order stays the ordinary player order.
fn plan_pick(
    config: &crate::app::config::Config,
    match_state: &MatchState,
    rules: Option<&crate::rules::ruleset::RuleSet>,
    reveal: bool,
    cell: (u16, u16),
) -> Option<u64> {
    if reveal {
        crate::app::input::commands::picked_object_at_cell_ignoring_shroud(
            config,
            match_state,
            rules,
            cell,
        )
    } else {
        crate::app::input::commands::picked_object_at_cell(config, match_state, rules, cell)
    }
}

/// What the plan needs to know about an object on a named cell.
#[derive(Clone, Copy)]
struct PlanObject {
    id: u64,
    /// The object is still there and still has health.
    alive: bool,
    /// The object is a building.
    structure: bool,
    /// The player owns the object.
    own: bool,
}

/// The object a plan's cell names.
///
/// A building on the cell is the target. A cell with no building names the
/// unit the player's own click picked there, so a plan can order an attack
/// on a unit as well as on a building. The player's own objects are never
/// named.
fn plan_attack_target(building: Option<PlanObject>, picked: Option<PlanObject>) -> Option<u64> {
    if let Some(building) = building
        && building.alive
    {
        return Some(building.id);
    }
    let picked = picked?;
    if picked.alive && !picked.structure && !picked.own {
        return Some(picked.id);
    }
    None
}

fn armed_player_units(
    match_state: &MatchState,
    rules: Option<&crate::rules::ruleset::RuleSet>,
    reserve_engineers: bool,
) -> Result<(u64, String, Vec<u64>)> {
    let sim = &match_state
        .sim_runtime
        .runtime()
        .context("campaign runtime")?
        .simulation;
    let viewer = sim.session().current_house().context("campaign player")?;
    let rules = rules.context("campaign rules")?;
    let ids = sim
        .entities()
        .iter_sorted()
        .filter_map(|(id, actor)| {
            let object = rules.object(sim.interner().resolve(actor.type_ref()))?;
            (actor.owner() == viewer
                && actor.is_active()
                && !actor.lifecycle.in_limbo()
                && actor.category() != crate::map::entities::EntityCategory::Structure
                && !object.resource_gatherer
                && !(reserve_engineers && object.engineer)
                && (crate::sim::combat::combat_weapon::is_armed(
                    actor,
                    object,
                    sim.entities(),
                    rules,
                    sim.interner(),
                )
                    // A demolition carrier has no weapon, so the armed test
                    // alone drops the one man who carries the plan's charge.
                    // He marches with the rest: the march and the plant are
                    // the same player's orders.
                    || object.c4))
                .then_some(id)
        })
        .collect();
    Ok((
        sim.session().tick(),
        sim.interner().resolve(viewer).to_owned(),
        ids,
    ))
}

/// A trigger trace stops on the frame that admits the mission's result.
///
/// Native does not commit that frame: Main_Tick (0x0055DE4F..0x0055DEC8)
/// skips commit and deferred destruction while the outcome waits, so the
/// exact-step receipt cannot show the one tick it demands. Every other
/// capture still fails loudly on that frame, and so does every other
/// failure of the step.
fn trace_stops_on_outcome_frame(
    target: &OpeningTarget,
    error: &ExactStepError,
    sim: &Simulation,
    owner: Option<InternedId>,
) -> bool {
    if !matches!(target, OpeningTarget::TriggerTrace { .. }) {
        return false;
    }
    let Some(owner) = owner else {
        return false;
    };
    match error {
        // The frame that admits the result advances no tick. The House holds
        // the request it admitted, and the session routes the result once
        // the wait ends; either one says the mission's result is in.
        ExactStepError::TickDelta { actual: 0 } => {
            trace_outcome_for(sim, owner).is_some() || sim.pending_outcome_wait().is_some()
        }
        // The app left the in-game route, which it does once it routed the
        // result.
        ExactStepError::ScreenNotInGame => routed_outcome_for(sim, owner).is_some(),
        _ => false,
    }
}

/// The local House's owner id in the installed simulation.
fn local_owner(sim: &Simulation, match_state: &MatchState) -> Option<InternedId> {
    crate::app::input::commands::preferred_local_owner_name(match_state)
        .and_then(|name| sim.interner().get(&name))
}

/// The local House's campaign outcome, in whichever phase it is.
///
/// The session routes the result and keeps it; the House's own flag
/// describes the request it still holds. House4F8657 clears `Won` after the
/// Vox wait, so a House flag alone never shows a routed result.
fn trace_outcome(match_state: &MatchState) -> Option<&'static str> {
    let sim = &match_state.sim_runtime.runtime()?.simulation;
    let owner = local_owner(sim, match_state)?;
    trace_outcome_for(sim, owner)
}

/// The result the session routed for one owner.
///
/// This is the query the app routes the result with
/// (Main_Game 0x0048CE8A..0x0048CEA1): the session owns the request after
/// the House's Vox wait.
fn routed_outcome_for(sim: &Simulation, owner: InternedId) -> Option<&'static str> {
    use crate::sim::house_state::HouseOutcomeKind;
    match sim
        .ready_outcome_for_owner(owner)
        .map(|outcome| outcome.kind)
    {
        Some(HouseOutcomeKind::Victory) => Some("won"),
        Some(HouseOutcomeKind::Defeat) => Some("lost"),
        None => None,
    }
}

/// The result the local House still holds, before the session routes it.
fn pending_outcome_for(sim: &Simulation, owner: InternedId) -> Option<&'static str> {
    let house = sim.houses().get(&owner)?;
    if house.has_won() {
        Some("won")
    } else if house.has_lost() {
        Some("lost")
    } else {
        None
    }
}

/// The mission's outcome: the routed result, or the request the House holds
/// while the outcome waits.
fn trace_outcome_for(sim: &Simulation, owner: InternedId) -> Option<&'static str> {
    routed_outcome_for(sim, owner).or_else(|| pending_outcome_for(sim, owner))
}

/// The map's ground as ASCII rows, with the buildings on it.
///
/// A plan's target is a place on this map: the rows say what the ground
/// between the force and that place is, so a target that no ground reaches
/// can be told apart from one the force simply has not walked to yet.
/// `.` clear, `R` road, `~` water, `#` rock, `W` wall, `T` tiberium,
/// `b` beach, `r` rough, `I` ice, `=` railroad, `u` tunnel, `w` weeds,
/// `B` a building.
fn terrain_ascii(sim: &Simulation) -> Vec<String> {
    let Some(grid) = sim.resolved_terrain() else {
        return Vec::new();
    };
    let width = grid.width();
    let height = grid.height();
    let mut rows = vec![vec![' '; width as usize]; height as usize];
    for y in 0..height {
        for x in 0..width {
            if let Some(cell) = grid.cell(x, y) {
                rows[y as usize][x as usize] = match cell.land_type {
                    0 => '.',
                    1 => 'R',
                    2 => '~',
                    3 => '#',
                    4 => 'W',
                    5 => 'T',
                    6 => 'b',
                    7 => 'r',
                    8 => 'I',
                    9 => '=',
                    10 => 'u',
                    11 => 'w',
                    _ => '?',
                };
            }
        }
    }
    for (_, entity) in sim.entities().iter_sorted() {
        if entity.category() != crate::map::entities::EntityCategory::Structure {
            continue;
        }
        let (x, y) = (entity.position.rx(), entity.position.ry());
        if x < width && y < height {
            rows[y as usize][x as usize] = 'B';
        }
    }
    rows.into_iter()
        .map(|row| row.into_iter().collect::<String>())
        .collect()
}

/// End-of-trace House summary: live, non-limbo objects per category.
fn trace_houses(sim_runtime: &SimHost) -> Result<Value> {
    let sim = &sim_runtime
        .runtime()
        .context("trigger trace runtime")?
        .simulation;
    let mut houses = std::collections::BTreeMap::<String, [u32; 4]>::new();
    for (_, entity) in sim.entities().iter_sorted() {
        if !entity.is_active() || entity.lifecycle.in_limbo() {
            continue;
        }
        use crate::map::entities::EntityCategory;
        let slot = match entity.category() {
            EntityCategory::Structure => 0,
            EntityCategory::Unit => 1,
            EntityCategory::Infantry => 2,
            EntityCategory::Aircraft => 3,
        };
        houses
            .entry(sim.interner().resolve(entity.owner()).to_owned())
            .or_default()[slot] += 1;
    }
    Ok(json!(
        houses
            .into_iter()
            .map(|(house, [buildings, units, infantry, aircraft])| json!({
                "house": house, "buildings": buildings, "units": units,
                "infantry": infantry, "aircraft": aircraft,
            }))
            .collect::<Vec<_>>()
    ))
}

#[cfg(all(test, tests_app))]
mod tests {
    use super::*;
    use crate::sim::house_state::{HouseOutcomeKind, HouseState};
    use crate::sim::runtime::SimRuntime;
    use crate::sim::scenario_session::ScenarioGameMode;
    use crate::sim::world::{FrameEffects, OutcomeWaitBoundary, TickLane};
    use std::cell::Cell;

    /// The Vox cue the outcome waits for before the House releases it.
    struct Vox(Cell<bool>);

    impl OutcomeWaitBoundary for Vox {
        fn wait_complete(&mut self, _owner: InternedId, _kind: HouseOutcomeKind) -> bool {
            self.0.get()
        }
    }

    fn trace() -> OpeningTarget {
        OpeningTarget::TriggerTrace {
            scenario: "ALL01UMD",
            tick: 900,
            orders: TraceOrders::default(),
        }
    }

    /// A mission whose result waits for its Vox cue.
    fn waiting_mission() -> (SimRuntime, InternedId, Vox) {
        let mut sim = Simulation::with_seed(0x004F_860B);
        let owner = sim.intern("Human");
        let mut house = HouseState::new(owner, 0, None, true, 0, 10);
        assert!(house.accept_win_result(0, 0, false));
        sim.houses_mut_for_test().register(house);
        sim.session_mut_for_test()
            .set_game_mode(ScenarioGameMode::Skirmish);
        sim.session_mut_for_test()
            .set_current_house_for_test(Some(owner));
        let runtime = SimRuntime::from_simulation(sim);
        (runtime, owner, Vox(Cell::new(false)))
    }

    #[test]
    fn the_capture_probe_works_its_list_in_order() {
        // The first named building the player does not own is the next one to
        // capture; a cell without a building is skipped, and a building the
        // player already owns is done.
        let next = next_capture_cell(&[(10, 10), (15, 15), (20, 20)], |cell| match cell {
            (10, 10) => Some((1, true)),
            (20, 20) => Some((2, false)),
            _ => None,
        });
        assert_eq!(next, Some((2, (20, 20))));
        // Nothing is left to capture.
        assert_eq!(next_capture_cell(&[(10, 10)], |_| Some((1, true))), None);
    }

    #[test]
    fn only_an_engineer_without_an_order_takes_the_capture() {
        let none = MissionId::NONE;
        let guard = MissionId::from_known(MissionType::Guard);
        let capture = MissionId::from_known(MissionType::Capture);
        let moving = MissionId::from_known(MissionType::Move);
        assert!(engineer_is_free(none, none, none));
        assert!(engineer_is_free(guard, none, none));
        assert!(!engineer_is_free(capture, none, none));
        assert!(!engineer_is_free(guard, moving, none));
        assert!(!engineer_is_free(guard, none, moving));
    }

    #[test]
    fn the_legs_name_the_cell_the_force_attacks_toward() {
        let mut legs: TraceLegs = [(0, (0, 0)); MAX_TRACE_LEGS];
        legs[0] = (300, (90, 107));
        legs[1] = (1500, (48, 89));
        let target = OpeningTarget::TriggerTrace {
            scenario: "ALL03UMD",
            tick: 1800,
            orders: TraceOrders {
                legs: Some((legs, 2)),
                ..TraceOrders::default()
            },
        };
        // Before the first leg no order goes out.
        assert_eq!(OpeningCapture::destination_for(&target, 299), None);
        // Each leg holds until the next one starts.
        assert_eq!(
            OpeningCapture::destination_for(&target, 300),
            Some((90, 107))
        );
        assert_eq!(
            OpeningCapture::destination_for(&target, 1499),
            Some((90, 107))
        );
        assert_eq!(
            OpeningCapture::destination_for(&target, 1500),
            Some((48, 89))
        );
        // A plan without legs keeps its push cell.
        let push = OpeningTarget::TriggerTrace {
            scenario: "ALL01UMD",
            tick: 900,
            orders: TraceOrders {
                push: Some((112, 120)),
                ..TraceOrders::default()
            },
        };
        assert_eq!(OpeningCapture::destination_for(&push, 1), Some((112, 120)));
    }

    #[test]
    fn a_named_cell_attacks_the_building_on_it_or_the_unit_it_picks() {
        let building = PlanObject {
            id: 7,
            alive: true,
            structure: true,
            own: false,
        };
        let unit = PlanObject {
            id: 9,
            alive: true,
            structure: false,
            own: false,
        };
        let own_unit = PlanObject {
            id: 11,
            alive: true,
            structure: false,
            own: true,
        };
        let dead_building = PlanObject {
            id: 13,
            alive: false,
            structure: true,
            own: false,
        };
        // A building on the cell is the target.
        assert_eq!(plan_attack_target(Some(building), Some(building)), Some(7));
        // A cell with no building names the unit the click picked.
        assert_eq!(plan_attack_target(None, Some(unit)), Some(9));
        // The player's own unit is never named.
        assert_eq!(plan_attack_target(None, Some(own_unit)), None);
        // A dead building leaves the cell to the unit the click picked.
        assert_eq!(plan_attack_target(Some(dead_building), Some(unit)), Some(9));
        // An empty cell names nothing.
        assert_eq!(plan_attack_target(None, None), None);
        assert_eq!(plan_attack_target(Some(dead_building), None), None);
    }

    #[test]
    fn the_threats_are_the_hostile_units_next_to_the_engineer() {
        // A hostile unit within reach is listed, one that cannot have reached
        // the engineer is not, and the engineer never appears.
        let candidates = vec![
            (1, "ENGINEER".to_owned(), (10, 10), false),
            (2, "YAGGUN".to_owned(), (12, 11), true),
            (3, "E1".to_owned(), (20, 20), false),
        ];
        let threats = select_threats(1, (10, 10), &candidates);
        assert_eq!(
            threats,
            vec!["YAGGUN#2 at (12,11) targets the engineer".to_owned()]
        );
        // A hostile unit four cells away is out of reach.
        let candidates = vec![(2, "YAGGUN".to_owned(), (14, 10), false)];
        assert!(select_threats(1, (10, 10), &candidates).is_empty());
    }

    #[test]
    fn a_trigger_trace_stops_on_the_outcome_frame_and_other_captures_do_not() {
        let (mut runtime, owner, mut vox) = waiting_mission();
        let first = runtime
            .advance_frame(
                &[],
                67,
                TickLane::Ordinary,
                &mut FrameEffects::empty().with_outcome_wait(&mut vox),
            )
            .unwrap();
        assert!(first.outcome_waiting);
        let sim = &runtime.simulation;

        // The frame that admits the result advances no tick: the trace stops
        // there instead of failing the step.
        assert!(trace_stops_on_outcome_frame(
            &trace(),
            &ExactStepError::TickDelta { actual: 0 },
            sim,
            Some(owner),
        ));
        // A step that failed for another reason is still an error.
        assert!(!trace_stops_on_outcome_frame(
            &trace(),
            &ExactStepError::TickDelta { actual: 2 },
            sim,
            Some(owner),
        ));
        assert!(!trace_stops_on_outcome_frame(
            &trace(),
            &ExactStepError::FrameDelta { actual: 0 },
            sim,
            Some(owner),
        ));
        // Every other capture still fails on the frame native does not commit.
        assert!(!trace_stops_on_outcome_frame(
            &OpeningTarget::AlliedTick(900),
            &ExactStepError::TickDelta { actual: 0 },
            sim,
            Some(owner),
        ));
    }

    #[test]
    fn a_routed_result_outranks_the_cleared_house_flag() {
        let (mut runtime, owner, mut vox) = waiting_mission();

        // A mission result ends the mission: the session routes it, the
        // House's own flag is cleared once the Vox wait ends (House4F8657),
        // and the frame that admits it never commits (Main_Tick
        // 0x0055DE4F..0x0055DEC8). A capture that watches the House flag
        // alone sees no victory at all.
        let first = runtime
            .advance_frame(
                &[],
                67,
                TickLane::Ordinary,
                &mut FrameEffects::empty().with_outcome_wait(&mut vox),
            )
            .unwrap();
        assert!(first.outcome_waiting);

        vox.0.set(true);
        let completed = runtime
            .resume_outcome_wait(&mut FrameEffects::empty().with_outcome_wait(&mut vox))
            .unwrap();
        assert!(!completed.outcome_waiting);
        assert!(!runtime.simulation.houses()[&owner].has_won());
        assert!(!runtime.simulation.houses()[&owner].has_lost());

        // The capture routes the result the session admitted.
        assert_eq!(trace_outcome_for(&runtime.simulation, owner), Some("won"));
    }
}
