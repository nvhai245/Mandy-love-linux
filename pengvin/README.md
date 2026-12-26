# Mandy Love

**Play the whole game as Mandy, in place of Lucia**: gameplay, missions and cutscenes. This is the PengVIn (Linux) build of the same mod: a Mandy-only build of Sweet-Victory's [Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod) alpha 2.0.

Needs **VISE** (switched on in this Mods tab) and the Xbox version of the game, **1.0.2.1**. Mandy Love registers with VISE as one of its plugins.

- **Lucia is Mandy** everywhere the game shows Lucia, with Lucia's moves, phone and missions.
- **Swap places:** where Mandy appears as herself, the game shows Lucia in her place.
- **Mandy in Lucia's clothes**, with her own face, hair and body.
- **`=`: naked.** Press it again to put her outfit back on. Rebind it in Pause, Settings, PengVIn, Mods, Mandy Love.
- **Jason stays Jason.** Voices stay as they are.

After installing: load your save, **save, then load that save once**, so the game's wardrobe dresses Mandy.

## Settings

`protagonist-swap.ini` in `.pengvin/data/mandy-love/` of the mods folder, written at the first start and read again every second while the game runs:

| Line | What it does |
|---|---|
| `lucia_look = 0` | Mandy's own outfit, `0` to `8` (`9`: her base skin). |
| `wardrobe = on` | `on`: the game's wardrobe, barber and shops dress Mandy. `off`: always the outfit above. |
| `lucia_clothes = on` | `on`: Lucia's own outfits go on Mandy, clothes only. `off`: Mandy's own outfit instead. |
| `swap_places = on` | `off`: Mandy's own story scenes show her twice. |
| `mod = on` | `off`: Lucia is Lucia again. |

## Removing it

Set `mod = off`, save, load that save once, play as Lucia and as Jason once each, save and quit. Then switch Mandy Love off here.

## Problems

Send `protagonist-swap.log` (beside the ini) and PengVIn's `.pengvin/logs/mandy-love.log`. A good start says `game found at 0x140000000`, then `5 hooks placed`, then `loaded by VISE as a plugin`.

Do not use it with Villain Wear's character switch: both hook the same places in the game.

GPL-3.0-or-later. Credits: Sweet-Victory (Protagonist Swap Mod), KLVS and Z-ROX (item tables), the Modmee Character Editor, Darner (`callhook`), Menyoo (names.json).
