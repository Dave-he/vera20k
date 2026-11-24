#!/bin/sh
# Prepare a Yuri's Revenge folder the player already has, keep the files the
# engine reads, and point this checkout at them.
#
#     sh tools/game_files_setup.sh "<a Yuri's Revenge folder you already have>"
#
# The game files are EA's, and the tool reads the folder the player names: it
# downloads nothing, installs nothing and asks for no account. The retail copy
# stays in the ignored game-files/ folder of this checkout.
#
# The copy is staged and checked before it replaces the target, so a source
# that turns out to be incomplete leaves the working folder alone.

set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
source=${1:-}
target=${2:-"$root/game-files/yr"}

if [ -z "$source" ]; then
    echo 'usage: sh tools/game_files_setup.sh "<a Yuri'"'"'s Revenge folder you already have>"' >&2
    exit 1
fi

if [ ! -d "$source" ]; then
    echo "$source is not a folder" >&2
    exit 1
fi

cd "$root"
python3 -m tools.game_files prepare --source "$source" --target "$target"

echo
echo "running a headless match on the prepared copy"
# The install check above only proves the archives are there. A match loads the
# rules, the art and the AI and plays them, so it is what says the content
# works.
if ! python3 -m tools.game_files smoke --dir "$target"; then
    echo "the match did not run; the game folder is $target" >&2
    exit 1
fi

echo
echo "done. the game folder is $target"
echo "run the game with the executable this checkout built:"
echo "  cd $root"
echo "  $(cd "$root" && python3 -m tools.cargo_run --resolve vera20k --profile fast)"
