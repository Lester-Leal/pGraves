//! Graves for Pumpkin: a player's items and experience are kept in a locked chest where they
//! died, and can be recovered with a single click.

mod commands;
pub mod config;
mod label;
pub mod layout;
mod listeners;
pub mod model;
mod service;
mod store;

use std::sync::Mutex;

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata,
    events::{
        BlockBreakEvent, BlockExplodeEvent, EventPriority, PlayerDeathEvent, PlayerInteractEvent,
    },
    permission::{Permission, PermissionDefault, PermissionLevel},
    permissions,
    scheduler::SchedulerExt,
};
use tracing::{info, warn};

const PERM_USE: &str = "graves:use";

struct Graves;

impl Plugin for Graves {
    fn new() -> Self {
        Graves
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "graves".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: env!("CARGO_PKG_AUTHORS")
                .split(':')
                .filter(|a| !a.is_empty())
                .map(Into::into)
                .collect(),
            description: env!("CARGO_PKG_DESCRIPTION").into(),
            dependencies: vec![],
            permissions: vec![permissions::FS_WRITE_DATA.into()],
        }
    }

    fn on_load(&self, context: Context) -> pumpkin_plugin_api::Result<()> {
        store::init(context.get_data_folder());
        if let Err(e) = store::load_config() {
            warn!("Using default settings: {e}");
        }
        store::load_graves();

        let level_two = PermissionDefault::Op(PermissionLevel::Two);
        for (node, description, default) in [
            (PERM_USE, "List your own graves", PermissionDefault::Allow),
            (service::PERM_BYPASS, "Open and loot any grave", level_two),
            (commands::PERM_ADMIN, "Reload the configuration", level_two),
        ] {
            context.register_permission(&Permission {
                node: node.into(),
                description: description.into(),
                default,
                children: vec![],
            })?;
        }
        context.register_command(commands::build(), PERM_USE);

        context.register_event_handler::<PlayerDeathEvent, _>(
            listeners::DeathListener,
            EventPriority::Normal,
            true,
        )?;
        context.register_event_handler::<PlayerInteractEvent, _>(
            listeners::InteractListener,
            EventPriority::Normal,
            true,
        )?;
        context.register_event_handler::<BlockBreakEvent, _>(
            listeners::BreakListener,
            EventPriority::Normal,
            true,
        )?;
        context.register_event_handler::<BlockExplodeEvent, _>(
            listeners::ExplosionListener,
            EventPriority::Normal,
            true,
        )?;

        let since_save = Mutex::new(0u32);
        context
            .get_server()
            .schedule_repeating_task(20, 20, move |server| service::tick(&server, &since_save));

        info!("Loaded {} grave(s)", store::graves().list.len());
        Ok(())
    }

    fn on_unload(&self, _context: Context) -> pumpkin_plugin_api::Result<()> {
        store::save();
        Ok(())
    }
}

pumpkin_plugin_api::register_plugin!(Graves);
