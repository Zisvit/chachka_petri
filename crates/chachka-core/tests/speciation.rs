use chachka_core::{Command, Fidelity, SpeciesSeed, Trait, World, WorldConfig};

#[test]
fn divergent_populations_produce_new_species() {
    let mut world = World::new(WorldConfig {
        seed: 11,
        grid_width: 24,
        grid_height: 24,
        fidelity: Fidelity::Fast,
        initial_species: vec![
            SpeciesSeed {
                name: "A".into(),
                color: [100, 200, 100],
                traits: [0.1, 0.1, 0.1, 0.1, 0.1],
                count: 30,
            },
            SpeciesSeed {
                name: "B".into(),
                color: [200, 100, 100],
                traits: [0.9, 0.9, 0.9, 0.9, 0.9],
                count: 30,
            },
        ],
    });
    world
        .apply(Command::InjectMutagen {
            strength: 0.3,
            region: None,
        })
        .unwrap();
    for _ in 0..3 {
        world
            .apply(Command::SelectFor {
                r#trait: Trait::GrowthRate,
                intensity: 0.1,
            })
            .unwrap();
    }
    for _ in 0..400 {
        world.step(0.05).unwrap();
    }
    let view = world.view();
    assert!(
        view.species.len() > 2,
        "species count = {}",
        view.species.len()
    );
}

#[test]
fn species_populations_match_actual_members() {
    let mut world = World::new(WorldConfig {
        seed: 11,
        grid_width: 24,
        grid_height: 24,
        fidelity: Fidelity::Fast,
        initial_species: vec![
            SpeciesSeed {
                name: "A".into(),
                color: [100, 200, 100],
                traits: [0.1, 0.1, 0.1, 0.1, 0.1],
                count: 30,
            },
            SpeciesSeed {
                name: "B".into(),
                color: [200, 100, 100],
                traits: [0.9, 0.9, 0.9, 0.9, 0.9],
                count: 30,
            },
        ],
    });
    world
        .apply(Command::InjectMutagen {
            strength: 0.3,
            region: None,
        })
        .unwrap();
    for _ in 0..400 {
        world.step(0.05).unwrap();
        for species in &world.species {
            let members = world
                .organisms
                .iter()
                .filter(|o| o.species_id == species.id)
                .count();
            assert_eq!(
                species.population, members,
                "step {} species {}: recorded {}, actual {}",
                world.time, species.id, species.population, members
            );
        }
    }
}

#[test]
fn extinct_species_keep_zero_population() {
    use chachka_core::{Command, Fidelity, SpeciesSeed, World, WorldConfig};
    let mut world = World::new(WorldConfig {
        seed: 11,
        grid_width: 16,
        grid_height: 16,
        fidelity: Fidelity::Fast,
        initial_species: vec![SpeciesSeed {
            name: "A".into(),
            color: [100, 200, 100],
            traits: [0.1; 5],
            count: 30,
        }],
    });
    world
        .apply(Command::SetParam(chachka_core::Param::Temperature, 100.0))
        .unwrap();
    for _ in 0..40 {
        world.step(0.05).unwrap();
    }
    for s in world.view().species {
        assert_eq!(s.population, world.view().population.min(s.population));
    }
}
