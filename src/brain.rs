use std::collections::HashMap;

use crate::genome::Genome;

// TODO: Ensure that `SENSORY_NEURONS` and `ACTION_NEURONS` equal the number of variants of `SensoryNeuron` and `ActionNeuron` respectively.
pub const SENSORY_NEURONS: NeuronCount = 10;
pub const INTERNAL_NEURONS: NeuronCount = 20;
pub const ACTION_NEURONS: NeuronCount = 2;
pub const NEURONS_COUNT: NeuronCount = SENSORY_NEURONS + INTERNAL_NEURONS + ACTION_NEURONS;

pub struct Brain {
    neurons: HashMap<NeuronId, Neuron>,
    activations: HashMap<NeuronId, f32>,
}

impl Brain {
    pub fn new(genome: &Genome) -> Self {
        let mut neurons: HashMap<NeuronId, Neuron> = HashMap::new();

        for gene in genome.genes() {
            let source_id = gene.source_id() % NEURONS_COUNT;
            let sink_id = gene.sink_id() % NEURONS_COUNT;

            /* Neuron ids are arranged as follows:
                - 0..SENSORY_NEURONS: the sensory neurons
                - SENSORY_NEURONS..(SENSORY_NEURONS + INTERNAL_NEURONS): the internal neurons
                - (SENSORY_NEURONS+INTERNAL_NEURONS)..(SENSORY_NEURONS+INTERNAL_NEURONS+ACTION_NEURONS): the action neurons
            */

            if sink_id < SENSORY_NEURONS {
                continue;
            }

            let source = Source::NeuralConnection {
                source_id,
                weight: gene.weight(),
                bias: gene.bias(),
            };

            neurons
                .entry(sink_id)
                .and_modify(|neuron| neuron.sources.push(source))
                .or_insert(Neuron {
                    sources: vec![source],
                });
        }

        let activations = HashMap::new();

        // TODO: register the sensory inputs and action outputs

        Self {
            neurons,
            activations,
        }
    }

    pub fn advance(&mut self) {
        let mut new_activations = HashMap::new();

        for (&id, neuron) in &self.neurons {
            new_activations.insert(id, neuron.activation(&self.activations));
        }

        self.activations = new_activations;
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

#[derive(Clone, Copy)]
enum Source {
    SensoryInput,
    NeuralConnection {
        source_id: NeuronId,
        weight: f32,
        bias: f32,
    },
}

impl Source {
    fn contribution(&self, previous_activations: &HashMap<NeuronId, f32>) -> f32 {
        match self {
            Self::SensoryInput => todo!(),
            Self::NeuralConnection {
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

pub type NeuronId = u16;

pub type NeuronCount = NeuronId;
