//! Where graves go and where their items go back.

pub const CHEST_SLOTS: usize = 27;
/// A player carries at most 41 stacks, so two chests always suffice.
pub const MAX_CHESTS: usize = 2;
/// Hotbar and main inventory.
pub const MAIN_SLOTS: u32 = 36;

/// Blocks a grave chest may replace.
pub fn is_replaceable(block: &str) -> bool {
    matches!(
        block.trim_start_matches("minecraft:"),
        "air"
            | "cave_air"
            | "void_air"
            | "water"
            | "lava"
            | "short_grass"
            | "tall_grass"
            | "fern"
            | "large_fern"
            | "snow"
            | "fire"
            | "soul_fire"
            | "dead_bush"
            | "seagrass"
            | "tall_seagrass"
    )
}

pub fn chests_needed(stacks: usize) -> usize {
    stacks.div_ceil(CHEST_SLOTS).clamp(1, MAX_CHESTS)
}

/// Lowest y from `start_y` up to `start_y + search_up` with `height` free blocks stacked.
pub fn find_spot(
    start_y: i32,
    height: usize,
    search_up: i32,
    is_free: impl Fn(i32) -> bool,
) -> Option<i32> {
    let height = i32::try_from(height).ok()?;
    (start_y..=start_y.saturating_add(search_up.max(0))).find(|&y| (y..y + height).all(&is_free))
}

/// Picks a target slot for each item: its original slot when `restore_original` is set and
/// that slot is free, otherwise the first free main slot. `None` means the item doesn't fit.
pub fn plan_loot(
    original: &[Option<u32>],
    inv_size: u32,
    restore_original: bool,
    occupied: impl Fn(u32) -> bool,
) -> Vec<Option<u32>> {
    let mut taken: Vec<bool> = (0..inv_size).map(&occupied).collect();
    let claim = |slot: u32, taken: &mut Vec<bool>| match taken.get_mut(slot as usize) {
        Some(t) if !*t => {
            *t = true;
            true
        }
        _ => false,
    };
    let mut out: Vec<Option<u32>> = original
        .iter()
        .map(|o| o.filter(|&s| restore_original && claim(s, &mut taken)))
        .collect();
    for target in out.iter_mut().filter(|t| t.is_none()) {
        *target = (0..inv_size.min(MAIN_SLOTS)).find(|&s| claim(s, &mut taken));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chest_count() {
        assert_eq!(chests_needed(1), 1);
        assert_eq!(chests_needed(27), 1);
        assert_eq!(chests_needed(28), 2);
        assert_eq!(chests_needed(41), 2);
        assert_eq!(chests_needed(200), MAX_CHESTS);
    }

    #[test]
    fn spot_search() {
        let free = |y: i32| y >= 66;
        assert_eq!(find_spot(64, 1, 10, free), Some(66));
        assert_eq!(find_spot(64, 2, 10, free), Some(66));
        assert_eq!(find_spot(70, 2, 10, free), Some(70));
        assert_eq!(find_spot(64, 1, 1, free), None);
        let gap = |y: i32| y == 64 || y >= 67;
        assert_eq!(find_spot(64, 1, 10, gap), Some(64));
        assert_eq!(find_spot(64, 2, 10, gap), Some(67));
        assert_eq!(find_spot(0, 1, 10, |_| false), None);
    }

    #[test]
    fn replaceable_blocks() {
        assert!(
            is_replaceable("minecraft:air")
                && is_replaceable("water")
                && is_replaceable("minecraft:lava")
        );
        assert!(!is_replaceable("minecraft:stone") && !is_replaceable("minecraft:chest"));
    }

    #[test]
    fn loot_planning() {
        let original = [Some(35), Some(0), Some(5)];
        assert_eq!(
            plan_loot(&original, 36, true, |s| s == 0),
            vec![Some(35), Some(1), Some(5)]
        );
        assert_eq!(
            plan_loot(&original, 36, false, |s| s == 0),
            vec![Some(1), Some(2), Some(3)]
        );
        assert_eq!(
            plan_loot(&[None, None], 36, true, |_| false),
            vec![Some(0), Some(1)]
        );
        assert_eq!(plan_loot(&[Some(3)], 36, true, |_| true), vec![None]);
        assert_eq!(
            plan_loot(&[Some(2), Some(2)], 36, true, |_| false),
            vec![Some(2), Some(0)]
        );
    }
}
