//! Floating text above graves.

use std::cell::RefCell;
use std::collections::HashMap;

use pumpkin_plugin_api::{
    BillboardMode, EntityDisplayExt, EntityType, TextDisplayEntity, TextDisplayEntityExt,
    entity::Entity, world::World,
};

use crate::config::Config;
use crate::model::BlockXyz;

thread_local! {
    // Handle and last shown text per grave id. Rebuilt lazily after a restart.
    static LABELS: RefCell<HashMap<u64, (TextDisplayEntity, String)>> = RefCell::new(HashMap::new());
}

/// Spawns a label above `top`. Returns its UUID and handle.
pub async fn spawn(
    world: &World,
    (x, y, z): BlockXyz,
    text: &str,
    cfg: &Config,
) -> Option<(String, TextDisplayEntity)> {
    if !cfg.label.enabled {
        return None;
    }
    let pos = (
        f64::from(x) + 0.5,
        f64::from(y) + cfg.label.height,
        f64::from(z) + 0.5,
    );
    let entity = world.spawn_entity(EntityType::TextDisplay, pos).await;
    let label = entity.as_text_display()?;
    label.set_plain_text(text);
    label.get_display().set_billboard(BillboardMode::Center);
    Some((entity.get_uuid().to_string(), label))
}

pub fn remember(id: u64, label: TextDisplayEntity, text: String) {
    LABELS.with(|l| l.borrow_mut().insert(id, (label, text)));
}

fn find(world: &World, uuid: &str) -> Option<Entity> {
    world
        .get_entities()
        .into_iter()
        .find(|e| e.get_uuid().to_string() == uuid)
}

/// Sets the label text if it changed.
pub fn update(world: &World, id: u64, uuid: &str, text: &str) {
    // Taken out of the map so no borrow is held across host calls.
    let cached = LABELS.with(|l| l.borrow_mut().remove(&id));
    let (label, shown) = match cached {
        Some(entry) => entry,
        None => match find(world, uuid).and_then(|e| e.as_text_display()) {
            Some(label) => (label, String::new()),
            None => return,
        },
    };
    if shown != text {
        label.set_plain_text(text);
    }
    remember(id, label, text.to_string());
}

pub fn forget(id: u64) {
    LABELS.with(|l| l.borrow_mut().remove(&id));
}

pub fn remove(world: &World, id: u64, uuid: Option<&str>) {
    let cached = LABELS.with(|l| l.borrow_mut().remove(&id));
    if let Some((label, _)) = cached {
        label.get_entity().remove();
    }
    // The cached handle may point at the pre-reload copy; remove the live one by UUID too.
    if let Some(e) = uuid.and_then(|u| find(world, u)) {
        e.remove();
    }
}
