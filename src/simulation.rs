mod creature_plugin;

use bevy::prelude::*;
use bevy_rand::prelude::*;

use self::creature_plugin::CreaturePlugin;

const INTIIAL_SPAWN_AREA_SIDE_LENGTH: f32 = 1000.0;

pub fn run() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(EntropyPlugin::<WyRand>::default())
        .add_plugins(CreaturePlugin)
        .run();
}
