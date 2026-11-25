use chachka_core::{
    Command, Fidelity, LifeLevel, Param, SpeciesSeed, VisualStyle, World, WorldConfig,
};

fn make() -> World {
    World::new(WorldConfig {
        seed: 17,
        grid_width: 16,
        grid_height: 16,
        fidelity: Fidelity::Fast,
        initial_species: vec![SpeciesSeed {
            name: "E. coli".into(),
            color: [90, 200, 120],
            traits: [0.5; 5],
            count: 50,
        }],
    })
}

#[test]
fn hardening_invariants_still_hold() {
    let mut w = make();
    w.apply(Command::SetFidelity(Fidelity::Full)).unwrap();
    w.apply(Command::SetLevel(LifeLevel::Unicellular)).unwrap();
    w.apply(Command::SetVisualStyle(VisualStyle::B)).unwrap();
    for _ in 0..20 {
        w.step(0.05).unwrap();
    }

    let snapshot = w.snapshot();
    assert!(snapshot.state.is_some());
    let mut restored = make();
    restored.apply(Command::LoadSnapshot(snapshot)).unwrap();
    let rv = restored.view();
    assert_eq!(rv.time, w.view().time);
    assert_eq!(rv.level, LifeLevel::Unicellular);
    assert_eq!(rv.visual_style, VisualStyle::B);
    assert_eq!(restored.config.fidelity, Fidelity::Full);

    w.apply(Command::Reset(7)).unwrap();
    assert_eq!(w.snapshot().commands.len(), 1);

    assert!(w
        .apply(Command::SetParam(Param::Temperature, f32::NAN))
        .is_err());
    assert!(w.step(2.0).is_err());

    let events = w.step(0.05).unwrap();
    assert_eq!(w.view().events.len(), events.len());
}
