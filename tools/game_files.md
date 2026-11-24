# Local game files

VERA20k never ships retail game files. The engine reads them straight out of a
Yuri's Revenge installation: `ra2md.mix`, `ra2.mix` and their siblings are
opened from a game folder that the player owns. This page is how that folder is
found, checked and kept ready for the next launch.

The tool is `tools/game_files.py`; it decides nothing about what the game
needs. `verify` runs the engine's own installer check
(`vera20k --check-game-data`, the same read-only pass the Windows installer
runs before it copies anything), so the answer comes from the production
readers.

## Where the files come from

The retail archives are EA's, and they cannot be redistributed. The source is
the Yuri's Revenge folder the player already has: a copy of the game on a
disc, or an installation on a machine. Point the tool at that folder.

## Prepare the folder

```sh
# 1. Check a folder the player already has.
python -m tools.game_files verify --dir "<Yuri's Revenge folder>"

# 2. Fill the checkout's folder from it, check the copy, and point the
#    checkout at the result.
python -m tools.game_files prepare --source "<Yuri's Revenge folder>" --target game-files/yr
```

`game-files/` is ignored by Git, so a retail copy never lands in a commit.
`prepare` stages the copy beside the target, checks it there, and only then
replaces the target and writes `config.toml`; a source that turns out to be
incomplete leaves the working folder and the configuration untouched.

A target that already exists and that this tool did not make is refused, not
replaced: the tool never deletes a folder it did not write. A folder it made
carries the marker file `.vera20k-game-files`.

The copy keeps the archives and the data files the engine reads (`.mix`,
`.csf`, `.pal`, `.shp`, `.wav`, `.fnt`) plus the loose INIs, movies and
scenario files a folder may keep (`.ini`, `.bik`, `.yro`, `.yrm`, `.pkt`,
`.mmx`, `.mpr`, `.map`), and drops the executables and the installers. The
loose files stay because the engine resolves a name from the folder before the
archives, the way gamemd reads its disk files first: a loose `RULESMD.INI` or
a loose scenario pack is content, not clutter.

An installation puts the game in a subfolder of the install directory;
`prepare` and `verify` find the folder that holds `ra2md.mix` themselves.

The executable the checks use is this checkout's build. Name another one with
`--binary <vera20k>` or with `VERA20K_GAME_BINARY=<vera20k>`.

## The setup script

`tools/game_files_setup.sh` does the whole chain in one go:

```sh
sh tools/game_files_setup.sh "<Yuri's Revenge folder>"
```

It prepares the folder, writes `config.toml`, runs a headless match on the
copy and prints the executable to launch. It downloads nothing, installs
nothing and asks for no account: the folder the player names is the only
source it reads.

## What the checks say

`verify` runs the engine's installer check, which reports the retail files
that are missing. It is an installer check, not a launch proof: the files
alone do not say that the menu draws or that a match plays. `smoke` runs a
headless match on the folder, which loads the rules, the art and the AI and
plays them:

```sh
python -m tools.game_files smoke --dir game-files/yr
```

The setup script runs it after preparing the folder, so the one command ends
with the content proven rather than only present.

## Inventory a copy

```sh
python -m tools.game_files manifest --dir game-files/yr --out manifest.json
```

The manifest lists every file with its size and SHA-256. It is a fingerprint of
a copy the player owns, useful for telling two installations apart or for
checking that a copy is intact; the files themselves stay where they belong.
