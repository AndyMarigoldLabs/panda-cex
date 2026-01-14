use crate::spsc::{spsc_ring, SpscConsumer, SpscProducer};
use crate::types::Event;

#[derive(Debug)]
pub struct OutputFanout {
    outputs: Vec<SpscProducer<Event>>,
}

impl OutputFanout {
    pub fn new(outputs: Vec<SpscProducer<Event>>) -> Self {
        Self { outputs }
    }

    pub fn publish(&self, events: &[Event]) -> usize {
        let mut dropped = 0usize;
        for event in events {
            for output in &self.outputs {
                if output.try_push(event.clone()).is_err() {
                    dropped += 1;
                }
            }
        }
        dropped
    }
}

pub fn output_ring(capacity: usize) -> (SpscProducer<Event>, SpscConsumer<Event>) {
    spsc_ring(capacity)
}
