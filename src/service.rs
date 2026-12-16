//! Creating, looting and maintaining graves.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use pumpkin_plugin_api::{
    GameRule, GameRuleValue, ItemStack, Server,
    block_entity::{BlockEntityType, ContainerBlockEntity},
    common::BlockPos,
    player::{Player, PlayerInventory},
    text::TextComponent,
    world::{BlockFlags, EquipmentSlot, World},
};

use crate::config::fill;
use crate::label;
use crate::layout::{CHEST_SLOTS, chests_needed, find_spot, is_replaceable, plan_loot};
use crate::model::{
    BlockXyz, Grave, SLOT_BOOTS, SLOT_CHESTPLATE, SLOT_HELMET, SLOT_LEGGINGS, SLOT_OFF_HAND,
    is_equipment_slot,
};
use crate::store::{config, graves, save};

pub const PERM_BYPASS: &str = "graves:bypass";

/// Graves farther than this from every player are skipped: their chunk may not be loaded.
const ACTIVE_RADIUS: f64 = 48.0;
/// Lock countdowns are written to disk at least this often, in seconds.
const SAVE_INTERVAL: u32 = 30;

static SINCE_SAVE: AtomicU32 = AtomicU32::new(0);
/// Set while a tick runs: host calls are async, so a slow tick could overlap the next one.
static TICKING: AtomicBool = AtomicBool::new(false);

pub fn text(s: &str) -> TextComponent {
    TextComponent::text(s)
}

pub fn uuid_of(p: &Player) -> String {
    p.get_id().to_string()
}

pub fn xp_text(levels: i32, points: i32) -> String {
    format!("{levels} levels + {points} XP")
}

fn bpos((x, y, z): BlockXyz) -> BlockPos {
    BlockPos { x, y, z }
}

async fn set_air(world: &World, pos: BlockXyz) {
    world
        .set_block_by_name(
            bpos(pos),
            "minecraft:air".into(),
            BlockFlags::NOTIFY_LISTENERS,
        )
        .await;
}

fn container_at(world: &World, pos: BlockXyz) -> Option<ContainerBlockEntity> {
    match world.get_block_entity(bpos(pos))? {
        BlockEntityType::ChestBlockEntity(c) => Some(c.get_container()),
        _ => None,
    }
}

/// Everything `clear_all` removes: the 36 main slots plus armor and off-hand.
async fn collect_items(inv: &PlayerInventory) -> Vec<(u32, ItemStack)> {
    let main = inv.as_inventory();
    let mut items: Vec<(u32, ItemStack)> = (0..main.get_size())
        .filter_map(|s| main.get_item(s).map(|i| (s, i)))
        .collect();
    let equipment = [
        (SLOT_HELMET, inv.get_helmet()),
        (SLOT_CHESTPLATE, inv.get_chestplate()),
        (SLOT_LEGGINGS, inv.get_leggings()),
        (SLOT_BOOTS, inv.get_boots()),
        (SLOT_OFF_HAND, inv.get_off_hand()),
    ];
    items.extend(
        equipment
            .into_iter()
            .filter_map(|(slot, item)| item.map(|i| (slot, i))),
    );
    let mut kept = Vec::with_capacity(items.len());
    for (slot, item) in items {
        if item.get_count().await > 0 {
            kept.push((slot, item));
        }
    }
    kept
}

/// Called from the death event. The server ignores the event's `keep_inventory` flag, so the
/// inventory has to be moved before the handler returns. Any early return leaves the vanilla
/// drop untouched.
pub async fn create(p: &Player) {
    let cfg = config();
    let world = p.get_world();
    let world_name = world.get_name();
    if cfg.grave.disabled_worlds.contains(&world_name)
        || matches!(
            world.get_game_rule(GameRule::KeepInventory),
            GameRuleValue::Bool(true)
        )
    {
        return;
    }
    let inv = p.get_inventory();
    let items = collect_items(&inv).await;
    if items.is_empty() {
        return;
    }

    let death = p.get_position();
    let (x, z) = (death.0.floor() as i32, death.2.floor() as i32);
    let chests = chests_needed(items.len());
    let free = |y: i32| is_replaceable(&world.get_block(bpos((x, y, z))).name);
    let Some(y) = find_spot(death.1.floor() as i32, chests, cfg.grave.search_up, free) else {
        p.send_system_message(text(&cfg.messages.no_room), false);
        return;
    };
    let blocks: Vec<BlockXyz> = (0..chests).map(|i| (x, y + i as i32, z)).collect();

    let mut containers = Vec::with_capacity(blocks.len());
    for &b in &blocks {
        world
            .set_block_by_name(
                bpos(b),
                "minecraft:chest".into(),
                BlockFlags::NOTIFY_LISTENERS,
            )
            .await;
        containers.extend(container_at(&world, b));
    }
    if containers.len() < blocks.len() || items.len() > containers.len() * CHEST_SLOTS {
        for &b in &blocks {
            set_air(&world, b).await;
        }
        p.send_system_message(text(&cfg.messages.failed), false);
        return;
    }

    let mut slots = Vec::with_capacity(items.len());
    for (n, (slot, item)) in items.into_iter().enumerate() {
        containers[n / CHEST_SLOTS]
            .set_stack((n % CHEST_SLOTS) as u32, Some(item))
            .await;
        slots.push(slot);
    }
    inv.clear_all().await;

    // Experience is stored as level plus progress points; zeroing both stops the orb drop.
    let (xp_levels, xp) = cfg.stored_xp(p.get_experience_level(), p.get_experience_points());
    if cfg.xp.store {
        p.set_experience_points(0).await;
        p.set_experience_level(0).await;
        p.set_experience_progress(0.0).await;
    }

    let name = p.get_name();
    let label_text = cfg.label.render(&name, cfg.grave.lock_seconds);
    let spawned = label::spawn(&world, blocks[blocks.len() - 1], &label_text, &cfg).await;
    let id = graves().add(Grave {
        id: 0,
        owner: uuid_of(p),
        owner_name: name,
        world: world_name.clone(),
        blocks,
        lock_secs_left: cfg.grave.lock_seconds,
        label: spawned.as_ref().map(|(uuid, _)| uuid.clone()),
        slots,
        xp,
        xp_levels,
    });
    if let Some((_, handle)) = spawned {
        label::remember(id, handle, label_text);
    }
    save();

    let vars = [
        ("x", x.to_string()),
        ("y", y.to_string()),
        ("z", z.to_string()),
        ("world", world_name),
        ("minutes", (cfg.grave.lock_seconds / 60).to_string()),
        ("xp", xp_text(xp_levels, xp)),
    ];
    p.send_system_message(text(&fill(&cfg.messages.created, &vars)), false);
}

