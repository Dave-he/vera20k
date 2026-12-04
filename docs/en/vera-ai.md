# VERA AI

Computer players in a skirmish or an online match play VERA AI: the original
game's AI with VERA's own values for some of the rules keys it reads. It sends
teams out more often, builds more base defenses, repairs sooner and spots
a firing Mirage Tank more often, and it builds more war factories when it has
money to spare. It gets no extra money, faster building or free units beyond
what the original's computer players get.

VERA AI is a VERA improvement and the default. The original game's AI is one
switch away.

## Who plays it

- Every computer seat of a skirmish or network match, at every difficulty.
- Not human players, campaign missions or a map's own houses: they play the
  original game's AI.
- Not the computers in a game whose mod ships its own rules (`rulesmd.ini`).
  Those rules set the mod's own AI keys, so its computers play the original
  game's AI unless they set `[General] VeraAI=yes`. A mod that ships no rules,
  such as a map pack or new art, plays the original game's rules and VERA AI.

## Turning it off

- **Options, Game Options, Original AI** (`[VERA] OriginalAI=yes` in VERA.INI):
  the computers of the next offline match, a launcher's one-human match among
  them, play the original game's AI. Online rooms and a launcher's network matches
  ignore the box, so every player there meets VERA AI and a room has nothing
  new to agree on. The launcher probe's rules digest leaves the box out, as it
  leaves out the Building Production Queue, so a one-human launch that checks
  it (`ExpectedRulesDigest`) is refused while either is on, with the reason.
- **`[General] VeraAI=no`** in a mod's `rulesmd.ini` or a map turns VERA AI off
  for every computer in that game, online too. The Original AI box writes this
  key into the rules each offline scenario starts from.

```ini
[General]
VeraAI=no   ; default yes
```

## What it changes

Each key below is a rules key the original AI already reads. A computer that
plays VERA AI reads VERA's value in its place; all else is the original
game's AI and the match's rules. The values are built into the game
(`src/rules/vera_ai.ini`); a mod or map does not change them. Lists run hardest
first, as the rules' own lists do: Brutal, Medium, Easy.

| Key | VERA AI | Retail | What it decides |
| --- | --- | --- | --- |
| `TeamDelays=` | 900,1500,3000 | 2000,2500,3500 | Frames between team-creation checks, so how often teams set out. The first check still adds the house's phase, 175 frames per house. |
| `TotalAITeamCap=` | 45,35,30 | 30,30,30 | The most teams the house runs at once. |
| `AlliedBaseDefenseCounts=` | 30,22,6 | 25,20,6 | Base defenses in an Allied base plan. |
| `SovietBaseDefenseCounts=` | 30,24,6 | 25,22,6 | The same for the Soviets. |
| `ThirdBaseDefenseCounts=` | 30,24,6 | 25,22,6 | The same for Yuri. |
| `RepairDelay=` | .01,.015,.05 | .02,.02,.05 | Minutes a damaged building waits before the house decides on its repair again. Retail has one value in each difficulty section. |
| `AISuperDefenseProbability=` | 100,80,25 | 90,50,10 | Percent chance to raise a Force Shield when a superweapon is aimed at its base. |
| `DisabledDisguiseDetectionPercent=` | 40,15,5 | 15,5,2 | Percent chance one of its units sees through a Mirage Tank that has just fired. |
| `AIAutoDeployFrameDelay=` | 5,15,60 | 15,25,100 | Frames its guarding infantry wait before they deploy. |

VERA AI also reads `MinimumAIDefensiveTeams=` and `MaximumAIDefensiveTeams=`
from its file, which leaves them at the match's values: retail's 1 and 2 did
better in head-to-head play than keeping fewer or more teams at home. The
base-defense counts take the place of a side's Ares `AI.BaseDefenseCounts=` too.
A commander personality's `TeamDelayPercent=`
([commander personalities](ini-commander-personalities.md)) scales VERA AI's
`TeamDelays=`, and `AIMassTeamPhase=` ([mass team phase](ai-mass-team-phase.md))
wraps its phase as it does the original's.

### More war factories

