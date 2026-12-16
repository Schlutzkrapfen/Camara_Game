// src/protocol.rs
use bevy::{prelude::*, sprite_render::TileOrientation};
use lightyear::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PlayerId(pub PeerId);

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PlayerSlot(pub u8);
#[derive(Component)]
pub struct Player;
#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct BuildingData {
    pub kind: u16,
    pub tile: Vec2,
    pub rotation: u8,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum GameCommand {
    PlaceBuilding(BuildingData),
    RemoveBuilding { id: u32 },
}
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct InputBatch {
    pub tick: u64,
    pub commands: Vec<(u32, PlayerSlot, GameCommand)>, // (exec_tick, who, whatconfirmed_until)
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AllBuildings(pub Vec<BuildingData>);
// register_message::<AllBuildings>() with NetworkDirection::ServerToClient
