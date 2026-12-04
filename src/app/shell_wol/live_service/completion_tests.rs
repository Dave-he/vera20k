use serde_json::json;

use super::match_start::followed_user;
use super::requests::{check_map_capacity, create_payload};
use super::*;

/// A watcher stands in the first player's seat, and where only AI play and
/// everyone watches, in the first observer's.
#[test]
fn a_watcher_follows_the_first_player_or_where_only_ai_play_an_observer() {
    let fixture: Value = serde_json::from_str(crate::test_fixture::text(
        "tools/map_observation.command-bar.example.json",
    ))
    .unwrap();
    let launch: crate::skirmish_launch::SkirmishLaunchSession =
        serde_json::from_value(fixture["launch"].clone()).unwrap();
    let human = |name: &str, observer| {
        let mut human = launch.humans[0].clone();
        human.name = name.into();
        human.set_observer(observer);
        human
    };
    let users = ["Host", "Guest"].map(|name| wire::WatchedUser {
        name: name.into(),
        flags: 0,
        source_index: 0,
    });
    let followed = |host_plays: bool, guest_plays: bool| {
        followed_user(
            &users,
            &[human("Host", !host_plays), human("Guest", !guest_plays)],
        )
    };
    assert_eq!(followed(false, true), Some("Guest"));
    assert_eq!(followed(false, false), Some("Host"));
}

fn control_service(
    match_id: Option<&str>,
) -> (LiveService, Receiver<http::Request>, Sender<http::Response>) {
    let (requests, input) = mpsc::channel();
    let (output, responses) = mpsc::channel();
    let mut service = LiveService::with_worker(
        "https://lobby.test".into(),
        Arc::new(AtomicBool::new(false)),
        requests,
        responses,
    );
    service.next_request = 5;
    service.match_id = match_id.map(str::to_owned);
    (service, input, output)
}

#[test]
fn a_stale_or_repeated_watch_grant_preserves_the_current_watch() {
    let (mut service, input, _output) = control_service(None);
    let current = "11111111-1111-1111-1111-111111111111";
    let old = "22222222-2222-2222-2222-222222222222";
    service.watching = Some(Watching {
        match_id: current.into(),
        start: None,
    });
    service
        .receive_watch_start(old, false, || panic!("stale grant"))
        .unwrap();
    assert!(
        matches!(input.try_recv(), Ok(http::Request::Command { operation: "unwatch", payload, .. })
        if payload == json!({"match_id": old}))
    );
    service
        .receive_watch_start(current, false, || panic!("duplicate"))
        .unwrap();
    assert!(input.try_recv().is_err());
    assert_eq!(service.watching.as_ref().unwrap().match_id, current);
}

/// A lobby from before the Ranked game choice refuses the field, so a
/// ticked box sends none.
#[test]
fn only_an_unranked_room_sends_ranked() {
    let channel = crate::ui::wol_lobby::WolChannel::default();
    assert_eq!(
        create_payload(channel.clone(), "k".into(), true).get("ranked"),
        None
    );
    assert_eq!(
        create_payload(channel, "k".into(), false)["ranked"],
        json!(false)
    );
}

fn start_waiting_until(deadline: Instant, relay_acknowledged: bool) -> PendingStart {
    PendingStart {
        match_id: "m".into(),
        host_name: "Host".into(),
        transport: None,
        deadline,
        relay_acknowledged,
        relay_reported: false,
        probes_started: false,
        latencies_reported: false,
        resume_pings: None,
        report: None,
    }
}

/// A start that runs out says whose game it waited on: one whose own
/// relay answered used to read that it could not connect.
#[test]
fn an_expired_start_says_whose_game_could_not_reach_the_relay() {
    let (mut service, input, _output) = control_service(None);
    let now = Instant::now();
    let expired = now + RELAY_TIMEOUT;
    service.pending = Some(start_waiting_until(expired, false));
    assert_eq!(service.expired_admission(now), None);
    assert_eq!(
        service.expired_admission(expired),
        Some("VERA:StartRelayNotReached")
    );
    service.pending = Some(start_waiting_until(expired, true));
    service.send_report("relay_ready", json!({"match_id":"m"}), now);
    assert_eq!(
        service.expired_admission(expired),
        Some("VERA:StartLobbyBusy"),
        "the lobby never took its relay_ready"
    );
    let Ok(http::Request::Command { id, .. }) = input.try_recv() else {
        panic!("relay_ready");
    };
    service.report_completed(id);
    assert_eq!(
        service.expired_admission(expired),
        Some("VERA:StartRelayNotReachedByOther")
    );
    service.pending.as_mut().unwrap().probes_started = true;
    assert_eq!(
        service.expired_admission(expired),
        Some("VERA:StartLatencyCheckFailed")
    );
}

