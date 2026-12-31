use brain_sim::SpikingBlock;
use storage::Store;
use world_core::{Miracle, WorldState};

fn main() {
    let store = Store::open("data/anamnesis.redb").expect("open store");

    let mut main_world = WorldState::new("main", 42, 16, 16, 24);
    for _ in 0..100 {
        main_world.step();
    }

    let snap = main_world.snapshot_bytes().expect("snapshot");
    store.put_snapshot("main", &snap).expect("save main");

    let mut branch_a = WorldState::fork_from_bytes(&snap, "rationing").expect("fork a");
    let mut branch_b = WorldState::fork_from_bytes(&snap, "free_market").expect("fork b");

    branch_a.apply_miracle(Miracle::Drought { factor: 0.5 });
    branch_a.apply_miracle(Miracle::NormTax { delta: 0.35 });

    branch_b.apply_miracle(Miracle::Drought { factor: 0.5 });
    branch_b.apply_miracle(Miracle::InjectTaboo { trust_delta: -0.3 });

    for _ in 0..200 {
        branch_a.step();
        branch_b.step();
    }

    store
        .put_snapshot("rationing", &branch_a.snapshot_bytes().expect("snap a"))
        .expect("save a");
    store
        .put_snapshot("free_market", &branch_b.snapshot_bytes().expect("snap b"))
        .expect("save b");

    let mut archivist_brain = SpikingBlock::new(1, 32, 42);
    let brain_bytes = archivist_brain.to_bytes().expect("brain dump");
    store.put_brain(1, &brain_bytes).expect("save brain");
    archivist_brain.ablate(0.2);
    let _restored = SpikingBlock::from_bytes(&brain_bytes).expect("brain restore");

    let sa = branch_a.summary();
    let sb = branch_b.summary();

    println!(
        "tick={} | snap_bytes={} | brain_bytes={}",
        sa.tick,
        snap.len(),
        brain_bytes.len()
    );
    println!(
        "{}: hunger={:.3} stress={:.3} trust={:.3} mem_conf={:.3} events={}",
        sa.branch_id,
        sa.avg_hunger,
        sa.avg_stress,
        sa.avg_trust,
        sa.avg_memory_confidence,
        sa.event_count
    );
    println!(
        "{}: hunger={:.3} stress={:.3} trust={:.3} mem_conf={:.3} events={}",
        sb.branch_id,
        sb.avg_hunger,
        sb.avg_stress,
        sb.avg_trust,
        sb.avg_memory_confidence,
        sb.event_count
    );
    println!(
        "delta(a-b): stress={:+.3} trust={:+.3}",
        sa.avg_stress - sb.avg_stress,
        sa.avg_trust - sb.avg_trust
    );
}
