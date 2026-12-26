use bevy::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;
pub struct ItemAssets;
use crate::enums::FactoryType;
#[derive(Asset, TypePath, Deserialize, Clone, Resource)]
#[serde(default)]
pub struct ItemResource {
    pub id: u16,
    pub name: String,
}

impl Plugin for ItemAssets {
    fn build(&self, app: &mut App) {}
}

impl Default for ItemResource {
    fn default() -> Self {
        Self {
            id: 0,
            name: "BioMass".to_string(),
        }
    }
}
