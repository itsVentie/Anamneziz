# Anamneziz

**Anamneziz** is an experimental Rust-based simulation framework for studying longitudinal artificial civilizations, functional state continuity, and comparative timeline divergence (**Fork & Diff**) with localized neurodynamic modules inspired by whole-brain emulation (WBE) research.

> **Scope & Methodological Note:** This repository does not implement biological brain reconstruction, literal mind uploading, or claims of conscious continuity. It serves as a deterministic computational testbed for evaluating memory-trace decay, generational drift, norm-driven stress dynamics, branch counterfactuals, and structural ablation over serialized state representations.

## Quick Start

```bash
cargo run -p daemon

```

During execution, the daemon performs the following protocol:

1. Initializes branch `main` under a fixed seed (`42`) and advances the simulation for 100 ticks.
2. Persists a binary snapshot of `main` to `data/anamneziz.redb`.
3. Instantiates two counterfactual branches—`rationing` (drought intervention with elevated `norm_tax`) and `free_market` (drought intervention with negative `trust_bias` shift).
4. Advances both branches for 200 additional ticks, records their snapshots and an ablated `brain_sim` dump in `redb`, and computes comparative summaries.

## Roadmap

* [x] Deterministic MVP workspace (`world_core`, `agent_core`, `brain_sim`, `daemon`)
* [x] Transactional snapshot and neural-dump persistence via `redb`
* [ ] Interactive CLI subcommands (`step`, `fork`, `diff`, `list`) in `apps/daemon`
* [ ] Coupling of memory confidence and drift rates to stress and trust in `agent_core`
* [ ] Observatory UI (`Tauri v2` / Web) for branch diffing and agent-state inspection

