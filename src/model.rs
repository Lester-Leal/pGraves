use serde::{Deserialize, Serialize};

pub type BlockXyz = (i32, i32, i32);

/// Pseudo-slots for equipment; the main inventory uses 0..36.
pub const SLOT_HELMET: u32 = 100;
pub const SLOT_CHESTPLATE: u32 = 101;
pub const SLOT_LEGGINGS: u32 = 102;
pub const SLOT_BOOTS: u32 = 103;
pub const SLOT_OFF_HAND: u32 = 104;

pub fn is_equipment_slot(slot: u32) -> bool {
    (SLOT_HELMET..=SLOT_OFF_HAND).contains(&slot)
}

/// A grave record. The items themselves are stored in the chests and saved by the world.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grave {
    pub id: u64,
    pub owner: String,
    pub owner_name: String,
    pub world: String,
    /// Chest positions, bottom first.
    pub blocks: Vec<BlockXyz>,
    pub lock_secs_left: u32,
    /// UUID of the text display above the grave.
    #[serde(default)]
    pub label: Option<String>,
    /// Original slot of each stored item, in chest order.
    #[serde(default)]
    pub slots: Vec<u32>,
    #[serde(default)]
    pub xp: i32,
    #[serde(default)]
    pub xp_levels: i32,
}

impl Grave {
    pub fn has_xp(&self) -> bool {
        self.xp > 0 || self.xp_levels > 0
    }

    pub fn contains(&self, world: &str, pos: BlockXyz) -> bool {
        self.world == world && self.blocks.contains(&pos)
    }

    pub fn can_open(&self, player: &str, bypass: bool) -> bool {
        bypass || self.lock_secs_left == 0 || self.owner == player
    }
}

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Graves {
    pub next_id: u64,
    pub list: Vec<Grave>,
}

impl Graves {
    pub fn add(&mut self, mut grave: Grave) -> u64 {
        self.next_id += 1;
        grave.id = self.next_id;
        self.list.push(grave);
        self.next_id
    }

    pub fn get(&self, id: u64) -> Option<&Grave> {
        self.list.iter().find(|g| g.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Grave> {
        self.list.iter_mut().find(|g| g.id == id)
    }

    pub fn at(&self, world: &str, pos: BlockXyz) -> Option<&Grave> {
        self.list.iter().find(|g| g.contains(world, pos))
    }

    pub fn remove(&mut self, id: u64) -> Option<Grave> {
        let i = self.list.iter().position(|g| g.id == id)?;
        Some(self.list.remove(i))
    }

    pub fn of_owner<'a>(&'a self, owner: &'a str) -> impl Iterator<Item = &'a Grave> + 'a {
        self.list.iter().filter(move |g| g.owner == owner)
    }

    /// Whether any grave block lies within `range` of `center`. Explosion events carry no
    /// world, so every world is checked.
    pub fn near(&self, center: (f64, f64, f64), range: f64) -> bool {
        self.list.iter().flat_map(|g| &g.blocks).any(|&(x, y, z)| {
            let d = |a: i32, b: f64| f64::from(a) + 0.5 - b;
            d(x, center.0).hypot(d(y, center.1)).hypot(d(z, center.2)) <= range
        })
    }

    /// Advances every lock by one second. Returns whether anything changed.
    pub fn tick_second(&mut self) -> bool {
        let mut changed = false;
        for g in &mut self.list {
            if g.lock_secs_left > 0 {
                g.lock_secs_left -= 1;
                changed = true;
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grave_at(blocks: Vec<BlockXyz>) -> Grave {
        Grave {
            id: 0,
            owner: "owner".into(),
            owner_name: "Steve".into(),
            world: "world".into(),
            blocks,
            lock_secs_left: 2,
            label: None,
            slots: vec![],
            xp: 0,
            xp_levels: 0,
        }
    }

    #[test]
    fn access_and_locks() {
        let mut g = Graves::default();
        let id = g.add(grave_at(vec![(0, 64, 0), (0, 65, 0)]));
        assert!(g.get(id).is_some());
        let grave = g.at("world", (0, 65, 0)).unwrap();
        assert!(grave.can_open("owner", false));
        assert!(!grave.can_open("thief", false));
        assert!(grave.can_open("thief", true));
        assert!(g.at("world_nether", (0, 64, 0)).is_none());
        assert!(g.tick_second() && g.tick_second());
        assert!(!g.tick_second());
        assert!(g.at("world", (0, 64, 0)).unwrap().can_open("thief", false));
        assert_eq!(g.of_owner("owner").count(), 1);
        assert_eq!(g.remove(id).map(|x| x.id), Some(id));
        assert!(g.remove(id).is_none());
    }

    #[test]
    fn explosion_range() {
        let mut g = Graves::default();
        g.add(grave_at(vec![(10, 64, 10)]));
        assert!(g.near((10.5, 64.5, 13.5), 4.0));
        assert!(!g.near((10.5, 64.5, 20.5), 4.0));
    }

    #[test]
    fn json_round_trip() {
        let mut g = Graves::default();
        g.add(grave_at(vec![(1, 2, 3)]));
        g.list[0].label = Some("label-uuid".into());
        g.list[0].slots = vec![SLOT_HELMET, 0];
        g.list[0].xp = 77;
        g.list[0].xp_levels = 5;
        let back: Graves = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert_eq!(back, g);
    }

    #[test]
    fn loads_saves_from_older_versions() {
        let json = r#"{"next_id":1,"list":[{"id":1,"owner":"o","owner_name":"S","world":"world","blocks":[[1,2,3]],"lock_secs_left":0}]}"#;
        let g: Graves = serde_json::from_str(json).unwrap();
        assert_eq!(g.list[0].label, None);
        assert!(g.list[0].slots.is_empty() && !g.list[0].has_xp());
    }
}