/// The lobby's reasons for refusing a start show as their own lines; one
/// this game does not know keeps the general line. The fixture lists the
/// reasons the lobby sends.
#[test]
fn a_refused_start_shows_the_lobbys_reason() {
    let (mut service, _input, _output) = control_service(None);
    let relay = "A player could not connect to the gameplay relay.";
    assert_eq!(
        service.start_rejected_line("A player left before the game started."),
        "VERA:StartPlayerLeft"
    );
    assert_eq!(
        service.start_rejected_line(relay),
        "VERA:StartRefusedConnection",
        "no start pending here"
    );
    service.pending = Some(start_waiting_until(Instant::now(), true));
    let messages =
        &crate::test_fixture::json("tests/fixtures/lobby/start_rejected.json")["messages"];
    for message in messages.as_array().unwrap() {
        let message = message.as_str().unwrap();
        assert_ne!(
            service.start_rejected_line(message),
            "VERA:StartRefusedConnection",
            "{message}"
        );
    }
    assert_eq!(
        service.start_rejected_line("A player cancelled the game start."),
        "VERA:StartPlayerCancelled"
    );
    assert_eq!(
        service.start_rejected_line("A player could not complete the peer latency check."),
        "VERA:StartLatencyCheckFailed"
    );
    assert_eq!(
        service.start_rejected_line(relay),
        "VERA:StartRelayNotReached",
        "the lobby never took its relay_ready"
    );
    service.pending.as_mut().unwrap().relay_reported = true;
    assert_eq!(
        service.start_rejected_line(relay),
        "VERA:StartRelayNotReachedByOther"
    );
    assert_eq!(
        service.start_rejected_line("A newer reason."),
        "VERA:StartRefusedConnection"
    );
    // The names a timed-out start's `start_rejected` carries, as
    // `service.js` sends them; a released lobby sends none.
    let names = serde_json::json!({"message": relay, "phrases": [{"key": "StartNotConnected",
        "values": {"names": {"and": ["Alex", "Sam"]}, "count": 2}}]});
    assert_eq!(
        lobby_names(&names).as_deref(),
        Some("Alex and Sam did not connect to the game server in time, so the game did not start.")
    );
    assert_eq!(lobby_names(&serde_json::json!({"message": relay})), None);
    for key in [
        "VERA:StartRelayNotReached",
        "VERA:StartRelayNotReachedByOther",
        "VERA:StartLatencyCheckFailed",
        "VERA:StartPlayerLeft",
        "VERA:StartPlayerCancelled",
    ] {
        assert!(crate::i18n::find(key).is_some(), "{key}");
    }
}

#[test]
fn a_legacy_reply_can_only_retry_its_unchanged_publication_once() {
    let (mut service, input, _) = control_service(None);
    let options: wire::Options = serde_json::from_value(
        crate::test_fixture::json("tests/fixtures/lobby/options.json")["rooms"]["cooperative"]
            .clone(),
    )
    .unwrap();
    let publish = |service: &mut LiveService| {
        service.publish_room_options(options.clone());
        let http::Request::Command { id, payload, .. } = input.try_recv().unwrap() else {
            panic!("expected the room options");
        };
        (id, payload["options"].clone())
    };
    let (old, _) = publish(&mut service);
    let (latest, sent) = publish(&mut service);
    assert!(!service.take_legacy_refusal(old, false, || Some(sent.clone())));
    assert!(!service.take_legacy_refusal(latest, true, || Some(sent.clone())));
    let (edited, mut other) = publish(&mut service);
    other["launch"]["options"]["short_game"] = json!(!options.launch.options.short_game);
    assert!(!service.take_legacy_refusal(edited, false, || Some(other)));
    let (unchanged, sent) = publish(&mut service);
    assert!(service.take_legacy_refusal(unchanged, false, || Some(sent.clone())));
    assert!(!service.take_legacy_refusal(unchanged, false, || Some(sent)));
}

#[test]
fn host_options_need_one_map_start_per_playing_team() {
    let cases = crate::test_fixture::json("tests/fixtures/lobby/options.json");
    let mut room: wire::Options =
        serde_json::from_value(cases["rooms"]["fifteen_teams_of_thirty"].clone()).unwrap();
    assert!(check_map_capacity(&room).is_ok());
    room.map_metadata.player_capacity = 14;
    assert_eq!(check_map_capacity(&room).unwrap_err().0, 14);
}
fn guest_session(
    launch: crate::skirmish_launch::SkirmishLaunchSession,
) -> crate::app::match_runtime::session::MatchSession {
    use crate::app::match_runtime::session::{MatchSession, NetworkReturnContext};
    let mut session = MatchSession::default();
    session.enter_network(NetworkReturnContext::Wol);
    session
        .accept_network_setup(launch, false, None, false)
        .unwrap();
    session
}

