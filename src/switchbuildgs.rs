use bevy::prelude::*;

use crate::{CurrentBuildingType, resources::load_buildings};
pub struct SwitchBuilding;

const BUILDING_KEYS: [(KeyCode, u32); 3] = [
    (KeyCode::Digit1, 0),
    (KeyCode::Digit2, 1),
    (KeyCode::Digit3, 2),
];

//pub fn switchbuildings(id_to_change: u32, mouse: Res<ButtonInput>) {}

impl Plugin for SwitchBuilding {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, switch_buildings);
    }
}

fn switch_buildings(keyboard: Res<ButtonInput<KeyCode>>, mut current: ResMut<CurrentBuildingType>) {
    for (key, id) in BUILDING_KEYS {
        if keyboard.just_pressed(key) {
            info!("switched building");
            current.0 = id as u16;
        }
    }
}
