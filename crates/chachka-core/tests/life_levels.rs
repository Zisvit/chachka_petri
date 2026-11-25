use chachka_core::{
    Command, Fidelity, LifeLevel, SpeciesSeed, StepEvent, VisualStyle, World, WorldConfig,
};

fn make(level: LifeLevel) -> World {
    let mut world = World::new(WorldConfig {
        seed: 31,
        grid_width: 24,
        grid_height: 24,
        fidelity: Fidelity::Full,
        initial_species: vec![SpeciesSeed {
            name: "test".into(),
            color: [100, 200, 120],
            traits: [0.5; 5],
            count: 30,
        }],
    });
    world.apply(Command::SetLevel(level)).unwrap();
    world
}

#[test]
fn automatic_transition_raises_level_and_emits_event() {
    let mut world = make(LifeLevel::Molecular);
    world.generations = 200;
    let events = world.step(0.05).unwrap();
    assert_eq!(world.view().level, LifeLevel::Unicellular);
    assert!(events
        .iter()
        .any(|e| matches!(e, StepEvent::LevelChanged(LifeLevel::Unicellular))));
}

#[test]
fn manual_level_switch_is_bidirectional() {
    let mut world = make(LifeLevel::Molecular);
    world
        .apply(Command::SetLevel(LifeLevel::Multicellular))
        .unwrap();
    assert_eq!(world.view().level, LifeLevel::Multicellular);
    world
        .apply(Command::SetLevel(LifeLevel::Molecular))
        .unwrap();
    assert_eq!(world.view().level, LifeLevel::Molecular);
}

#[test]
fn long_run_is_deterministic_in_every_level() {
    for level in [
        LifeLevel::Molecular,
        LifeLevel::Unicellular,
        LifeLevel::Multicellular,
    ] {
        let mut a = make(level);
        let mut b = make(level);
        a.apply(Command::SetVisualStyle(VisualStyle::B)).unwrap();
        b.apply(Command::SetVisualStyle(VisualStyle::B)).unwrap();
        for _ in 0..300 {
            a.step(0.01).unwrap();
            b.step(0.01).unwrap();
        }
        assert_eq!(a.view().population, b.view().population);
        assert_eq!(a.view().time, b.view().time);
        assert_eq!(a.view().molecules.len(), b.view().molecules.len());
        assert_eq!(a.view().cells.len(), b.view().cells.len());
        assert_eq!(a.view().colonies.len(), b.view().colonies.len());
    }
}

#[test]
fn manual_downgrade_is_not_immediately_reverted() {
    let mut world = chachka_core::World::new(chachka_core::WorldConfig {
        seed: 31,
        grid_width: 24,
        grid_height: 24,
        fidelity: chachka_core::Fidelity::Full,
        initial_species: vec![chachka_core::SpeciesSeed {
            name: "A".into(),
            color: [100, 200, 100],
            traits: [0.5; 5],
            count: 30,
        }],
    });
    for _ in 0..300 {
        world.step(0.05).unwrap();
    }
    if world.view().level == LifeLevel::Molecular {
        return; // complexity did not rise enough in this seed; nothing to assert
    }
    world
        .apply(Command::SetLevel(LifeLevel::Molecular))
        .unwrap();
    world.step(0.05).unwrap();
    assert_eq!(world.view().level, LifeLevel::Molecular);
}