/// The host's options as the cooperative room published them.
fn cooperative_options() -> wire::Options {
    serde_json::from_value(
        crate::test_fixture::json("tests/fixtures/lobby/options.json")["rooms"]["cooperative"]
            .clone(),
    )
    .unwrap()
}

/// A room that cannot admit the host's options keeps the revision it
/// had: the host's roster names a player this game is not, and the room
/// must not take options it never admitted.
#[test]
fn a_refused_room_admission_keeps_the_rooms_revision() {
    let (mut service, input, _) = control_service(None);
    service.revision = 3;
    let accepted = json!({"launch": {"local_player_index": 1}});
    service.room.accepted_options = Some(accepted.clone());
    let mut options = cooperative_options();
    let mut launch = options.launch.clone();
    launch.local_player_index = 1;
    let mut session = guest_session(launch);
    // The host's roster names a player this game is not.
    options.launch.humans[1].name = "Stranger".into();
    let canonical = json!({"launch": {"local_player_index": 1}});
    let error = service
        .admit_options(5, &canonical, |_| {
            events::admit_roster(&mut session, options, "Player1").map(|_| OptionsAdmission {
                agreement: json!({}),
                status: 0,
                host: false,
            })
        })
        .unwrap_err();
    assert!(
        error.to_string().contains("roster"),
        "the refusal names the roster: {error:#}"
    );
    assert_eq!(service.revision, 3, "the room kept its revision");
    assert_eq!(
        service.room.accepted_options,
        Some(accepted),
        "the room kept the options it accepted"
    );
    assert!(
        input.try_recv().is_err(),
        "a refused admission publishes no agreement"
    );
    // The room admits a later options event at that revision again.
    assert!(service.options_changed(5));
}

/// A refused options event leaves the session as it was: the host's
/// options carried an authored campaign with the stock Co-op data, which
/// is refused before the session takes the host's order of the players.
#[test]
fn a_refused_admission_leaves_the_session_as_it_was() {
    let mut options = cooperative_options();
    // The host named the room's players in another order.
    options.launch.humans.swap(0, 1);
    // ... and carried an authored campaign with the stock Co-op data.
    options.campaign = Some(
        serde_json::from_value(json!({
            "series": "Yuri's Revenge",
            "stage": "1",
            "manifest_sha256": "",
            "map_sha256": "",
            "effective_map_digest": "",
            "attempt": 0,
            "player_limit": 2,
            "difficulty": 0,
            "playing_sources": [],
            "carry_over": {
                "globals": null,
                "countdown_frames": null,
                "map_stage": null,
                "houses": []
            }
        }))
        .unwrap(),
    );
    let mut launch = options.launch.clone();
    launch.local_player_index = 1;
    let mut session = guest_session(launch);
    let error = match events::admit_roster(&mut session, options, "Player1") {
        Ok(_) => panic!("the roster was admitted"),
        Err(error) => error,
    };
    assert!(
        error.to_string().contains("Co-op"),
        "the refusal names the stock Co-op data: {error:#}"
    );
    // The session keeps the roster and the seat it had.
    let launch = session.network_setup().unwrap();
    assert_eq!(launch.humans[0].name, "Player0");
    assert_eq!(launch.humans[1].name, "Player1");
    assert_eq!(launch.local_player_index, 1);
}

/// A room that admits the host's options takes their revision and
/// reports its map status for it.
#[test]
fn an_admitted_room_commits_its_revision_and_publishes_its_agreement() {
    let (mut service, input, _) = control_service(None);
    service.revision = 3;
    let canonical = json!({"launch": {"local_player_index": 1}});
    let agreement = json!({"revision": 5, "rules_digest": "rules"});
    service
        .admit_options(5, &canonical, |_| {
            Ok(OptionsAdmission {
                agreement: agreement.clone(),
                status: 1,
                host: false,
            })
        })
        .unwrap();
    assert_eq!(service.revision, 5);
    assert_eq!(service.room.accepted_options, Some(canonical));
    let http::Request::Command {
        operation, payload, ..
    } = input.try_recv().unwrap()
    else {
        panic!("expected the map status");
    };
    assert_eq!(operation, "map_status");
    assert_eq!(payload["revision"], json!(5));
    assert_eq!(payload["status"], json!(1));
}
