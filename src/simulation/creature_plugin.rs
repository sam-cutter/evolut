use std::f32::consts::PI;

use bevy::prelude::*;
use bevy_rand::prelude::*;
use rand::RngExt;

use super::INTIIAL_SPAWN_AREA_SIDE_LENGTH;
use crate::model::{self, SensoryData};

const INITIAL_ENERGY: f32 = 1000.0;
const RESTING_ENERGY_CONSUMPTION: f32 = 10.0;
const VELOCITY_ENERGY_CONSUMPTION_MULTIPLIER: f32 = 1.0;
const ANGULAR_VELOCITY_ENERGY_CONSUMPTION_MULTIPLIER: f32 = 1.0;
const MINIMUM_BIRTH_ENERGY: f32 = 10000.0;
const BIRTH_ENERGY_COST: f32 = 5000.0;
const GENERATION_ZERO_SIZE: usize = 1000;
const MUTATION_RATE: f64 = 0.0001;

pub struct CreaturePlugin;

impl Plugin for CreaturePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_generation_zero).add_systems(
            FixedUpdate,
            (
                deduct_energy,
                kill_creatures,
                have_babies,
                update_translations,
                update_rotations,
                advance_creature_brains,
            )
                .chain(),
        );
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

#[derive(Component, Clone, Copy)]
struct Velocity(Vec2);

#[derive(Component, Clone, Copy)]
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

#[allow(clippy::needless_pass_by_value)]
fn deduct_energy(query: Query<(&mut Energy, &Velocity, &AngularVelocity)>, time: Res<Time>) {
    for (mut stored_energy, &Velocity(velocity), &AngularVelocity(angular_velocity)) in query {
        let stored_energy = &mut stored_energy.0;

        *stored_energy -= (RESTING_ENERGY_CONSUMPTION
            + velocity.length() * VELOCITY_ENERGY_CONSUMPTION_MULTIPLIER
            + angular_velocity.abs() * ANGULAR_VELOCITY_ENERGY_CONSUMPTION_MULTIPLIER)
            * time.delta_secs();
    }
}

fn kill_creatures(mut commands: Commands, query: Query<(&Energy, Entity)>) {
    for (&Energy(stored_energy), entity) in query {
        if stored_energy <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn have_babies(
    mut commands: Commands,
    query: Query<(
        &mut Energy,
        &Genome,
        &Velocity,
        &AngularVelocity,
        &Transform,
    )>,
    mut rng: Single<&mut WyRand, With<GlobalRng>>,
) {
    for (mut stored_energy, Genome(genome), &velocity, &angular_velocity, &transform) in query {
        let stored_energy = &mut stored_energy.0;

        if *stored_energy >= MINIMUM_BIRTH_ENERGY {
            *stored_energy -= BIRTH_ENERGY_COST;

            let baby_genome = genome.mutated(MUTATION_RATE, &mut rng);
            let baby_brain = model::Brain::new(&baby_genome);

            spawn_creature(
                &mut commands,
                Brain(baby_brain),
                Genome(baby_genome),
                velocity,
                angular_velocity,
                transform,
            );
        }
    }
}

#[allow(clippy::needless_pass_by_value)]
fn update_translations(query: Query<(&mut Transform, &Velocity)>, time: Res<Time>) {
    for (mut transform, &Velocity(velocity)) in query {
        transform.translation += velocity.extend(0.0) * time.delta_secs();
    }
}

#[allow(clippy::needless_pass_by_value)]
fn update_rotations(query: Query<(&mut Transform, &AngularVelocity)>, time: Res<Time>) {
    for (mut transform, &AngularVelocity(angular_velocity)) in query {
        transform.rotate_z(angular_velocity * time.delta_secs());
    }
}
