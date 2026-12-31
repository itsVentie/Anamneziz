use agent_core::AgentState;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Miracle {
    Drought { factor: f32 },
    NormTax { delta: f32 },
    InjectTaboo { trust_delta: f32 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpochEvent {
    pub tick: u64,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchSummary {
    pub branch_id: String,
    pub tick: u64,
    pub avg_hunger: f32,
    pub avg_stress: f32,
    pub avg_trust: f32,
    pub avg_memory_confidence: f32,
    pub event_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldState {
    pub branch_id: String,
    pub seed: u64,
    pub tick: u64,
    pub width: usize,
    pub height: usize,
    pub resources: Vec<f32>,
    pub norm_tax: f32,
    pub agents: Vec<AgentState>,
    pub events: Vec<EpochEvent>,
    rng_state: u64,
}

impl WorldState {
    pub fn new(
        branch_id: &str,
        seed: u64,
        width: usize,
        height: usize,
        agent_count: usize,
    ) -> Self {
        let mut rng_state = seed;
        let mut next_u64 = || {
            rng_state ^= rng_state << 13;
            rng_state ^= rng_state >> 7;
            rng_state ^= rng_state << 17;
            rng_state
        };

        let cell_total = width * height;
        let resources = (0..cell_total)
            .map(|_| 0.5 + (next_u64() % 50) as f32 / 100.0)
            .collect();

        let agents = (0..agent_count)
            .map(|i| {
                let cell = (next_u64() as usize) % cell_total;
                let bias = ((next_u64() % 200) as f32 - 100.0) / 100.0;
                let mut a = AgentState::new(i as u64 + 1, cell, bias);
                if i == 0 {
                    a.has_brain_snapshot = true;
                }
                a
            })
            .collect();

        Self {
            branch_id: branch_id.to_string(),
            seed,
            tick: 0,
            width,
            height,
            resources,
            norm_tax: 0.1,
            agents,
            events: Vec::new(),
            rng_state,
        }
    }

    pub fn apply_miracle(&mut self, miracle: Miracle) {
        match miracle {
            Miracle::Drought { factor } => {
                for r in &mut self.resources {
                    *r = (*r * (1.0 - factor)).max(0.0);
                }
                self.events.push(EpochEvent {
                    tick: self.tick,
                    kind: format!("drought:{factor:.2}"),
                });
            }
            Miracle::NormTax { delta } => {
                self.norm_tax = (self.norm_tax + delta).clamp(0.0, 1.0);
                self.events.push(EpochEvent {
                    tick: self.tick,
                    kind: format!("norm_tax:{:.2}", self.norm_tax),
                });
            }
            Miracle::InjectTaboo { trust_delta } => {
                for a in &mut self.agents {
                    a.trust_bias = (a.trust_bias + trust_delta).clamp(-1.0, 1.0);
                }
                self.events.push(EpochEvent {
                    tick: self.tick,
                    kind: format!("taboo:{trust_delta:.2}"),
                });
            }
        }
    }

    pub fn step(&mut self) {
        self.tick += 1;

        for r in &mut self.resources {
            *r = (*r + 0.08).min(1.0);
        }

        let len = self.agents.len();
        for i in 0..len {
            let cell = self.agents[i].cell_index;
            let res = self.resources[cell];
            self.resources[cell] = (res - 0.10).max(0.0);
            self.agents[i].step(res, self.norm_tax);

            if i + 1 < len {
                let other_id = self.agents[i + 1].id;
                let delta = if self.agents[i].hunger > 0.7 {
                    -0.25
                } else {
                    0.05
                };
                self.agents[i].record_event(other_id, delta);
            }
        }

        if self.tick % 50 == 0 && !self.agents.is_empty() {
            let parent_idx = (self.tick as usize / 50) % self.agents.len();
            let next_id = self.agents.iter().map(|a| a.id).max().unwrap_or(0) + 1;
            let child = AgentState::inherit_from(&self.agents[parent_idx], next_id, 0.25);
            if self.agents.len() > 64 {
                let replace_idx = (next_id as usize) % self.agents.len();
                self.agents[replace_idx] = child;
            } else {
                self.agents.push(child);
            }
        }
    }

    pub fn summary(&self) -> BranchSummary {
        let n = self.agents.len().max(1) as f32;
        let avg_hunger = self.agents.iter().map(|a| a.hunger).sum::<f32>() / n;
        let avg_stress = self.agents.iter().map(|a| a.stress).sum::<f32>() / n;
        let avg_trust = self.agents.iter().map(|a| a.trust_bias).sum::<f32>() / n;
        let mem_vals: Vec<f32> = self
            .agents
            .iter()
            .flat_map(|a| a.memories.iter().map(|m| m.confidence))
            .collect();
        let avg_memory_confidence = if mem_vals.is_empty() {
            0.0
        } else {
            mem_vals.iter().sum::<f32>() / mem_vals.len() as f32
        };

        BranchSummary {
            branch_id: self.branch_id.clone(),
            tick: self.tick,
            avg_hunger,
            avg_stress,
            avg_trust,
            avg_memory_confidence,
            event_count: self.events.len(),
        }
    }

    pub fn snapshot_bytes(&self) -> Result<Vec<u8>, bincode::Error> {
        bincode::serialize(self)
    }

    pub fn fork_from_bytes(bytes: &[u8], new_branch_id: &str) -> Result<Self, bincode::Error> {
        let mut world: WorldState = bincode::deserialize(bytes)?;
        world.branch_id = new_branch_id.to_string();
        world.events.push(EpochEvent {
            tick: world.tick,
            kind: format!("fork:{new_branch_id}"),
        });
        Ok(world)
    }
}
