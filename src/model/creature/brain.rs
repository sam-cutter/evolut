mod connection;
mod neuron;
mod sensory;

use std::collections::HashMap;

pub use self::sensory::SensoryData;
use self::{
    connection::Connection,
    neuron::{Neuron, Source},
    sensory::SENSORY_INPUTS,
};
use super::genome::{Gene, Genome};

#[allow(clippy::cast_possible_truncation)]
const SENSORY_NEURONS_COUNT: NeuronCount = SENSORY_INPUTS.len() as NeuronCount;
const INTERNAL_NEURONS_COUNT: NeuronCount = 10;
const ACTION_NEURONS_COUNT: NeuronCount = 3; // TODO: register action neurons and bind this to the number of variants
const NEURONS_COUNT: NeuronCount =
    SENSORY_NEURONS_COUNT + INTERNAL_NEURONS_COUNT + ACTION_NEURONS_COUNT;

pub type NeuronId = u8;
type NeuronCount = NeuronId;

pub struct Brain {
    neurons: HashMap<NeuronId, Neuron>,
    activations: HashMap<NeuronId, f32>,
}

impl Brain {
    pub fn new(genome: &Genome) -> Self {
        let mut neural_connections = HashMap::new();
        let mut biases = HashMap::new();

        for gene in genome.genes() {
            match gene {
                Gene::Connection {
                    source_id,
                    sink_id,
                    weight,
                } => {
                    let source_id = source_id % NEURONS_COUNT;
                    let sink_id = sink_id % NEURONS_COUNT;

                    if sink_id < SENSORY_NEURONS_COUNT {
                        continue;
                    }

                    neural_connections
                        .entry(sink_id)
                        .or_insert(Vec::new())
                        .push(Connection::new(source_id, *weight));
                }

                Gene::Bias { neuron_id, bias } => {
                    biases
                        .entry(*neuron_id)
                        .and_modify(|current_bias| *current_bias += bias)
                        .or_insert(*bias);
                }
            }
        }

        let mut neurons: HashMap<NeuronId, Neuron> = neural_connections
            .into_iter()
            .map(|(neuron_id, connections)| {
                (
                    neuron_id,
                    Neuron::new(
                        biases.get(&neuron_id).copied().unwrap_or(0.0),
                        Source::NeuralConnections(connections),
                    ),
                )
            })
            .collect();

        for (neuron_id, sensory_input) in (0 as NeuronId..).zip(SENSORY_INPUTS) {
            neurons.insert(
                neuron_id,
                Neuron::new(
                    biases.get(&neuron_id).copied().unwrap_or(0.0),
                    Source::SensoryInput(sensory_input),
                ),
            );
        }

        let activations = HashMap::new();

        Brain {
            neurons,
            activations,
        }
    }

    fn activation(&self, neuron_id: NeuronId) -> f32 {
        self.activations.get(&neuron_id).copied().unwrap_or(0.0)
    }

    pub fn advance(&mut self, sensory_data: &SensoryData) {
        let mut new_activations = HashMap::new();

        for (&neuron_id, neuron) in &self.neurons {
            new_activations.insert(neuron_id, neuron.activation(sensory_data, self));
        }

        self.activations = new_activations;
    }
}
