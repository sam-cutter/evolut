use std::f32::consts::PI;

use bevy::prelude::*;
use bevy_rand::prelude::*;
use rand::RngExt;

use super::INTIIAL_SPAWN_AREA_SIDE_LENGTH;
use crate::model::{self, SensoryData};

const INITIAL_ENERGY: f32 = 1000.0;
const GENERATION_ZERO_SIZE: usize = 1000;

pub struct CreaturePlugin;

impl Plugin for CreaturePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_generation_zero)
            .add_systems(FixedUpdate, advance_creature_brains);
    }
}

#[derive(Bundle)]
struct CreatureBundle {
    pub brain: Brain,
    pub genome: Genome,
    pub stored_energy: Energy,
    pub velocity: Velocity,
    pub angular_velocity: AngularVelocity,
    pub transform: Transform,
}

#[derive(Component)]
struct Brain(model::Brain);

#[derive(Component)]
struct Genome(model::Genome);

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
        stored_energy: Energy(INITIAL_ENERGY),
        velocity,
        angular_velocity,
        transform,
    });
}

fn spawn_generation_zero(mut commands: Commands, mut rng: Single<&mut WyRand, With<GlobalRng>>) {
    for _ in 0..GENERATION_ZERO_SIZE {
        let genome = model::Genome::random(&mut rng);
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
            &mut commands,
            Brain(brain),
            Genome(genome),
            Velocity(Vec2::ZERO),
            AngularVelocity(0.0),
            transform,
        );
    }
}

fn advance_creature_brains(query: Query<(&mut Brain, &Velocity, &AngularVelocity, &Energy)>) {
    for (
        mut brain,
        &Velocity(velocity),
        &AngularVelocity(angular_velocity),
        &Energy(stored_energy),
    ) in query
    {
        let brain = &mut brain.0;

        let speed = velocity.length();
        let food_proximity = 0.0; // TODO: implement food proximity

        brain.advance(&SensoryData::new(
            speed,
            angular_velocity,
            stored_energy,
            food_proximity,
        ));
    }
}