The original game's AI builds one war factory. A VERA AI computer builds more
when it has money it cannot spend: while it holds `ExtraFactoryCredits=` and
every war factory it has planned stands, it plans one more as its next
building, up to `WarFactoryCounts=` (the first included). Its war factories
build vehicles side by side, and each past the first makes them all come out
sooner by the match's `MultipleFactory=` (retail `.8`: with a second one a tank
takes 80% of the time, with a third 64%), so three can put out up to about 4.7
times the vehicles of one. The number follows the match: a computer on a rich
map, or with more starting money, builds more of them, and one short of money
builds none. A destroyed one is built again, as any planned building is. Only
Brutal computers build extra war factories; Medium and Easy ones keep the
original's one.

| Key | VERA AI | What it decides |
| --- | --- | --- |
| `ExtraFactoryCredits=` | 5000,5000,5000 | Credits it holds before it plans another war factory. |
| `WarFactoryCounts=` | 3,1,1 | The most war factories it plans, the first included. |

These two keys are VERA AI's own; the original game's AI reads neither. A
computer plans no war factory it may not build: none past the build limit the
game holds it to (`BuildLimit=`, or NPatch's `AIBuildLimit=`) and none without
its prerequisites, since a planned building it may not build stops its base.
One that finds no room waits at the end of its plan, so the rest of its base
still goes up, and it plans no other while that one waits. In a mod whose
computers' war factories take turns (Ares's `AllowParallelAIQueues=no`,
Phobos's `ForbidParallelAIQueues` keys or NPatch's
`DisableParallelAIQueues=yes`), extra war factories only make vehicles come
out sooner.

The values were tuned in headless VERA AI against Original AI matches (below)
at Brutal, both sides on the same country. On nine two-player maps, each played
from both seats as Soviets, Allies and Yuri, VERA AI won 16 of 54 matches and
Original AI 8 before it built extra war factories, and 22 to 4 with them. Of
the 28 that 60,000 frames then did not decide, half of them as Allies, VERA AI
was ahead in 24. On six more maps (GoldSt, Kaliforn, PowdrKeg, Transylv,
Tsunami and IsleLand) the extra war factories took it from 5 wins against 3 to
12 against 3. Three war factories at most did better than four.

## Saves, replays and online play

A save keeps the AI each computer plays. A save from before VERA AI loads its
computers as Original AI, the AI they were playing. A replay keeps the player's
rules, the Original AI box among them, so it plays back the AI it recorded. A
skirmish or online replay from before VERA AI that has computers in it is
refused when it starts, since its computers played Original AI.

VERA AI changes no message between game, lobby and relay. Every player in an
online room runs the same build (a different build is refused when it joins),
so all of them play the same computers. A mod or map's `VeraAI=` is part of its
rules, which the rules check compares.

## Head-to-head matches

`sim-bench` plays a whole skirmish headlessly and can seat one AI against the
other:

```sh
python -m tools.cargo_run -- run --profile fast -p vera20k-core --bin sim-bench -- \
  --map Death.mmx --scenario skirmish --computers 2 --watchers 1 \
  --difficulty hard --country Russia --original-ai 2 --seed 1 --ticks 60000
```

`--original-ai 2` seats `Computer2` as Original AI and the other computer as
VERA AI. `--watchers 1` makes the match end when one side is defeated, with a
`match decided` line naming the winner's AI. Each run ends with one `computer`
line per computer: what it has left, what it spent and built, and what it lost.
Run each map and seed twice with the seats swapped (`--original-ai 1`), since a
start position can decide a match on its own.

## Code

- `src/rules/vera_ai.rs`: `AiProfile`, the built-in values (`VeraAiRules`), and
  `AiRules`, which gives each AI consumer the list its house reads.
- `HouseState::play_ai_profile`: the skirmish launch (`populate_launch_houses`)
  sets each computer's AI once, after `SetDifficulty` (`0x4F6EC0`), and re-arms
  its first team check and `RepairDelay` from VERA AI's values.
- The consumers: team creation (`ai_team_creation.rs`), base plans
  (`base_plan_generation.rs`), extra war factories (`vera_extra_factory` in
  `ai_base_building.rs`), superweapon defense (`superweapon/fire.rs`),
  disguise detection (`combat/greatest_threat.rs`) and infantry auto-deploy
  (`techno_ai/mission_handlers.rs`).
