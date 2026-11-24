# One reverse search for a mass order

A rules key, off by default. With it off, every unit that walks to a cell
searches its own way there, as in the original game.

```ini
[VERA]
SharedGoalField=1   ; default off
```

Set the key in a mod's `rulesmd.ini` or in a map. It applies to the
simulation's batched path searches.

## What the original does

Every Foot that wants a path gets one of its own: `FootClass::Find_Path`
(`0x004D3920`) runs `AStar_pathfind_search` (`0x0042C900`), which asks the
Foot about every neighbour of every cell it expands (`Foot+1AC`,
`0x00429F54`). The search minimises the mover's own cost over the cells it
may enter, and the route it returns is the route the original game gives.

A player who selects six hundred tanks and clicks one cell gives all six
hundred the same destination, so all six hundred ask the same question and
each pays for a search of its own. VERA's path batch runs those searches side
by side, but it does not share them: the batch's cap answers about a hundred
a tick and the rest wait for the next.

## Which requests share a field

- The batch ranks qualifying goals by the number of waiting registrations,
  with cell coordinates breaking ties. It serves up to two goals per pass.
  The cost estimate uses the number of waiting movers and their estimated
  route lengths. Cache hits can save a build for a selected goal. They leave
  the selection unchanged after loading a save.
- The field gives each eligible vehicle the next step toward its goal on
  the ground walkability plane. Each step still goes through that mover's
  cell-entry check (`0x00429F54`). A rejected intermediate cell sends the
  request back to A*. The blocked-goal tail can end the path one step short
  (`0x0042A3F8`).
- Infantry, trains, and jam re-paths use A*. A bridge endpoint or a route
  that reaches a structural bridge also uses A* so it can choose the layer
  and height. A walking vehicle can use a field because eligibility follows
  the mover class (`0x0051BF90` and `0x0073F0A0` for infantry and vehicles).
- The normal zone ladder still admits the request. A successful field path
  can leave the A* corridor and goes through the same path finishing. The
  field uses step count, so several vehicles can converge on a narrow gap
  and queue there. A route that needs a tunnel jump falls back to A* if the
  field cannot supply an admissible ground path.
- The cache reuses fields while ground walkability stays the same. Opening
  or closing a ground cell invalidates the cached fields.

## Measuring a mass order

Generate a flat test map with `python -m tools.scale_map flat.map --size 500`.
Add `--vera-shared-goal-field` to generate the opt-in version. Run the same
march on both maps with `sim-bench --shared-goal`, which gives each house one
common destination. Compare field builds, expanded cells, deferred requests,
and frame times. Route choice and frame hashes can differ when the option
is enabled.

## Online play

The existing game build check refuses mixed builds. On the same build,
normal rules and authored-map agreement covers the key through the ordered
INI entries. Comments and formatting whitespace are ignored. A map with
`SharedGoalField=0` has a different digest from a map that omits the entry,
even though both leave the option off. After a rollback, the earlier build
uses its stock search and its existing room agreement.
