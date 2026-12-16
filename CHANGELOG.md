# Changelog

## 0.3.0

- Ported to the Pumpkin plugin API `pumpkin:plugin@0.2.0` (Pumpkin 0.3). Pumpkin 0.3 no longer loads 0.1.0 plugins

## 0.2.1

- Fixed graves losing their lock (and their label staying behind) when the owner rejoined before the chunk had loaded

## 0.2.0

- Configuration file `graves.toml` with `/graves reload`
- Experience levels are stored in the grave and returned on recovery
- Option to keep a grave's experience for its owner only
- One-click recovery that re-equips armor and restores items to their original slots
- Sneak + right-click opens the grave as a regular chest
- Live lock countdown on the grave label
- Grave chests no longer drop as an item when broken
- Explosions near graves are blocked
- Armor and off-hand items are now stored in the grave

## 0.1.0

- Initial release: graves with an owner lock, floating label and `/graves`
