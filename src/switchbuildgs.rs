use bevy::prelude::*;

use crate::{CurrentBuilding, buildings::load_buildings};
pub struct SwitchBuilding;

const BUILDING_KEYS: [(KeyCode, u32); 3] = [
    (KeyCode::Digit1, 1),
    (KeyCode::Digit2, 2),
    (KeyCode::Digit3, 3),
];

//pub fn switchbuildings(id_to_change: u32, mouse: Res<ButtonInput>) {}

impl Plugin for SwitchBuilding {
    fn build(&self, app: &mut App) {
        // app.add_systems(Update, ());
    }
}

fn switch_buildings(keyboard: Res<ButtonInput<KeyCode>>, mut current: ResMut<CurrentBuilding>) {
    for (key, id) in BUILDING_KEYS {
        if keyboard.just_pressed(key) {
            current.0 = id;
        }
    }
}
