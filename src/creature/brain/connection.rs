use super::neuron::NeuronId;

pub struct Connection {
    source_id: NeuronId,
    weight: f32,
}

impl Connection {
    pub fn new(source_id: NeuronId, weight: f32) -> Self {
        Self { source_id, weight }
    }

    pub fn source_id(&self) -> NeuronId {
        self.source_id
    }

    pub fn weight(&self) -> f32 {
        self.weight
    }
}
