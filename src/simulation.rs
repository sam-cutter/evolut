mod creature_plugin;

use bevy::prelude::*;

use self::creature_plugin::CreaturePlugin;

pub fn run() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(CreaturePlugin)
        .run();
}
