use bevy::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;
pub struct BuildingAssets;
use crate::enums::FactoryType;
#[derive(Resource, Default)]
pub struct BuildingIndex(pub HashMap<u16, Handle<BuildingResource>>);
#[derive(Asset, TypePath, Deserialize, Clone, Resource)]
#[serde(default)]
pub struct BuildingResource {
    pub id: u16,
    pub size: UVec2,
    pub position_tilemap: UVec2,
    pub tilemap_id: i32,
    pub craft_output_ticks: u16,
    //pub input: Vec<ItemKind>,
    //pub placeable_on: Vec<ItemKind>,
    pub output: Vec<String>,
    pub output_tile: IVec2,
    pub input_size: i32,
    pub buildcost: i32,
    pub factory_type: FactoryType,
}

impl Plugin for BuildingAssets {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_buildings);
        app.add_systems(Update, build_index);
    }
}

impl Default for BuildingResource {
    fn default() -> Self {
        Self {
            id: 0,
            size: UVec2::new(1, 1),
            position_tilemap: UVec2::ZERO,
            tilemap_id: 0,
            craft_output_ticks: 1,
            //input: vec![],
            //placeable_on: vec![],
            output: vec![],
            output_tile: IVec2::new(0, 0),
            input_size: 1,
            buildcost: 1,
            factory_type: FactoryType::default(),
        }
    }
}

#[derive(Resource)]
pub struct BuildingHandles {
    pub conveyor_belt: Handle<BuildingResource>,
    pub lawnmower: Handle<BuildingResource>,
}
pub fn load_buildings(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(BuildingHandles {
        conveyor_belt: assets.load("Resources/buildings/conveyor_belt.building.ron"),
        lawnmower: assets.load("Resources/buildings/lawnmower.building.ron"),
    });
}
fn use_buildings(handles: Res<BuildingHandles>, buildings: Res<Assets<BuildingResource>>) {
    if let Some(b) = buildings.get(&handles.conveyor_belt) {
        info!("building {} size {:?}", b.id, b.size);
    }
}

pub fn build_index(
    mut index: ResMut<BuildingIndex>,
    buildings: Res<Assets<BuildingResource>>,
    assets: Res<AssetServer>,
    mut events: MessageReader<AssetEvent<BuildingResource>>,
) {
    for event in events.read() {
        if let AssetEvent::LoadedWithDependencies { id } = event {
            if let Some(b) = buildings.get(*id) {
                if let Some(handle) = assets.get_id_handle(*id) {
                    index.0.insert(b.id, handle);
                }
            }
        }
    }
}
