// src/protocol.rs
use bevy::{prelude::*, sprite_render::TileOrientation};
use lightyear::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlayerId(pub PeerId);

#[derive(Component)]
pub struct Player;
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct BuildingData {
    pub kind: u16,
    pub tile: IVec2,
    pub rotation: u8,
    pub buildtick: u64,
    pub buildprocess: u16,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum GameCommand {
    PlaceBuilding(BuildingData),
    RemoveBuilding { tile: Vec2 },
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct InputCommand {
    pub player: u8,
    pub command: GameCommand,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct InputBatch {
    pub tick: u64,
    pub commands: Vec<InputCommand>, // (exec_tick, who, whatconfirmed_until)
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AllBuildings(pub Vec<BuildingData>);
// register_message::<AllBuildings>() with NetworkDirection::ServerToClient
