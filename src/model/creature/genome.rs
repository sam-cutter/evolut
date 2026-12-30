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

    pub fn mutated(&self, mutation_rate: f32) -> Self {
        todo!()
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
}
