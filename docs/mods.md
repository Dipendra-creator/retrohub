# Mods

A mod pack gives a game a **Mods** menu: switches and buttons that change the game while it runs,
such as infinite lives, a power-up or a level select. Every mod writes bytes into the console's
work RAM, which is how classic cheat devices and trainers worked. RetroHub doesn't change ROM
files; turning a mod off (or quitting the game) stops it.

RetroHub ships with a pack for **Super Mario Bros.** (NES). You can add packs for other games
yourself, as described below.

## Using mods

1. Start the game and press **F2**, or open the pause menu (Esc) and choose **Mods**. The item
   only appears for games that have a pack.
2. At the top you see live values read from the game, such as world, lives, coins, time and
   power-up.
3. Use **↑↓** to pick a mod and **Return** to switch it on or off, or to apply it. For choices,
   **←→** picks an option and Return applies it. You can also click. A controller works the same
   way (D-pad, A, B).
4. Resume the game. Mods that are on stay on until you switch them off, press *Turn all off*, or
   quit the game.

Mods are not saved between sessions. Mods that are on keep working after you load a save state
or reset.

## Super Mario Bros.

The pack matches the No-Intro dump *Super Mario Bros. (World)* / *(Japan, USA)* (CRC32
`3337EC46`), and any NES game in your library titled *Super Mario Bros.* Each mod was tested
with the FCEUmm core.

| Mod | Kind | What it does |
|---|---|---|
| Infinite lives | switch | Lives stay at 9. |
| Star power forever | switch | Mario stays invincible and defeats enemies by touching them. Pits still count. |
| No damage | switch | Enemies pass through Mario, who keeps flickering. Pits still count. |
| Fly (hold A) | switch | While on, holding the jump button keeps Mario rising. |
| Power-up | choice | Small, Super or Fire, right away. |
| Infinite time | switch | The timer stays at 999. |
| Clear enemies | once | Removes the enemies that are loaded right now. |
| Next coin gives a 1-up | once | Sets the coin count to 99. |
| Warp to level | choice | Any level from 1-1 to 8-4. It works through the game's own lose-a-life routine, so it costs a life (turn on *Infinite lives* first), and on your last life it ends the game. |

## Writing a mod pack

A pack is a TOML file. Put it in the `mods` folder of RetroHub's data folder:

- macOS: `~/Library/Application Support/RetroHub/mods/`
- Windows: `%APPDATA%\RetroHub\mods\`

Packs are loaded when RetroHub starts. A pack with the same `id` as a built-in one replaces it.
A file with a mistake is skipped, and the reason is written to the log. The built-in pack,
[`assets/mods/super-mario-bros.toml`](../assets/mods/super-mario-bros.toml), is a complete
example.

```toml
id = "my-game"                 # unique
name = "My Game"
system = "nes"                 # console id, as in docs/cores.md
crc32 = ["1234abcd"]           # ROM CRC32(s) without any header; optional
titles = ["My Game"]           # or match by library title (punctuation and "(USA)" tags ignored)
author = "you"
notes = "Shown under the list."

# Live values at the top of the menu.
[[watch]]
label = "Lives"
addrs = [0x075A]
add = 1                        # shown value = byte + add
# join = "-"                   # several addrs are joined with this
# labels = ["Small", "Big"]    # show names instead of numbers (index = byte)

# A switch: while on, the bytes are written before every frame.
[[mods]]
id = "lives"
name = "Infinite lives"
description = "Lives stay at 9."
category = "Player"            # mods are grouped by category, in order of appearance
type = "toggle"
set = [{ addr = 0x075A, value = 8 }]
# hold = "a"                   # only while this button is held on controller 1

# A one-off: written once when applied.
[[mods]]
id = "coins"
name = "99 coins"
category = "Game"
type = "action"
set = [{ addr = 0x075E, value = 99 }]

# A choice: the picked option is written once (or every frame with freeze = true).
[[mods]]
id = "power"
name = "Power-up"
category = "Player"
type = "choice"
# freeze = true
[[mods.options]]
label = "Small"
set = [{ addr = 0x0756, value = 0 }]
[[mods.options]]
label = "Fire"
set = [{ addr = 0x0756, value = 2 }]
```

Notes on the format:

- `addr` is an offset into the RAM the core reports as system RAM (`RETRO_MEMORY_SYSTEM_RAM`).
  On the NES that is CPU address `$0000–$07FF`. Other consoles map it differently, so check
  your core. Writes past the end of RAM are ignored. `value` is one byte (0–255).
- `hold` takes a RetroPad button: `a`, `b`, `x`, `y`, `l`, `r`, `l2`, `r2`, `l3`, `r3`, `start`,
  `select`, `up`, `down`, `left` or `right`.
- If a core doesn't expose its RAM, the menu says so and the mods do nothing.

To work out addresses, use a community RAM map for the game, and test with the headless runner.
It can freeze, poke and print RAM, and apply a pack's mods by id:

```sh
cargo run -p retro-core --bin retro-headless -- --core <core> --rom <rom> --system nes \
  --frames 900 --shots 500,900 --out /tmp/test --press start@110-160 \
  --freeze-from 450 --mod lives --mod power=Fire --watch 0x75a,0x756
```

Every option is described at the top of `crates/retro-core/src/bin/retro-headless.rs`.
