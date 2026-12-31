use rand::{self, Rng, RngExt};

use super::brain::NeuronId;

const GENOME_LENGTH: usize = 20;
const CONNECTION_GENES_RATIO_PARTS: u32 = 3;
const BIAS_GENES_RATIO_PARTS: u32 = 2;

pub struct Genome {
    genes: Vec<Gene>,
}

impl Genome {
    pub fn random(rng: &mut impl Rng) -> Self {
        let mut genes = Vec::new();

        for _ in 0..GENOME_LENGTH {
            genes.push(Gene::random(rng));
        }

        Self { genes }
    }

    pub fn mutated(&self, mutation_rate: f64, rng: &mut impl Rng) -> Self {
        let mut genes = Vec::new();

        for gene in &self.genes {
            genes.push(gene.mutated(mutation_rate, rng));
        }

        Self { genes }
    }

    pub fn genes(&self) -> &Vec<Gene> {
        &self.genes
    }
}

pub enum Gene {
    Connection {
        source_id: NeuronId,
        sink_id: NeuronId,
        weight: f32,
    },
    Bias {
        neuron_id: NeuronId,
        bias: f32,
    },
}

impl Gene {
    fn random(rng: &mut impl Rng) -> Self {
        let gene_is_connection = rng.random_ratio(
            CONNECTION_GENES_RATIO_PARTS,
            CONNECTION_GENES_RATIO_PARTS + BIAS_GENES_RATIO_PARTS,
        );

        if gene_is_connection {
            Gene::Connection {
                source_id: rng.random(),
                sink_id: rng.random(),
                weight: rng.random_range(0.0..=1.0),
            }
        } else {
            Gene::Bias {
                neuron_id: rng.random(),
                bias: rng.random_range(0.0..=1.0),
            }
        }
    }

    fn mutated(&self, mutation_rate: f64, rng: &mut impl Rng) -> Self {
        match self {
            Gene::Connection {
                source_id,
                sink_id,
                weight,
            } => Gene::Connection {
                source_id: mutate_neuron_id(*source_id, mutation_rate, rng),
                sink_id: mutate_neuron_id(*sink_id, mutation_rate, rng),
                weight: mutate_float(*weight, mutation_rate, rng),
            },
            Gene::Bias { neuron_id, bias } => Gene::Bias {
                neuron_id: mutate_neuron_id(*neuron_id, mutation_rate, rng),
                bias: mutate_float(*bias, mutation_rate, rng),
            },
        }
    }
}

fn mutate_neuron_id(neuron_id: NeuronId, mutation_rate: f64, rng: &mut impl Rng) -> NeuronId {
    let mut mask: NeuronId = 0;

    for i in 0..NeuronId::BITS {
        if rng.random_bool(mutation_rate) {
            mask |= 1 << i;
        }
    }

    neuron_id ^ mask
}

fn mutate_float(float: f32, mutation_rate: f64, rng: &mut impl Rng) -> f32 {
    let mut mask: u32 = 0;

    for i in 0..23 {
        if rng.random_bool(mutation_rate) {
            mask |= 1 << i;
        }
    }

    f32::from_bits(float.to_bits() ^ mask)
}
