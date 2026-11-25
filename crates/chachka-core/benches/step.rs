use chachka_core::{Fidelity, SpeciesSeed, World, WorldConfig};
use criterion::{criterion_group, criterion_main, Criterion};

fn bench_step(c: &mut Criterion) {
    let mut world = World::new(WorldConfig {
        seed: 1,
        grid_width: 64,
        grid_height: 64,
        fidelity: Fidelity::Fast,
        initial_species: vec![SpeciesSeed {
            name: "bench".into(),
            color: [100, 100, 100],
            traits: [0.5; 5],
            count: 10_000,
        }],
    });
    c.bench_function("step_10k_agents", |b| b.iter(|| world.step(0.01).unwrap()));
}

criterion_group!(benches, bench_step);
criterion_main!(benches);
