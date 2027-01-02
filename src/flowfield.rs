use std::collections::HashMap;

use bevy::{
    ecs::resource::Resource, gltf::gltf::animation::util::rotations, math::IVec2, prelude::*,
    sprite_render::TileOrientation,
};
// Is saved fo the flowfiled(makes items move)
#[derive(Resource, Default)]
pub struct Flowfield {
    flowfield: HashMap<IVec2, FlowfieldInfo>,
}

struct FlowfieldInfo {
    rotation: TileOrientation,
    is_output: bool,
}

impl Flowfield {
    pub fn add_to_flowfield(
        &mut self,
        position: IVec2,
        rotation: TileOrientation,
        is_output: bool,
    ) {
        self.flowfield.insert(
            position,
            FlowfieldInfo {
                rotation,
                is_output,
            },
        );
    }
}
