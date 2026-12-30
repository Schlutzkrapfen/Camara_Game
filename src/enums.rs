use bevy::{ecs::component::Component, sprite_render::TileOrientation, state::state::States};
use serde::Deserialize;

pub fn orientation_to_u8(o: TileOrientation) -> u8 {
    match o {
        TileOrientation::Default => 0,
        TileOrientation::Rotate90 => 1,
        TileOrientation::Rotate180 => 2,
        TileOrientation::Rotate270 => 3,
        TileOrientation::MirrorH => 4,
        TileOrientation::MirrorHRotate90 => 5,
        TileOrientation::MirrorHRotate180 => 6,
        TileOrientation::MirrorHRotate270 => 7,
    }
}
#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub enum GameState {
    #[default]
    Menu,
    Client,
    Server,
    Pause,
}
pub fn orientation_from_u8(n: u8) -> TileOrientation {
    match n {
        1 => TileOrientation::Rotate90,
        2 => TileOrientation::Rotate180,
        3 => TileOrientation::Rotate270,
        4 => TileOrientation::MirrorH,
        5 => TileOrientation::MirrorHRotate90,
        6 => TileOrientation::MirrorHRotate180,
        7 => TileOrientation::MirrorHRotate270,
        _ => TileOrientation::Default, // 0 e qualsiasi valore non valido
    }
}

pub fn next_orientation(orientation: TileOrientation) -> TileOrientation {
    match orientation {
        TileOrientation::Default => TileOrientation::Rotate90,
        TileOrientation::Rotate90 => TileOrientation::Rotate180,
        TileOrientation::Rotate180 => TileOrientation::Rotate270,
        TileOrientation::Rotate270 => TileOrientation::Default,
        TileOrientation::MirrorH => TileOrientation::MirrorHRotate90,
        TileOrientation::MirrorHRotate90 => TileOrientation::MirrorHRotate180,
        TileOrientation::MirrorHRotate180 => TileOrientation::MirrorHRotate270,
        TileOrientation::MirrorHRotate270 => TileOrientation::MirrorH,
    }
}
#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub enum MenuState {
    Main,
    Settings,
    SettingsDisplay,
    SettingsSound,
    #[default]
    Disabled,
}

// All actions that can be triggered from a button click
#[derive(Component)]
pub enum MenuButtonAction {
    Play,
    Connect,
    Settings,
    SettingsDisplay,
    SettingsSound,
    BackToMainMenu,
    BackToSettings,
    Quit,
}
#[derive(Component, Default, Clone, Deserialize, PartialEq)]
pub enum FactoryType {
    #[default]
    Transport,
    Maker,
}
