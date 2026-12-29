use std::f32::consts::PI;

use bevy::prelude::*;
use rand::{Rng, RngExt};

use super::INTIIAL_SPAWN_AREA_SIDE_LENGTH;
use crate::model;

const INITIAL_ENERGY: f32 = 1000.0;
const GENERATION_ZERO_SIZE: usize = 1000;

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

fn spawn_creature(
    commands: &mut Commands,
    brain: Brain,
    genome: Genome,
    velocity: Velocity,
    angular_velocity: AngularVelocity,
    transform: Transform,
) {
    commands.spawn(CreatureBundle {
        brain,
        genome,
        age: Age(0.0),
        energy: Energy(INITIAL_ENERGY),
        velocity,
        angular_velocity,
        transform,
    });
}

fn spawn_generation_zero(commands: &mut Commands, rng: &mut impl Rng) {
    for _ in 0..GENERATION_ZERO_SIZE {
        let genome = model::Genome::random(rng);
        let brain = model::Brain::new(&genome);

        let transform = Transform {
            translation: Vec3::new(
                rng.random_range(
                    -INTIIAL_SPAWN_AREA_SIDE_LENGTH / 2.0..=INTIIAL_SPAWN_AREA_SIDE_LENGTH / 2.0,
                ),
                rng.random_range(
                    -INTIIAL_SPAWN_AREA_SIDE_LENGTH / 2.0..=INTIIAL_SPAWN_AREA_SIDE_LENGTH / 2.0,
                ),
                0.0,
            ),
            rotation: Quat::from_rotation_z(rng.random_range(0.0..PI * 2.0)),
            scale: Vec3::ONE,
        };

        spawn_creature(
            commands,
            Brain(brain),
            Genome(genome),
            Velocity(Vec2::ZERO),
            AngularVelocity(0.0),
            transform,
        );
    }
}
