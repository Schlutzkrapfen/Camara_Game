//! This minimal example showcases how to setup the lightyear plugins.
//!
//! Run with
//! - `cargo run -- server`
//! - `cargo run -- client`
#![allow(unused_imports)]
#![allow(unused_variables)]
#![allow(dead_code)]
mod buildbuilds;
mod buildinglogic;
mod canbuild;
mod client;
mod enums;
mod flowfield;
mod menu;
mod protocol;
mod resources;
mod server;
mod shared;
mod switchbuildgs;
mod ui;

use crate::flowfield::Flowfield;
use crate::resources::building_assets::BuildingResource;
use crate::resources::{BuildingAssets, BuildingIndex, ItemAssets};

use crate::buildbuilds::FIXED_TIMESTEP_HZ;
use crate::canbuild::CanBuildPlugin;
use crate::enums::FactoryType;
use crate::menu::MenuPlugin;
use crate::protocol::{InputBatch, InputCommand};

use crate::shared::SharedPlugin;
use crate::switchbuildgs::SwitchBuilding;
use crate::ui::UiPlugin;
use bevy::prelude::*;
use bevy::{post_process::bloom::Bloom, prelude::*};
use bevy_common_assets::ron::RonAssetPlugin;
use clap::{ArgAction, Parser, Subcommand, ValueEnum};
use core::time::Duration;
use lightyear::connection::server::Start;
use lightyear::prelude::client::ClientPlugins;
use lightyear::prelude::server::ServerPlugins;
use lightyear::prelude::*;
use std::collections::HashMap;

/// CLI options to create an [`App`]
#[derive(Resource, Default)]
pub struct BuildingGrid {
    tile_to_origin: HashMap<IVec2, IVec2>, // every occupied tile -> origin
    origin_to_type: HashMap<IVec2, FactoryType>, // origin -> building type
}
#[derive(Parser, Debug)]
#[command(version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub mode: Mode,
}

// Tag component used to tag entities added on the main menu screen
#[derive(Component)]
struct OnMainMenuScreen;

// Tag component used to tag entities added on the settings menu screen
#[derive(Component)]
struct OnSettingsMenuScreen;
#[derive(Resource, Default)]
pub struct CurrentBuildingType(pub u16);

// Tag component used to tag entities added on the display settings menu screen
#[derive(Component)]
struct OnDisplaySettingsMenuScreen;

// Tag component used to tag entities added on the sound settings menu screen
#[derive(Component)]
struct OnSoundSettingsMenuScreen;
#[derive(Resource, Default)]
pub struct NextBuildingId(pub u32);

#[derive(Subcommand, Debug)]
pub enum Mode {
    Client,
    Server,
}
/// How quickly should the camera snap to the desired location.
const CAMERA_DECAY_RATE: f32 = 2.;

#[derive(Resource, Default)]
pub struct SimTick(pub u64);
#[derive(Resource, Default)]
pub struct Outgoing(pub Vec<InputCommand>);
fn main() {
    let mut app = App::new();

    app.add_plugins(DefaultPlugins);
    app.init_state::<enums::GameState>();
    app.init_state::<enums::MenuState>();
    app.init_resource::<BuildingIndex>();
    app.init_resource::<SimTick>();
    app.init_resource::<Outgoing>();
    app.init_resource::<BuildingGrid>();
    app.init_resource::<CurrentBuildingType>();

    app.add_plugins(RonAssetPlugin::<BuildingResource>::new(&[
        "building.building_assets",
    ]));

    // ProtocolPlugin must be added after the Client/Server plugins.
    let tick = Duration::from_secs_f64(1.0 / FIXED_TIMESTEP_HZ);

    app.add_plugins(ClientPlugins {
        tick_duration: tick,
    });
    app.add_plugins(client::ExampleClientPlugin);
    app.add_plugins(ServerPlugins {
        tick_duration: tick,
    });
    app.add_plugins(server::ExampleServerPlugin);
    app.init_resource::<server::Buildings>();
    app.init_resource::<NextBuildingId>();
    app.init_resource::<Flowfield>();

    app.add_plugins(SharedPlugin);
    app.add_plugins(UiPlugin);
    app.add_plugins(SwitchBuilding);
    app.add_plugins(BuildingAssets);
    app.add_plugins(ItemAssets);
    app.add_plugins(CanBuildPlugin);

    app.add_plugins(MenuPlugin);

    app.add_systems(Startup, setup_camera);
    app.run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((Camera2d, Bloom::NATURAL));
}
