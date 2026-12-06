use std::collections::HashMap;

pub struct Brain {
    neurons: HashMap<NeuronId, Neuron>,
    previous_activations: HashMap<NeuronId, f32>,
    current_activations: HashMap<NeuronId, f32>,
}

impl Brain {
    pub fn advance(&mut self) {
        self.previous_activations = self.current_activations.clone();

        for (&id, neuron) in &self.neurons {
            self.current_activations
                .insert(id, neuron.activation(&self.previous_activations));
        }
    }
}

struct Neuron {
    sources: Vec<Source>,
}

impl Neuron {
    fn activation(&self, previous_activations: &HashMap<NeuronId, f32>) -> f32 {
        self.sources
            .iter()
            .map(|source| source.contribution(previous_activations))
            .sum::<f32>()
            .tanh()
    }
}

enum Source {
    Sensory,
    Connection {
        source_id: NeuronId,
        weight: f32,
        bias: f32,
    },
}

impl Source {
    fn contribution(&self, previous_activations: &HashMap<NeuronId, f32>) -> f32 {
        match self {
            Self::Sensory => todo!(),
            Self::Connection {
                source_id,
                weight,
                bias,
            } => {
                // Dangling connections can be coded for but are useless: their contribution is always 0.0
                let source_activation = previous_activations.get(source_id).unwrap_or(&0.0);

                source_activation * weight + bias
            }
        }
    }
}

type NeuronId = u8;
