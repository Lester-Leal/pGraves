<p align="center">
  <img src="assets/logo.png" alt="Graves" width="128">
</p>

# Graves

A graves plugin for [Pumpkin](https://pumpkinmc.org). When a player dies, their items, armor and experience are stored in a chest at the place of death instead of being scattered on the ground. The grave is locked to its owner for a configurable time and can be emptied with a single click.

## Features

- Items, armor, off-hand and experience levels are kept in a grave chest where the player died
- One click returns everything, with armor equipped and items back in their original slots
- Graves are locked to their owner for a set time, with a live countdown above the chest
- Grave chests cannot be broken for their block, and nearby explosions are blocked
- Experience can be kept for the owner only, or shared once the grave unlocks
- Everything is configurable, including every message
- Items are stored in real chests, so they are saved with the world and survive restarts

## Requirements

- Pumpkin 0.3 (Minecraft Java 26.4)
- Plugin API `pumpkin:plugin@0.2.0`

Versions up to 0.2.1 target the removed `pumpkin:plugin@0.1.0` API and only load on Pumpkin 0.2.

## Installation

1. Copy `pGraves<version>.wasm` (e.g. `pGraves0.3.0.wasm`) into the server's `plugins/` folder.
2. Start the server. `plugins/data/graves/graves.toml` is created on first start.
3. Adjust the configuration and run `/graves reload`.

## Usage

When a player dies, a chest appears where they died and they get its coordinates in chat.

- **Right-click** the grave to get everything back.
- **Sneak + right-click** opens it as a normal chest.
- **Breaking** the grave also returns the items; the chest itself never drops.

If the inventory is full, whatever doesn't fit stays in the grave. An empty grave removes itself.

No grave is made when the `keepInventory` gamerule is on, when the player had no items, in a disabled world, or when there is no room nearby. In those cases items drop as usual.

## Commands

| Command | Description | Permission |
|---|---|---|
| `/graves` | Lists your graves, with location, lock time and stored experience | `graves:use` |
| `/graves reload` | Reloads `graves.toml` | `graves:admin` |

## Permissions

| Permission | Description | Default |
|---|---|---|
| `graves:use` | Use `/graves` | everyone |
| `graves:bypass` | Open and loot locked graves | op level 2 |
| `graves:admin` | Reload the configuration | op level 2 |

## Configuration

`plugins/data/graves/graves.toml`. Every key is optional; removed keys use their default value.

| Key | Default | Description |
|---|---|---|
| `grave.lock_seconds` | `300` | How long only the owner can open the grave. `0` disables the lock. |
| `grave.search_up` | `10` | How far up to look for space when the death spot is blocked |
| `grave.disabled_worlds` | `[]` | Worlds where no graves are made |
| `loot.quick_loot` | `true` | Right-click returns everything at once |
| `loot.sneak_to_open` | `true` | Sneak + right-click opens the chest instead |
| `loot.restore_original_slots` | `true` | Return items to their original slots and re-equip armor |
| `xp.store` | `true` | Keep experience in the grave instead of dropping orbs |
| `xp.keep_percent` | `100` | Share of experience that is kept |
| `xp.others_get_xp` | `true` | Whether other players get the experience from an unlocked grave |
| `label.enabled` | `true` | Show a floating label above graves |
| `label.text` | `☠ {player}'s grave` | Label text |
| `label.height` | `1.3` | Label height above the chest |
| `label.show_timer` | `true` | Show the remaining lock time under the label |
| `label.timer_text` | `Unlocks in {time}` | Countdown text |
| `label.unlocked_text` | `Unlocked` | Text once unlocked. Leave empty to hide. |
| `protection.explosion_proof` | `true` | Block explosions near graves |
| `protection.explosion_range_per_power` | `2.0` | Protected range per unit of explosion power (TNT is 4) |

All player messages are in the `[messages]` section. Available placeholders: `{player}`, `{x}`, `{y}`, `{z}`, `{world}`, `{minutes}`, `{seconds}`, `{xp}`, `{time}`.

## Notes

- Pumpkin only reports the centre of an explosion, not the blocks it affects, so an explosion within range of a grave is cancelled entirely. Nearby terrain is protected along with the grave.
- When `xp.keep_percent` is below 100, the rest of the experience is lost rather than dropped.
- Grave data is stored in `plugins/data/graves/graves.json`.

## Releases

Prebuilt `pGraves<version>.wasm` files are attached to each [release](https://github.com/Lester-Leal/pGraves/releases), together with a SHA-256 checksum.

To publish a new version, update `version` in `Cargo.toml`, add a section to `CHANGELOG.md`, then push a matching tag:

```sh
git tag v0.3.0
git push origin v0.3.0
```

The release workflow tests and builds the plugin and creates the GitHub release from the changelog.

## Building

Requires Rust 1.97 or newer with the `wasm32-wasip2` target.

```sh
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
```

The plugin is written to `target/wasm32-wasip2/release/graves.wasm` (release builds publish it as `pGraves<version>.wasm`). Run the unit tests on the host target:

```sh
cargo test --lib --target x86_64-pc-windows-msvc   # or your host triple
```

## License

Released under the [MIT License](LICENSE).