/// Removes the grave's chests (without dropping them), its label and its record.
pub async fn remove(world: &World, id: u64) {
    let Some(g) = graves().remove(id) else { return };
    for &b in &g.blocks {
        set_air(world, b).await;
    }
    label::remove(world, id, g.label.as_deref());
}

fn equipment_slot(slot: u32) -> Option<EquipmentSlot> {
    match slot {
        SLOT_HELMET => Some(EquipmentSlot::Head),
        SLOT_CHESTPLATE => Some(EquipmentSlot::Chest),
        SLOT_LEGGINGS => Some(EquipmentSlot::Legs),
        SLOT_BOOTS => Some(EquipmentSlot::Feet),
        SLOT_OFF_HAND => Some(EquipmentSlot::OffHand),
        _ => None,
    }
}

fn get_equipped(inv: &PlayerInventory, slot: u32) -> Option<ItemStack> {
    match slot {
        SLOT_HELMET => inv.get_helmet(),
        SLOT_CHESTPLATE => inv.get_chestplate(),
        SLOT_LEGGINGS => inv.get_leggings(),
        SLOT_BOOTS => inv.get_boots(),
        _ => inv.get_off_hand(),
    }
}

async fn set_equipped(inv: &PlayerInventory, slot: u32, item: Option<ItemStack>) {
    match slot {
        SLOT_HELMET => inv.set_helmet(item).await,
        SLOT_CHESTPLATE => inv.set_chestplate(item).await,
        SLOT_LEGGINGS => inv.set_leggings(item).await,
        SLOT_BOOTS => inv.set_boots(item).await,
        _ => inv.set_off_hand(item).await,
    }
}

/// Equips the item if the slot is empty. `set_helmet` and friends only update the wearer's
/// own screen, so the stack is re-applied through `set_equipment`, which broadcasts it.
async fn try_equip(
    p: &Player,
    inv: &PlayerInventory,
    slot: u32,
    item: impl FnOnce() -> Option<ItemStack>,
) -> bool {
    let Some(equipment) = equipment_slot(slot) else {
        return false;
    };
    if get_equipped(inv, slot).is_some() {
        return false;
    }
    set_equipped(inv, slot, item()).await;
    if let Some(living) = p.as_entity().as_living() {
        living
            .set_equipment(equipment, get_equipped(inv, slot))
            .await;
    }
    true
}

