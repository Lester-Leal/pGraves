use pumpkin_plugin_api::{
    Server,
    events::{BlockBreakEvent, BlockExplodeEvent, PlayerDeathEvent, PlayerInteractEvent},
    events::{EventHandler, InteractAction},
    events_wit::{
        BlockBreakEventData, BlockExplodeEventData, PlayerDeathEventData, PlayerInteractEventData,
    },
    scheduler::SchedulerExt,
};

use crate::service::{self, Access, uuid_of};
use crate::store::{config, graves};

pub struct DeathListener;

impl EventHandler<PlayerDeathEvent> for DeathListener {
    fn handle(&self, _: Server, e: PlayerDeathEventData) -> PlayerDeathEventData {
        service::create(&e.player);
        e
    }
}

pub struct InteractListener;

impl EventHandler<PlayerInteractEvent> for InteractListener {
    fn handle(&self, _: Server, mut e: PlayerInteractEventData) -> PlayerInteractEventData {
        if !matches!(e.action, InteractAction::RightClickBlock) {
            return e;
        }
        let Some(pos) = e.clicked_pos.as_ref().map(|b| (b.x, b.y, b.z)) else {
            return e;
        };
        match service::access(&e.player, pos) {
            Access::NotAGrave => {}
            Access::Locked(msg) => {
                e.player.send_system_message(msg, true);
                e.cancelled = true;
            }
            Access::Allowed(id) => {
                let cfg = config();
                let open_chest = cfg.loot.sneak_to_open && e.player.as_entity().is_sneaking();
                if cfg.loot.quick_loot && !open_chest {
                    e.cancelled = true;
                    service::loot(&e.player, id);
                }
            }
        }
        e
    }
}

/// Grave chests can't be broken; breaking one loots it instead.
pub struct BreakListener;

impl EventHandler<BlockBreakEvent> for BreakListener {
    fn handle(&self, server: Server, mut e: BlockBreakEventData) -> BlockBreakEventData {
        let Some(p) = e.player.as_ref() else { return e };
        let pos = (e.block_pos.x, e.block_pos.y, e.block_pos.z);
        match service::access(p, pos) {
            Access::NotAGrave => {}
            Access::Locked(msg) => {
                p.send_system_message(msg, true);
                e.cancelled = true;
            }
            Access::Allowed(id) => {
                e.cancelled = true;
                // Block-break handlers must not modify the world, so loot on the next tick.
                let looter = uuid_of(p);
                server.schedule_delayed_task(1, move |server| {
                    if let Some(p) = server
                        .get_all_players()
                        .into_iter()
                        .find(|p| uuid_of(p) == looter)
                    {
                        service::loot(&p, id);
                    }
                });
            }
        }
        e
    }
}

/// The event only exposes the centre and yield of the explosion, so any explosion close
/// enough to a grave is cancelled as a whole.
pub struct ExplosionListener;

impl EventHandler<BlockExplodeEvent> for ExplosionListener {
    fn handle(&self, _: Server, mut e: BlockExplodeEventData) -> BlockExplodeEventData {
        let cfg = config();
        if !cfg.protection.explosion_proof {
            return e;
        }
        let power = if e.yield_rate > 0.0 {
            1.0 / f64::from(e.yield_rate)
        } else {
            1.0
        };
        let range = power * cfg.protection.explosion_range_per_power + 1.0;
        let p = &e.block_pos;
        let center = (
            f64::from(p.x) + 0.5,
            f64::from(p.y) + 0.5,
            f64::from(p.z) + 0.5,
        );
        if graves().near(center, range) {
            e.cancelled = true;
        }
        e
    }
}
