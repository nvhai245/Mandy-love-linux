#!/usr/bin/env bash
# Builds Mandy Love for PengVIn (Linux) and installs it into PengVIn's mods folder, beside VISE.
#
#   ./install-pengvin.sh              build, install and switch it on
#   ./install-pengvin.sh --no-enable  build and install; switch it on yourself in the Launcher's Mods tab
#
# Where things are (each can be set):
#   PENGVIN_SRC   a PengVIn source tree (for its mod interface and VISE bridge). Default: ../PengVIn
#                 beside this folder, else the one PengVIn installed (~/.local/share/PengVIn/current/source).
#   PENGVIN_MODS  PengVIn's mods folder. Default: [title] mods in ~/.config/PengVIn/config.toml,
#                 else ~/.local/share/PengVIn/mods.
# Nothing of the game's files is touched. Close the game first.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
enable=1
for arg in "$@"; do
    case "$arg" in
        --no-enable) enable=0 ;;
        -h|--help) sed -n '2,13p' "$0"; exit 0 ;;
        *) echo "unknown option: $arg" >&2; exit 2 ;;
    esac
done

data_home="${XDG_DATA_HOME:-$HOME/.local/share}"
config_home="${XDG_CONFIG_HOME:-$HOME/.config}"

# 1. PengVIn's source, for pengvin-mod and vise-bridge.
src="${PENGVIN_SRC:-}"
if [[ -z "$src" ]]; then
    for candidate in "$here/../PengVIn" "$here/../PengVin" "$data_home/PengVIn/current/source"; do
        if [[ -f "$candidate/mods/vise-bridge/Cargo.toml" ]]; then src="$candidate"; break; fi
    done
fi
if [[ -z "$src" || ! -f "$src/mods/vise-bridge/Cargo.toml" ]]; then
    echo "No PengVIn source tree found (it needs mods/vise-bridge). Set PENGVIN_SRC=/path/to/PengVIn." >&2
    exit 1
fi
src="$(cd "$src" && pwd)"
ln -sfn "$src" "$here/.pengvin-src"
echo "PengVIn source: $src"

# 2. Build.
cargo build --release --manifest-path "$here/pengvin/Cargo.toml"
lib="$here/pengvin/target/release/libmandy_love.so"
[[ -f "$lib" ]] || { echo "the build made no $lib" >&2; exit 1; }

# 3. The mods folder.
mods="${PENGVIN_MODS:-}"
if [[ -z "$mods" && -f "$config_home/PengVIn/config.toml" ]]; then
    mods="$(awk '
        /^[[:space:]]*\[/ { section = $0; gsub(/[[:space:]]/, "", section) }
        section == "[title]" && /^[[:space:]]*mods[[:space:]]*=/ {
            sub(/^[^=]*=[[:space:]]*/, ""); sub(/[[:space:]]*(#.*)?$/, ""); gsub(/^"|"$/, ""); print; exit
        }' "$config_home/PengVIn/config.toml")"
fi
mods="${mods:-$data_home/PengVIn/mods}"
mods="${mods/#\~/$HOME}"
mkdir -p "$mods"
echo "PengVIn mods folder: $mods"
if [[ ! -f "$mods/vise/mod.toml" ]]; then
    echo "warning: VISE is not in that folder. Mandy Love loads through VISE: install VISE from the Launcher's Mods tab first." >&2
fi

# 4. The package: mods/mandy-love/{mod.toml, libmandy_love.so, README.md}. Written to a new folder,
# then put in place, so a half-copied package is never seen.
dest="$mods/mandy-love"
tmp="$mods/.mandy-love.new"
rm -rf "$tmp"
mkdir -p "$tmp"
install -m 0644 "$here/pengvin/mod.toml" "$tmp/mod.toml"
install -m 0755 "$lib" "$tmp/libmandy_love.so"
install -m 0644 "$here/pengvin/README.md" "$tmp/README.md"
rm -rf "$dest"
mv "$tmp" "$dest"
echo "installed: $dest"

# 5. Switched on in PengVIn's own list (.pengvin/state.toml, [enabled] mandy-love = true).
state="$mods/.pengvin/state.toml"
if [[ "$enable" == 1 ]]; then
    mkdir -p "$mods/.pengvin"
    touch "$state"
    if grep -qE '^[[:space:]]*"?mandy-love"?[[:space:]]*=' "$state"; then
        sed -i -E 's/^([[:space:]]*"?mandy-love"?[[:space:]]*=).*/\1 true/' "$state"
    elif grep -qE '^[[:space:]]*\[enabled\][[:space:]]*$' "$state"; then
        sed -i -E '0,/^[[:space:]]*\[enabled\][[:space:]]*$/s//[enabled]\nmandy-love = true/' "$state"
    else
        printf '\n[enabled]\nmandy-love = true\n' >> "$state"
    fi
    if ! grep -qE '^[[:space:]]*"?vise"?[[:space:]]*=[[:space:]]*true' "$state"; then
        echo "warning: VISE is not switched on in $state: switch it on in the Launcher's Mods tab." >&2
    fi
    echo "switched on in $state"
else
    echo "switch it on in the PengVIn Launcher: Mods, Mandy Love."
fi
if grep -qE '^[[:space:]]*"?villain-wear"?[[:space:]]*=[[:space:]]*true' "$state" 2>/dev/null; then
    echo "warning: Villain Wear is on. It hooks the same places in the game; switch one of the two off." >&2
fi

echo
echo "Start the game from PengVIn as usual: Lucia is Mandy. Then save, and load that save once."
echo "Settings and log: $mods/.pengvin/data/mandy-love/ (protagonist-swap.ini, protagonist-swap.log)"