/// Gives the contents of grave `id` to `p`, original slots first, then the stored XP.
pub async fn loot(p: &Player, id: u64) {
    let cfg = config();
    let Some(g) = graves().get(id).cloned() else {
        return;
    };
    let world = p.get_world();
    let containers: Vec<Option<ContainerBlockEntity>> =
        g.blocks.iter().map(|&b| container_at(&world, b)).collect();
    let take = |chest: usize, slot: u32| {
        containers
            .get(chest)
            .and_then(Option::as_ref)
            .and_then(|c| c.remove_stack(slot))
    };

    // (chest, chest slot, original player slot)
    let mut stored: Vec<(usize, u32, Option<u32>)> = Vec::new();
    for (ci, cont) in containers.iter().enumerate() {
        let Some(cont) = cont else { continue };
        for s in 0..cont.get_size() {
            if cont.get_stack(s).is_some() {
                stored.push((ci, s, g.slots.get(ci * CHEST_SLOTS + s as usize).copied()));
            }
        }
    }

    let inv = p.get_inventory();
    let mut rest = Vec::with_capacity(stored.len());
    for (ci, s, orig) in stored {
        let equipped = cfg.loot.restore_original_slots
            && orig.is_some_and(is_equipment_slot)
            && try_equip(p, &inv, orig.unwrap_or_default(), || take(ci, s)).await;
        if !equipped {
            rest.push((ci, s, orig.filter(|&o| !is_equipment_slot(o))));
        }
    }

    let main = inv.as_inventory();
    let originals: Vec<Option<u32>> = rest.iter().map(|r| r.2).collect();
    let plan = plan_loot(
        &originals,
        main.get_size(),
        cfg.loot.restore_original_slots,
        |s| main.get_item(s).is_some(),
    );
    let mut leftover = false;
    for (&(ci, s, _), target) in rest.iter().zip(&plan) {
        match target {
            Some(t) => {
                if let Some(item) = take(ci, s) {
                    main.set_item(*t, Some(item)).await;
                }
            }
            None => leftover = true,
        }
    }

    let gets_xp = g.has_xp() && (uuid_of(p) == g.owner || cfg.xp.others_get_xp);
    if gets_xp {
        p.add_experience_levels(g.xp_levels).await;
        p.add_experience_points(g.xp).await;
        if let Some(stored) = graves().get_mut(id) {
            stored.xp = 0;
            stored.xp_levels = 0;
        }
    }
    let xp_reserved = g.has_xp() && !gets_xp;

    if leftover {
        p.send_system_message(text(&cfg.messages.partial), false);
    } else {
        if !xp_reserved {
            remove(&world, id).await;
        }
        let xp = if gets_xp {
            format!(" and {}", xp_text(g.xp_levels, g.xp))
        } else {
            String::new()
        };
        p.send_system_message(text(&fill(&cfg.messages.recovered, &[("xp", xp)])), false);
        if xp_reserved {
            let msg = fill(
                &cfg.messages.xp_owner_only,
                &[("player", g.owner_name.clone())],
            );
            p.send_system_message(text(&msg), false);
        }
    }
    save();
}

pub enum Access {
    NotAGrave,
    Locked(TextComponent),
    Allowed(u64),
}

pub async fn access(p: &Player, pos: BlockXyz) -> Access {
    let world = p.get_world().get_name();
    let uuid = uuid_of(p);
    let found = graves().at(&world, pos).map(|g| {
        (
            g.id,
            g.can_open(&uuid, false),
            g.owner_name.clone(),
            g.lock_secs_left,
        )
    });
    let Some((id, allowed, owner, secs)) = found else {
        return Access::NotAGrave;
    };
    if allowed || p.has_permission(PERM_BYPASS.into()).await {
        return Access::Allowed(id);
    }
    let vars = [
        ("player", owner),
        ("minutes", (secs / 60).to_string()),
        ("seconds", (secs % 60).to_string()),
    ];
    Access::Locked(text(&fill(&config().messages.locked, &vars)))
}

/// Runs once a second: counts down locks, refreshes labels and clears out empty graves.
pub async fn tick(server: &Server) {
    if TICKING.swap(true, Ordering::AcqRel) {
        return;
    }
    tick_inner(server).await;
    TICKING.store(false, Ordering::Release);
}

async fn tick_inner(server: &Server) {
    let lock_changed = graves().tick_second();
    let snapshot: Vec<Grave> = graves().list.clone();
    let players: Vec<(String, (f64, f64, f64))> = server
        .get_all_players()
        .iter()
        .map(|p| (p.get_world().get_name(), p.get_position()))
        .collect();
    let cfg = config();

    let mut removed = false;
    for g in snapshot {
        let Some(&(gx, _, gz)) = g.blocks.first() else {
            continue;
        };
        let active = players.iter().any(|(w, (px, _, pz))| {
            *w == g.world && (px - f64::from(gx)).hypot(pz - f64::from(gz)) < ACTIVE_RADIUS
        });
        let Some(world) = server.get_world_by_name(&g.world) else {
            continue;
        };
        // An unloaded chunk reports no chest (it would look broken), and its label is
        // respawned as a new entity on reload, so the cached handle goes stale.
        if !active || world.get_chunk(gx >> 4, gz >> 4).is_none() {
            label::forget(g.id);
            continue;
        }
        let containers: Vec<_> = g.blocks.iter().map(|&b| container_at(&world, b)).collect();
        let broken = containers.iter().all(Option::is_none);
        let empty = containers
            .iter()
            .all(|c| c.as_ref().is_none_or(ContainerBlockEntity::is_empty));
        if broken || (empty && !g.has_xp()) {
            remove(&world, g.id).await;
            removed = true;
        } else if let Some(uuid) = &g.label {
            label::update(
                &world,
                g.id,
                uuid,
                &cfg.label.render(&g.owner_name, g.lock_secs_left),
            );
        }
    }

    let due = SINCE_SAVE.fetch_add(1, Ordering::Relaxed) + 1 >= SAVE_INTERVAL;
    if due || removed {
        SINCE_SAVE.store(0, Ordering::Relaxed);
    }
    if removed || (lock_changed && due) {
        save();
    }
}
