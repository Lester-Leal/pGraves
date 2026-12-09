//! `graves.toml`. Every key is optional and falls back to its default.

use serde::Deserialize;

/// Template written on first start. Kept in sync with the `Default` impls by a test.
pub const DEFAULT_TOML: &str = r#"# Graves configuration. Every key is optional: delete a line to use its default.
# Apply changes with /graves reload (op). Delete this file to regenerate it.
#
# Message placeholders: {player} {x} {y} {z} {world} {minutes} {seconds} {xp}

[grave]
# Seconds only the owner (and ops with graves:bypass) can open the grave. 0 = never locked.
lock_seconds = 300
# How many blocks up from the death spot to look for room for the chest(s).
search_up = 10
# Worlds where no grave is made (items drop as in vanilla), e.g. ["minigames"].
disabled_worlds = []

[loot]
# Right-click the grave to get everything back instantly (no chest screen).
quick_loot = true
# With quick_loot on, sneak + right-click opens the chest normally instead.
sneak_to_open = true
# Put items back in the exact slots they were in (armor back on, hotbar order kept),
# when those slots are free. Otherwise items go to any free slot.
restore_original_slots = true

[xp]
# Store the player's experience in the grave instead of dropping orbs.
store = true
# Percentage of the experience points kept in the grave (0-100).
keep_percent = 100
# Once the grave is unlocked, can other players take the XP too? If false, the XP stays in
# the grave for its owner (the grave remains until they collect it).
others_get_xp = true

[label]
# Floating text above the grave.
enabled = true
text = "☠ {player}'s grave"
# Height above the top chest, in blocks.
height = 1.3
# Second line with a live countdown of the lock, visible to everyone.
show_timer = true
# Placeholders: {time} (4:05), {minutes}, {seconds}.
timer_text = "Unlocks in {time}"
# Shown once the lock has run out (or when lock_seconds = 0). Empty = no second line.
unlocked_text = "Unlocked"

[protection]
# Explosions (TNT, creepers, ...) near a grave destroy no blocks at all.
explosion_proof = true
# How close an explosion counts as "near": power x this, plus 1 block. TNT has power 4.
explosion_range_per_power = 2.0

[messages]
created = "Your items are in a grave at {x} {y} {z} ({world}). Only you can open it for {minutes} minutes."
locked = "This is {player}'s grave. It unlocks in {minutes}m {seconds}s."
recovered = "You recovered your items{xp}."
partial = "Your inventory is full: some items are still in the grave."
no_room = "No room for a grave here; your items dropped on the ground."
failed = "Couldn't create a grave; your items dropped on the ground."
none = "You have no graves."
list_header = "Your graves:"
xp_owner_only = "The XP in this grave is kept for {player}."
"#;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Config {
    pub grave: GraveCfg,
    pub loot: LootCfg,
    pub xp: XpCfg,
    pub label: LabelCfg,
    pub protection: ProtectionCfg,
    pub messages: Messages,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct GraveCfg {
    pub lock_seconds: u32,
    pub search_up: i32,
    pub disabled_worlds: Vec<String>,
}

