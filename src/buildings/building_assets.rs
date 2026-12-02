use bevy::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;

use crate::enums::FactoryType;

#[derive(Asset, TypePath, Deserialize, Clone)]
#[serde(default)]
pub struct BuildingResource {
    pub id: u32,
    pub size: IVec2,
    pub position_tilemap: IVec2,
    pub tilemap_id: i32,
    pub craft_time: f32,
    //pub input: Vec<ItemKind>,
    //pub placeable_on: Vec<ItemKind>,
    pub output: Vec<String>,
    pub output_tile: IVec2,
    pub input_size: i32,
    pub buildcost: i32,
    pub factory_type: FactoryType,
}

impl Default for BuildingResource {
    fn default() -> Self {
        Self {
            id: 0,
            size: IVec2::new(1, 1),
            position_tilemap: IVec2::ZERO,
            tilemap_id: 0,
            craft_time: 0.1,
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
struct BuildingAssets(Vec<Handle<BuildingResource>>);

fn load_buildings(mut commands: Commands, assets: Res<AssetServer>) {
    let handle = assets.load("buildings/furnace.building.ron");
    commands.insert_resource(BuildingAssets(vec![handle]));
}

fn use_buildings(handles: Res<BuildingAssets>, buildings: Res<Assets<BuildingResource>>) {
    for handle in &handles.0 {
        if let Some(b) = buildings.get(handle) {
            info!("building {} size {:?}", b.id, b.size);
        }
    }
}
