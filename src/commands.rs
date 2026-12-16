use pumpkin_plugin_api::{
    Server,
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
};

use crate::service::{text, uuid_of, xp_text};
use crate::store::{config, graves, load_config};

pub const PERM_ADMIN: &str = "graves:admin";

pub fn build() -> Command {
    Command::new(&["graves".to_string()], "List your graves")
        .execute(List)
        .then(CommandNode::literal("reload").execute(Reload))
}

struct List;

impl CommandHandler for List {
    async fn handle(
        &self,
        sender: CommandSender,
        _: Server,
        _: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        let p = sender
            .as_player()
            .ok_or_else(|| CommandError::CommandFailed(text("Only players have graves.")))?;
        let uuid = uuid_of(&p);
        let cfg = config();
        let lines: Vec<String> = graves()
            .of_owner(&uuid)
            .filter_map(|g| {
                let (x, y, z) = *g.blocks.first()?;
                let lock = if g.lock_secs_left > 0 {
                    format!(", locked {}s", g.lock_secs_left)
                } else {
                    String::new()
                };
                let xp = if g.has_xp() {
                    format!(", {}", xp_text(g.xp_levels, g.xp))
                } else {
                    String::new()
                };
                Some(format!("- {x} {y} {z} in {}{lock}{xp}", g.world))
            })
            .collect();
        let msg = if lines.is_empty() {
            cfg.messages.none
        } else {
            format!("{}\n{}", cfg.messages.list_header, lines.join("\n"))
        };
        sender.send_message(text(&msg));
        Ok(1)
    }
}

struct Reload;

impl CommandHandler for Reload {
    async fn handle(
        &self,
        sender: CommandSender,
        _: Server,
        _: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        if !sender.has_permission(PERM_ADMIN.into()).await {
            return Err(CommandError::PermissionDenied);
        }
        match load_config() {
            Ok(()) => sender.send_message(text("Graves configuration reloaded.")),
            Err(e) => sender.send_message(text(&format!("Configuration not reloaded: {e}"))),
        }
        Ok(1)
    }
}