- `PersonalRules::original_ai` and `vera_ai::mod_scenario_root`: the Original AI
  box and the default for a mod's own rules (`AssetManager::mod_supplies`), both
  composed into the scenario's rules root.

## Optional tactical policy and trainer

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

This fork also has a separate tactical policy, off by default. It can be
layered over the Original or VERA AI rule profile. A mod's `rulesmd.ini`, a
map, or a scenario may enable it: In an
online game every player needs the same rules, which the rules compatibility
check compares.

The effective values enter the replay and save rules hash
(`RuleSet::simulation_config_hash`). Replays and direct save loads that carry
a nonzero digest require it to match the current rules. Converting a supported
older save clears its digest and uses the current game's rules. With the section
absent, the tactical policy adds nothing to the rules hash.

### What the policy changes

The stock computer player is the rule of the game: it is a faithful port of
gamemd's player (`sim::house_strategy`, `sim::ai_base_building`) and it
builds its base, picks a unit and keeps a crude queue. VERA's own player
sits above that queue and decides what the army does. It never changes a
rule of the game: it issues the same orders a player issues, through the
same owners (`Simulation::apply_megamission_command`), and it reads the same
rules the stock player reads.

Every computer house the section takes:

- **Picks its enemy.** It targets the nearest living, non-passive opponent
  with a base center and skips allied houses.
- **Splits its army into eight squads.** A combat object's squad is its
  stable id modulo eight, so a squad keeps its members for as long as they
  live without the player remembering who joined it. The first
  `AttackWaves` squads go out to attack; the rest hold the base.
- **Waits for the army.** No squad attacks until the house holds
  `AttackThreshold` combat objects. The weakest `HomeGuard` objects never
  leave; they guard the base.
- **Strikes what is worth most.** A base unit comes first — a house that
  holds no base unit and no unit is defeated — then a production building,
  then a defense.
- **Supplies production choices.** When the stock chooser leaves a category
  empty, VERA cycles through buildable armed units on that category's cadence.
  The computer factory builds and deploys them. `TargetProduction=no` leaves
  all production choices to the stock player.

The policy commands living, deployed, armed units that are available for
retasking. Harvesters, units in teams and units in radio contact keep their
current duties.

### Tactical policy keys

| Key | Default | What it does |
| --- | --- | --- |
| `Enabled` | no | Whether VERA's own player plays the computer houses. |
| `MaxHouses` | 0 | How many computer houses it takes, in house order. Zero takes every one; one takes the first, which is what a match between a VERA house and a stock house wants. |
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

### Training the policy

The player is a small set of numbers, so a trainer may move them and measure
the result. Two programs do that, both in the core crate:

```text
ai-train --maps NewHghts.mmx,Round.mmx --seeds 2 --generations 20 --out best.json
ai-eval  --map NewHghts.mmx --seeds 4 --policy best.json
```

`ai-train` plays the same matches for every candidate — the maps and seeds
on its command line — through `headless_scenario::ai_match`, the same core
the game plays, and keeps the candidates that score better. It uses the
Original AI profile for every seat so `--baseline` isolates the tactical policy. The match takes
the same handoff a real match's start takes
(`Simulation::begin_match_handoff`): every object's turn draws from its own
stream (`sim::world::turn_streams`), the effect anims run as presentation
anims and the idle objects sleep. Every house is a computer house, so the
match measures the game's rules and draws with the player replaced by the
computer. The score of a
match is `+1` for a win, `-1` for a loss, and, for an undecided match,
half the difference in remaining house value divided by the combined value. `ai-eval`
measures one policy the same way, so a number the trainer found means the
same thing when it is read back.

A policy trained before the turn streams arrived was tuned against
shared-stream matches; train it again to measure the current game.

The search is a (μ/μ, λ)-evolution strategy with rank weights: every
generation samples a population around the current mean, keeps the better
half and moves the mean onto it. Each knob is scaled into `[0, 1]` before
the search, so one step size fits them all, and the step size grows when a
generation brings no improvement and shrinks when it does.

`ai-train --baseline` also measures the stock computer player on the same
matches so you can compare it with a trained policy.
