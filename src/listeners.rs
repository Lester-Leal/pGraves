use pumpkin_plugin_api::{
    EventHandler, EventRef, Server,
    events::{BlockBreakEvent, BlockExplodeEvent, PlayerDeathEvent, PlayerInteractEvent},
    events_wit::InteractAction,
    scheduler,
};

use crate::service::{self, Access, uuid_of};
use crate::store::{config, graves};

pub struct DeathListener;

impl EventHandler<PlayerDeathEvent> for DeathListener {
    async fn handle(&self, _: Server, event: EventRef<'_, PlayerDeathEvent>) {
        if let Ok(e) = event.get() {
            service::create(&e.player).await;
        }
    }
}

pub struct InteractListener;

impl EventHandler<PlayerInteractEvent> for InteractListener {
    async fn handle(&self, _: Server, event: EventRef<'_, PlayerInteractEvent>) {
        let Ok(mut e) = event.get() else { return };
        if !matches!(e.action, InteractAction::RightClickBlock) {
            return;
        }
        let Some(pos) = e.clicked_pos.as_ref().map(|b| (b.x, b.y, b.z)) else {
            return;
        };
        match service::access(&e.player, pos).await {
            Access::NotAGrave => return,
            Access::Locked(msg) => {
                e.player.send_system_message(msg, true);
                e.cancelled = true;
            }
            Access::Allowed(id) => {
                let cfg = config();
                let open_chest = cfg.loot.sneak_to_open && e.player.as_entity().is_sneaking();
                if !cfg.loot.quick_loot || open_chest {
                    return;
                }
                e.cancelled = true;
                service::loot(&e.player, id).await;
            }
        }
        let _ = event.set(e);
    }
}

/// Grave chests can't be broken; breaking one loots it instead.
pub struct BreakListener;

impl EventHandler<BlockBreakEvent> for BreakListener {
    async fn handle(&self, _: Server, event: EventRef<'_, BlockBreakEvent>) {
        let Ok(mut e) = event.get() else { return };
        let Some(p) = e.player.as_ref() else { return };
        let pos = (e.block_pos.x, e.block_pos.y, e.block_pos.z);
        match service::access(p, pos).await {
            Access::NotAGrave => return,
            Access::Locked(msg) => {
                p.send_system_message(msg, true);
            }
            Access::Allowed(id) => {
                // Block-break handlers must not modify the world, so loot on the next tick.
                let looter = uuid_of(p);
                scheduler::schedule_delayed_task(1, move |server| async move {
                    if let Some(p) = server
                        .get_all_players()
                        .into_iter()
                        .find(|p| uuid_of(p) == looter)
                    {
                        service::loot(&p, id).await;
                    }
                });
            }
        }
        e.cancelled = true;
        let _ = event.set(e);
    }
}

/// Any explosion close enough to a grave is cancelled as a whole.
pub struct ExplosionListener;

impl EventHandler<BlockExplodeEvent> for ExplosionListener {
    async fn handle(&self, _: Server, event: EventRef<'_, BlockExplodeEvent>) {
        let cfg = config();
        if !cfg.protection.explosion_proof {
            return;
        }
        let Ok(mut e) = event.get() else { return };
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
            let _ = event.set(e);
        }
    }
}
