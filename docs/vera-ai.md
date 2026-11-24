# VERA's own computer player

The game uses the stock computer player by default. A `[VeraAI]` rules section
can enable VERA’s tactics and supplemental production choices for computer houses.

```ini
[VeraAI]
Enabled=yes           ; default no
MaxHouses=0           ; default 0: every computer house
DecisionPeriod=30     ; default 30 frames between decisions
AttackThreshold=6     ; default 6 combat objects before the army leaves
HomeGuard=2           ; default 2 combat objects stay at the base
AttackWaves=4         ; default 4 squads may be on the attack at once
InfantryWeight=1.0    ; default 1.0
VehicleWeight=1.0     ; default 1.0
AircraftWeight=0.25   ; default 0.25
InfantryPeriod=90     ; default 90 frames between production requests
VehiclePeriod=150     ; default 150
AircraftPeriod=300    ; default 300
TargetProduction=yes  ; default yes
OpeningDelay=300      ; default 300 frames before the first attack
```

A mod’s `rulesmd.ini` or a map may carry the section. Online matches require
matching builds and rules. When the policy is enabled, replay and save rules
checks include the effective policy.

## What it changes

The stock AI manages the base and factories. With `[VeraAI]` enabled,
VERA issues orders to available units through the same command handlers
as player orders. It also fills production choices the stock AI leaves empty.

Every computer house the section takes:

- **Picks its enemy.** It targets the nearest living, non-passive opponent
  with a base center and skips allied houses.
- **Splits its army into eight squads.** A combat object's squad is its
  stable id modulo eight, so a squad keeps its members for as long as they
  live without the player remembering who joined it. The first
  `AttackWaves` squads go out to attack; the rest hold the base.
- **Waits for the army.** The weakest `HomeGuard` units guard the base.
  After `OpeningDelay`, squads can attack once at least `AttackThreshold`
  units are available beyond that guard.
- **Prioritizes buildings.** It targets a building listed in `BaseUnit=`
  first, then a weapons factory, then an anti-armor or anti-infantry defense.
- **Supplies production choices.** When the stock chooser leaves a category
  empty, VERA cycles through buildable armed units on that category's cadence.
  The computer factory builds and deploys them. `TargetProduction=no` leaves
  all production choices to the stock player.

The policy commands living, deployed, armed units that are available for
retasking. Harvesters, units in teams and units in radio contact keep their
current duties.

## The keys

| Key | Default | What it does |
| --- | --- | --- |
| `Enabled` | no | Whether VERA's own player plays the computer houses. |
| `MaxHouses` | 0 | How many computer houses it takes, in house order. Zero takes every one. One takes the first. |
| `DecisionPeriod` | 30 | Frames between decisions. |
| `AttackThreshold` | 6 | Combat objects the house must hold before its army leaves. |
| `HomeGuard` | 2 | Combat objects that hold the base. |
| `AttackWaves` | 4 | Squads that may be on the attack at once, at most eight. |
| `InfantryWeight` | 1.0 | A positive value enables infantry choices from this policy. |
| `VehicleWeight` | 1.0 | A positive value enables land vehicle choices from this policy. |
| `AircraftWeight` | 0.25 | A positive value enables aircraft choices from this policy. |
| `InfantryPeriod` | 90 | Frames between infantry production requests. |
| `VehiclePeriod` | 150 | Frames between vehicle production requests. |
| `AircraftPeriod` | 300 | Frames between aircraft production requests. |
| `TargetProduction` | yes | Whether the player queues production over the stock player's queue. |
| `OpeningDelay` | 300 | Frames before the first attack, so the base is standing before the army leaves. |

A number outside its range is clamped, never refused, so a bad value cannot
stop the game. The values come from the reader's own defaults; no retail INI
holds a `[VeraAI]` section.
