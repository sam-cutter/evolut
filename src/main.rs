mod source {
    use crate::brain::NeuronId;

    pub enum Source {
        // TODO: implement source neurons
        Sensory,
        Connection { source_id: NeuronId, weight: f32 },
    }
}

mod neuron {
    use crate::{brain::NeuronId, source::Source};

    pub struct Neuron {
        id: NeuronId,
        sources: Vec<Source>,
    }

    impl Neuron {
        pub fn id(&self) -> NeuronId {
            self.id
        }

        pub fn sources(&self) -> &Vec<Source> {
            &self.sources
        }
    }
}

mod brain {
    use crate::{neuron::Neuron, source::Source};

    #[derive(Clone, Copy)]
    pub struct NeuronId {
        index: usize,
    }

    impl NeuronId {
        fn new(index: usize) -> Self {
            Self { index }
        }
    }

    pub struct Brain {
        // TODO: decide how to discern action neurons
        neurons: Vec<Neuron>,
        previous_activations: Vec<f32>,
        current_activations: Vec<f32>,
    }

    impl Brain {
        pub fn advance(&mut self) {
            self.previous_activations = self.current_activations.clone();

            for neuron in &self.neurons {
                self.current_activations[neuron.id().index] = neuron
                    .sources()
                    .iter()
                    .map(|source| match source {
                        Source::Sensory => todo!(),
                        Source::Connection { source_id, weight } => {
                            self.previous_activations[source_id.index] * weight
                        }
                    })
                    .sum::<f32>()
                    .tanh();
            }
        }
    }
}

fn main() {
    println!("Hello, world!");
}
