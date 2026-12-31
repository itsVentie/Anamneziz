use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryTrace {
    pub subject_id: u64,
    pub valence: f32,
    pub confidence: f32,
    pub age_ticks: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentState {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub cell_index: usize,
    pub hunger: f32,
    pub stress: f32,
    pub trust_bias: f32,
    pub memories: Vec<MemoryTrace>,
    pub has_brain_snapshot: bool,
}

impl AgentState {
    pub fn new(id: u64, cell_index: usize, trust_bias: f32) -> Self {
        Self {
            id,
            parent_id: None,
            cell_index,
            hunger: 0.2,
            stress: 0.1,
            trust_bias,
            memories: Vec::new(),
            has_brain_snapshot: false,
        }
    }

    pub fn inherit_from(parent: &AgentState, child_id: u64, drift: f32) -> Self {
        let mut memories = Vec::with_capacity(parent.memories.len());
        for m in &parent.memories {
            let decayed_conf = (m.confidence * (1.0 - drift)).clamp(0.0, 1.0);
            if decayed_conf > 0.08 {
                memories.push(MemoryTrace {
                    subject_id: m.subject_id,
                    valence: (m.valence * (1.0 - drift * 0.5)).clamp(-1.0, 1.0),
                    confidence: decayed_conf,
                    age_ticks: m.age_ticks + 1,
                });
            }
        }
        Self {
            id: child_id,
            parent_id: Some(parent.id),
            cell_index: parent.cell_index,
            hunger: 0.15,
            stress: parent.stress * 0.4,
            trust_bias: (parent.trust_bias + drift * 0.1).clamp(-1.0, 1.0),
            memories,
            has_brain_snapshot: parent.has_brain_snapshot,
        }
    }

    pub fn record_event(&mut self, subject_id: u64, delta_valence: f32) {
        if let Some(existing) = self
            .memories
            .iter_mut()
            .find(|m| m.subject_id == subject_id)
        {
            existing.valence = (existing.valence * 0.7 + delta_valence * 0.3).clamp(-1.0, 1.0);
            existing.confidence = (existing.confidence + 0.2).min(1.0);
            existing.age_ticks = 0;
        } else {
            self.memories.push(MemoryTrace {
                subject_id,
                valence: delta_valence.clamp(-1.0, 1.0),
                confidence: 0.6,
                age_ticks: 0,
            });
        }
    }

    pub fn step(&mut self, local_resource: f32, norm_tax: f32) {
        let effective_resource = (local_resource * (1.0 - norm_tax * 0.25)).max(0.0);
        let intake = (effective_resource * 0.45).min(0.18);
        self.hunger = (self.hunger + 0.035 - intake).clamp(0.0, 1.0);

        let paranoia = (-self.trust_bias).max(0.0) * 0.04;
        let tax_pressure = norm_tax * 0.03;
        if self.hunger > 0.55 {
            self.stress = (self.stress + 0.04 + paranoia + tax_pressure).min(1.0);
        } else {
            self.stress = (self.stress - 0.04 + paranoia * 0.5).clamp(0.0, 1.0);
        }

        for m in &mut self.memories {
            m.age_ticks += 1;
            let decay = 0.992 - (self.stress * 0.005);
            m.confidence = (m.confidence * decay.clamp(0.95, 0.999)).max(0.0);
        }
        self.memories.retain(|m| m.confidence > 0.05);
    }
}
