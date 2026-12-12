use super::{
    Brain,
    connection::Connection,
    sensory::{SensoryData, SensoryInput},
};

pub type NeuronId = u16;

pub struct Neuron {
    bias: f32,
    source: Source,
}

impl Neuron {
    pub fn new(bias: f32, source: Source) -> Self {
        Self { bias, source }
    }

    pub fn activation(&self, sensory_data: &SensoryData, brain: &Brain) -> f32 {
        self.source.activation(sensory_data, brain) + self.bias
    }
}

pub enum Source {
    SensoryInput(SensoryInput),
    NeuralConnections(Vec<Connection>),
}

impl Source {
    fn activation(&self, sensory_data: &SensoryData, brain: &Brain) -> f32 {
        match self {
            Source::SensoryInput(input) => sensory_data.value_of(*input),
            Source::NeuralConnections(connections) => Self::tanh_sum(connections, brain),
        }
    }

    fn tanh_sum(connections: &[Connection], brain: &Brain) -> f32 {
        connections
            .iter()
            .map(|connection| brain.activation(connection.source_id()) * connection.weight())
            .sum::<f32>()
            .tanh()
    }
}
