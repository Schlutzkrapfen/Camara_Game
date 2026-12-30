use bevy::prelude::*;
use serde::Deserialize;
use std::{collections::HashMap, path::Path};
#[derive(Resource)]
pub struct ItemRegistry(pub HashMap<u16, ItemResource>);

#[derive(Component)]
pub struct Item {
    pub id: u16,
}
impl Default for ItemRegistry {
    fn default() -> Self {
        let item = ItemResource::default();
        Self(HashMap::from([(item.id, item)]))
    }
}
pub struct ItemAssets;
#[derive(Asset, TypePath, Deserialize, Clone, Resource)]
#[serde(default)]
pub struct ItemResource {
    pub id: u16,
    pub name: String,
    pub path_to_texture: String,
}

impl Plugin for ItemAssets {
    fn build(&self, app: &mut App) {
        app.init_resource::<ItemRegistry>()
            .add_message::<SpawnItem>()
            .add_systems(Update, spawn_item_system);
    }
}

fn spawn_item_system(
    mut commands: Commands,
    mut messages: MessageReader<SpawnItem>,
    registry: Res<ItemRegistry>,
    asset_server: Res<AssetServer>,
) {
    for msg in messages.read() {
        let Some(item) = registry.0.get(&msg.id) else {
            warn!("unknown item id {}", msg.id);
            continue;
        };

        commands.spawn((
            Item { id: item.id },
            Name::new(item.name.clone()),
            Sprite::from_image(asset_server.load(&item.path_to_texture)),
            Transform::from_translation(msg.position.extend(1.0)),
        ));
    }
}

impl Default for ItemResource {
    fn default() -> Self {
        Self {
            id: 0,
            name: "BioMass".to_string(),
            path_to_texture: "tiles.png".to_string(),
        }
    }
}
#[derive(Message)]
pub struct SpawnItem {
    pub id: u16,
    pub position: Vec2,
}
