use super::brain::NeuronId;

pub struct Genome {
    genes: Vec<Gene>,
}

impl Genome {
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
