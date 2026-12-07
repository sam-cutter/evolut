use crate::brain::NeuronId;

pub struct Genome {
    genes: Vec<Gene>,
}

impl Genome {
    pub fn genes(&self) -> &Vec<Gene> {
        &self.genes
    }
}

pub struct Gene {
    source_id: NeuronId,
    sink_id: NeuronId,
    weight: f32,
    bias: f32,
}

impl Gene {
    pub fn source_id(&self) -> NeuronId {
        self.source_id
    }

    pub fn sink_id(&self) -> NeuronId {
        self.sink_id
    }

    pub fn weight(&self) -> f32 {
        self.weight
    }

    pub fn bias(&self) -> f32 {
        self.bias
    }
}
