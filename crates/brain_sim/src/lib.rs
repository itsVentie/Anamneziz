use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrainSnapshot {
    pub agent_id: u64,
    pub neuron_count: usize,
    pub weights: Vec<f32>,
    pub thresholds: Vec<f32>,
    pub phases: Vec<f32>,
}

pub struct SpikingBlock {
    pub snapshot: BrainSnapshot,
}

impl SpikingBlock {
    pub fn new(agent_id: u64, neuron_count: usize, seed: u64) -> Self {
        let mut state = seed.wrapping_add(agent_id.wrapping_mul(0x9E3779B97F4A7C15));
        let mut next_f32 = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            ((state as f64 / u64::MAX as f64) * 2.0 - 1.0) as f32
        };

        let weights = (0..neuron_count * neuron_count)
            .map(|_| next_f32() * 0.5)
            .collect();
        let thresholds = vec![0.5; neuron_count];
        let phases = (0..neuron_count).map(|_| next_f32().abs()).collect();

        Self {
            snapshot: BrainSnapshot {
                agent_id,
                neuron_count,
                weights,
                thresholds,
                phases,
            },
        }
    }

    pub fn ablate(&mut self, ratio: f32) {
        let r = ratio.clamp(0.0, 1.0);
        let cut = (self.snapshot.weights.len() as f32 * r) as usize;
        for w in self.snapshot.weights.iter_mut().take(cut) {
            *w = 0.0;
        }
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, bincode::Error> {
        bincode::serialize(&self.snapshot)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, bincode::Error> {
        let snapshot: BrainSnapshot = bincode::deserialize(bytes)?;
        Ok(Self { snapshot })
    }
}