impl Default for GraveCfg {
    fn default() -> Self {
        Self {
            lock_seconds: 300,
            search_up: 10,
            disabled_worlds: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct LootCfg {
    pub quick_loot: bool,
    pub sneak_to_open: bool,
    pub restore_original_slots: bool,
}

impl Default for LootCfg {
    fn default() -> Self {
        Self {
            quick_loot: true,
            sneak_to_open: true,
            restore_original_slots: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct XpCfg {
    pub store: bool,
    pub keep_percent: u8,
    pub others_get_xp: bool,
}

impl Default for XpCfg {
    fn default() -> Self {
        Self {
            store: true,
            keep_percent: 100,
            others_get_xp: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct LabelCfg {
    pub enabled: bool,
    pub text: String,
    pub height: f64,
    pub show_timer: bool,
    pub timer_text: String,
    pub unlocked_text: String,
}

impl Default for LabelCfg {
    fn default() -> Self {
        Self {
            enabled: true,
            text: "☠ {player}'s grave".into(),
            height: 1.3,
            show_timer: true,
            timer_text: "Unlocks in {time}".into(),
            unlocked_text: "Unlocked".into(),
        }
    }
}

impl LabelCfg {
    /// Full label text for a grave owned by `owner` with `lock_secs` left.
    pub fn render(&self, owner: &str, lock_secs: u32) -> String {
        let name = fill(&self.text, &[("player", owner.to_string())]);
        if !self.show_timer {
            return name;
        }
        let second = if lock_secs > 0 {
            let (m, s) = (lock_secs / 60, lock_secs % 60);
            fill(
                &self.timer_text,
                &[
                    ("time", format!("{m}:{s:02}")),
                    ("minutes", m.to_string()),
                    ("seconds", s.to_string()),
                ],
            )
        } else {
            self.unlocked_text.clone()
        };
        if second.is_empty() {
            name
        } else {
            format!("{name}\n{second}")
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct ProtectionCfg {
    pub explosion_proof: bool,
    pub explosion_range_per_power: f64,
}

impl Default for ProtectionCfg {
    fn default() -> Self {
        Self {
            explosion_proof: true,
            explosion_range_per_power: 2.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct Messages {
    pub created: String,
    pub locked: String,
    pub recovered: String,
    pub partial: String,
    pub no_room: String,
    pub failed: String,
    pub none: String,
    pub list_header: String,
    pub xp_owner_only: String,
}

impl Default for Messages {
    fn default() -> Self {
        Self {
            created: "Your items are in a grave at {x} {y} {z} ({world}). Only you can open it for {minutes} minutes.".into(),
            locked: "This is {player}'s grave. It unlocks in {minutes}m {seconds}s.".into(),
            recovered: "You recovered your items{xp}.".into(),
            partial: "Your inventory is full: some items are still in the grave.".into(),
            no_room: "No room for a grave here; your items dropped on the ground.".into(),
            failed: "Couldn't create a grave; your items dropped on the ground.".into(),
            none: "You have no graves.".into(),
            list_header: "Your graves:".into(),
            xp_owner_only: "The XP in this grave is kept for {player}.".into(),
        }
    }
}

impl Config {
    pub fn parse(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| e.to_string())
    }

    /// (levels, points-into-level) to store for a player at `level` with `points` into it.
    /// Pumpkin keeps XP as level + points within that level, so both are stored.
    pub fn stored_xp(&self, level: i32, points: i32) -> (i32, i32) {
        if !self.xp.store {
            return (0, 0);
        }
        let pct = i64::from(self.xp.keep_percent.min(100));
        let keep = |v: i32| i32::try_from(i64::from(v.max(0)) * pct / 100).unwrap_or(0);
        (keep(level), keep(points))
    }
}

/// Fills `{name}` placeholders. Unknown placeholders are left as they are.
pub fn fill(template: &str, vars: &[(&str, String)]) -> String {
    let mut out = template.to_string();
    for (k, v) in vars {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_file_matches_defaults() {
        assert_eq!(Config::parse(DEFAULT_TOML).unwrap(), Config::default());
    }

    #[test]
    fn partial_file_keeps_other_defaults() {
        let c = Config::parse("[grave]\nlock_seconds = 0\n[xp]\nkeep_percent = 50\n").unwrap();
        assert_eq!(c.grave.lock_seconds, 0);
        assert_eq!(c.grave.search_up, 10);
        assert_eq!(c.xp.keep_percent, 50);
        assert!(c.loot.quick_loot);
        assert_eq!(c.stored_xp(63, 101), (31, 50));
    }

    #[test]
    fn bad_file_is_an_error() {
        assert!(Config::parse("[grave]\nlock_seconds = \"soon\"").is_err());
    }

    #[test]
    fn xp_rules() {
        let mut c = Config::default();
        assert_eq!(
            c.stored_xp(63, 157),
            (63, 157),
            "level 63 must come back as level 63"
        );
        assert_eq!(c.stored_xp(-1, -5), (0, 0));
        c.xp.keep_percent = 200; // clamped to 100
        assert_eq!(c.stored_xp(10, 3), (10, 3));
        c.xp.store = false;
        assert_eq!(c.stored_xp(10, 3), (0, 0));
    }

    #[test]
    fn label_with_timer() {
        let mut l = LabelCfg::default();
        assert_eq!(l.render("Steve", 245), "☠ Steve's grave\nUnlocks in 4:05");
        assert_eq!(l.render("Steve", 0), "☠ Steve's grave\nUnlocked");
        l.unlocked_text.clear();
        assert_eq!(l.render("Steve", 0), "☠ Steve's grave");
        l.show_timer = false;
        assert_eq!(l.render("Steve", 245), "☠ Steve's grave");
    }

    #[test]
    fn placeholders() {
        let s = fill(
            "{player} at {x} {y} {unknown}",
            &[
                ("player", "Steve".into()),
                ("x", "1".into()),
                ("y", "2".into()),
            ],
        );
        assert_eq!(s, "Steve at 1 2 {unknown}");
    }
}
