pub const SENSORY_INPUTS: [SensoryInput; 4] = [
    SensoryInput::Speed,
    SensoryInput::AngularVelocity,
    SensoryInput::StoredEnergy,
    SensoryInput::FoodProximity,
];

#[derive(Clone, Copy)]
pub enum SensoryInput {
    Speed,
    AngularVelocity,
    StoredEnergy,
    FoodProximity,
}

pub struct SensoryData {
    speed: f32,
    angular_velocity: f32,
    stored_energy: f32,
    food_proximity: f32,
}

impl SensoryData {
    pub fn new(speed: f32, angular_velocity: f32, stored_energy: f32, food_proximity: f32) -> Self {
        Self {
            speed,
            angular_velocity,
            stored_energy,
            food_proximity,
        }
    }

    pub fn value_of(&self, input: SensoryInput) -> f32 {
        match input {
            SensoryInput::Speed => self.speed,
            SensoryInput::AngularVelocity => self.angular_velocity,
            SensoryInput::StoredEnergy => self.stored_energy,
            SensoryInput::FoodProximity => self.food_proximity,
        }
    }
}
