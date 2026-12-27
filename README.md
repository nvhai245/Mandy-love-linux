# Mandy Love for Linux (PengVIn)

**Play the whole game as Mandy, in place of Lucia**: gameplay, missions and cutscenes, on Linux with
**PengVIn**. No menu, nothing to set up.

This is a Linux port of [Mandy Love](https://github.com/Cosatal/Mandy-love) by Cosatal, a
Mandy-only build of the [Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod)
alpha 2.0 by Sweet-Victory. All the hard work (the hooks that dress Lucia as another character, Swap
places) is theirs; this port builds the same code as a native PengVIn mod that loads through VISE.

**Works with:** the Xbox version of the game, **1.0.2.1** only, on **PengVIn** with VISE. No game
files are included; you need your own copy.

- **Only PengVIn is supported.** Other Linux runners (native VODKA, or larp and VODKA under
  Wine/Proton) are not supported or tested.
- It changes no game file: everything happens in memory while the game runs.
- For Mandy's voice too, use the PengVIn build of mandy-totalReplace beside it.

## What it does

- **Lucia is Mandy** everywhere the game shows Lucia: in the world, in missions, in cutscenes. Mandy
  keeps Lucia's moves, phone and missions.
- **Swap places is on:** in the scenes where Mandy appears as herself, the game shows Lucia in her
  place, so Mandy is never there twice.
- **Mandy in Lucia's clothes:** Mandy wears the outfits the game gives Lucia (the save's, the
  story's: the orange jumpsuit in prison...), in game and in cutscenes, with her own face, hair and
  body. Which pieces are clothes comes from the Z-ROX item tables (KLVS and Z-ROX), as in the Modmee
  Character Editor.
- **`=`: naked.** Press `=` in game to take Mandy's clothes off, again to put her outfit back on (as
  the Modmee Character Editor's Naked switch, with the Z-ROX tables).
- **Jason stays Jason.**
- **No menu, no list.** The original mod's F5 menu and its 312 characters are gone.
- Voices stay as they are.

## Requirements

- **PengVIn** for 1.0.2.1, with the game set up in it.
- **VISE**, installed and switched on in PengVIn's Launcher (Mods tab). Mandy Love loads as one of
  its plugins.
- **Rust** (`rustup`/`cargo`, which PengVIn needs anyway).
- A **PengVIn source tree**, for its mod interface and VISE bridge: `../PengVIn` beside this folder,
  else the one PengVIn installed (`~/.local/share/PengVIn/current/source`).

## Install

With the game closed, from this folder:

```bash
./install-pengvin.sh
```

It builds `pengvin/` into `libmandy_love.so`, installs it as `mandy-love/` in PengVIn's mods folder
beside `vise/`, and switches it on. Then:

1. Start the game from PengVIn as usual and load your save.
2. **Save, then load that save once.** After the change, the game's wardrobe only dresses Mandy
   after one load.

Options and folders:

```bash
./install-pengvin.sh --no-enable   # install, but switch it on yourself (Launcher, Mods, Mandy Love)
```

- `PENGVIN_SRC=/path/to/PengVIn` chooses the PengVIn source tree.
- `PENGVIN_MODS=/path/to/mods` chooses the mods folder. By default it is `[title] mods` in
  `~/.config/PengVIn/config.toml`, else `~/.local/share/PengVIn/mods`.

Run it again to update: it rebuilds and replaces the installed copy.

**Do not use it with Villain Wear's character switch**, the full Protagonist Swap Mod or other mods
that dress Lucia as someone else: they hook the same places.

## Settings (optional)

The settings file and the log are in the mod's data folder, `<mods>/.pengvin/data/mandy-love/`:
`protagonist-swap.ini` and `protagonist-swap.log`. The ini is written at the first start and read
again every second while the game runs: edit, save, it applies.

| Line | What it does |
|---|---|
| `lucia_look = 0` | Mandy's own outfit, from `0` to `8`. |
| `wardrobe = on` | `on`: the game's wardrobe, barber and shops dress Mandy. `off`: she always wears the outfit above. |
| `lucia_clothes = on` | `on`: Lucia's own outfits go on Mandy, clothes only (needs `wardrobe = on`). `off`: Mandy's own outfit in their place. |
| `swap_places = on` | `off`: Mandy's own story scenes show her twice. |
| `mod = on` | `off`: Lucia is Lucia again. |

**`=`** is a PengVIn hotkey: rebind it in Pause, Settings, PengVIn, Mods, Mandy Love.

## Removing the mod

A save made as Mandy keeps her clothes as Lucia's outfit. Before removing the mod:

1. Set `mod = off` in `protagonist-swap.ini`.
2. Save the game, then load that save once.
3. Play as Lucia and as Jason once each, then save again and quit.
4. Delete `mandy-love/` from PengVIn's mods folder (and `.pengvin/data/mandy-love/` if you want the
   settings gone too), or switch it off in the Launcher's Mods tab.

## Problems

Send `protagonist-swap.log` (in `<mods>/.pengvin/data/mandy-love/`). A good start says:

```
Protagonist Swap alpha 2.0 (Mandy-only build: Mandy in place of Lucia, no menu), PengVIn build loaded by PengVIn (pid ...)
game found at 0x140000000 (game_scarlett_master.exe 1.0.2.1)
5 hooks placed (dress, build, repeat filter, session, every frame)
loaded by VISE as a plugin
```

VISE's own log (`<mods>/.pengvin/logs/vise.log`) also says `VISE started native plugin: mandy-love`.

The upstream mod's known issues apply too: see its
[README](https://github.com/Sweet-Victory/protagonist-swap-mod#known-issues).

## How it is built

`install-pengvin.sh` builds it; by hand:

```bash
ln -sfn /path/to/PengVIn .pengvin-src
cargo build --release --manifest-path pengvin/Cargo.toml
```

The mod's logic is the same code as the Windows build, in `source/src/`. What differs for PengVIn is
in `pengvin/src/`: `lib.rs` (the PengVIn entry and the VISE registration), `hook.rs` and `mem.rs`
(hooks placed and memory read through PengVIn). The hooks are placed before the game starts. What
changed from upstream is listed in `source/README.txt`.

`mod/` and `Install.cmd` are the upstream Windows build and installer, kept as they came; they are
not used on Linux.

## Licence and credits

GPL-3.0-or-later (see `LICENSE`), like the mod it comes from. The complete source is in `source/`
and `pengvin/`.

- **Mandy Love** by [Cosatal](https://github.com/Cosatal/Mandy-love): the Mandy-only build this
  port comes from.
- **Protagonist Swap Mod** by [Sweet-Victory](https://github.com/Sweet-Victory/protagonist-swap-mod):
  everything this mod does.
- Its hook mechanism is ported from Darner (`callhook`, by TrustNo1 and Darner's contributors).
- Model keys from Menyoo DX12 3.1.0's names.json (MIT).
- **KLVS and Z-ROX**: the item tables in `source/src/zrox.rs` (which pieces are clothes and which
  are face, hair and body), GPL-3.0-or-later; see `source/NOTICE-Z-ROX.md`.
- **[Modmee Character Editor](https://github.com/Modmee/modmee-character-editor)** (GPL-3.0): the
  way Lucia's clothes are put on another character, ported to Rust here.
- **[VISE](https://github.com/letilav0/VISE)** and **PengVIn**: the plugin host and the Linux
  runtime it loads through.
