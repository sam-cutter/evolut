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
            self.current_activations.insert(
                id,
                neuron
                    .sources
                    .iter()
                    .map(|source| match source {
                        Source::Sensory => todo!(),
                        Source::Connection {
                            source_id,
                            weight,
                            bias,
                        } => {
                            // TODO: consider using `get` instead of indexing
                            self.previous_activations[source_id] * weight + bias
                        }
                    })
                    .sum::<f32>()
                    .tanh(),
            );
        }
    }
}

struct Neuron {
    sources: Vec<Source>,
}

enum Source {
    Sensory,
    Connection {
        source_id: NeuronId,
        weight: f32,
        bias: f32,
    },
}

type NeuronId = u8;
