use bevy::prelude::*;

use crate::model;

pub struct CreaturePlugin;

impl Plugin for CreaturePlugin {
    fn build(&self, app: &mut App) {}
}

#[derive(Bundle)]
struct CreatureBundle {
    pub brain: Brain,
    pub genome: Genome,
    pub age: Age,
    pub energy: Energy,
    pub velocity: Velocity,
    pub angular_velocity: AngularVelocity,
    pub transform: Transform,
}

#[derive(Component)]
struct Brain(model::Brain);

#[derive(Component)]
struct Genome(model::Genome);

#[derive(Component)]
struct Age(f32);

#[derive(Component)]
struct Energy(f32);

#[derive(Component)]
struct Velocity(Vec2);

#[derive(Component)]
struct AngularVelocity(f32);
