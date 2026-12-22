use bevy::prelude::*;
use lightyear::netcode::Server;

use crate::{SimTick, server::Buildings};

pub struct BuildinglogicPlugin;

impl Plugin for BuildinglogicPlugin {
    fn build(&self, app: &mut App) {}
}

fn spawnitem(tick: Res<SimTick>, buildingitems: Res<Buildings>) {
    //if chekcinput(item){}
}
//fn chekcinput(item) -> bool {
//    true
//}
