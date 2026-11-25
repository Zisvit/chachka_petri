use chachka_core::{Command, Fidelity, SpeciesSeed, World, WorldConfig};
use chachka_core::{LifeLevel, VisualStyle};

fn make() -> World {
    World::new(WorldConfig {
        seed: 99,
        grid_width: 32,
        grid_height: 32,
        fidelity: Fidelity::Fast,
        initial_species: vec![SpeciesSeed {
            name: "E. coli".into(),
            color: [90, 200, 120],
            traits: [0.5; 5],
            count: 200,
        }],
    })
}

#[test]
fn thousand_steps_are_stable() {
    let mut world = make();
    for _ in 0..1000 {
        let events = world.step(0.01).unwrap();
        assert!(events
            .iter()
            .all(|e| !matches!(e, chachka_core::StepEvent::Error(_))));
    }
    let view = world.view();
    assert!(view.population > 0);
    assert!(view.time > 9.0);
}

#[test]
fn replay_reproduces_state() {
    let commands = vec![
        Command::SetParam(chachka_core::Param::Temperature, 40.0),
        Command::InjectMutagen {
            strength: 0.05,
            region: None,
        },
    ];
    let mut a = make();
    let snapshot = {
        for c in &commands {
            a.apply(c.clone()).unwrap();
        }
        for _ in 0..100 {
            a.step(0.05).unwrap();
        }
        let mut snapshot = a.snapshot();
        snapshot.state = None; // legacy command-log replay path
        snapshot
    };
    let mut b = make();
    b.apply(Command::LoadSnapshot(snapshot)).unwrap();
    for _ in 0..100 {
        b.step(0.05).unwrap();
    }
    assert_eq!(a.view().population, b.view().population);
    assert_eq!(a.view().time, b.view().time);
}

#[test]
fn snapshot_restores_full_state() {
    let config = || WorldConfig {
        seed: 99,
        grid_width: 16,
        grid_height: 16,
        fidelity: Fidelity::Full,
        initial_species: vec![SpeciesSeed {
            name: "E. coli".into(),
            color: [90, 200, 120],
            traits: [0.5; 5],
            count: 50,
        }],
    };
    let mut a = World::new(config());
    a.apply(Command::SetLevel(LifeLevel::Unicellular)).unwrap();
    a.apply(Command::SetVisualStyle(VisualStyle::C)).unwrap();
    a.apply(Command::SetFidelity(Fidelity::Full)).unwrap();
    for _ in 0..40 {
        a.step(0.05).unwrap();
    }
    let snapshot = a.snapshot();
    assert!(snapshot.state.is_some());

    let mut b = World::new(config());
    b.apply(Command::LoadSnapshot(snapshot)).unwrap();
    assert_eq!(b.view().time, a.view().time);
    assert_eq!(b.view().population, a.view().population);
    assert_eq!(b.view().level, LifeLevel::Unicellular);
    assert_eq!(b.view().visual_style, VisualStyle::C);
    assert_eq!(b.fidelity, Fidelity::Full);
    for _ in 0..20 {
        a.step(0.05).unwrap();
        b.step(0.05).unwrap();
    }
    assert_eq!(b.view().population, a.view().population);
    assert_eq!(b.view().time, a.view().time);
}

#[test]
fn reset_does_not_carry_old_commands() {
    let mut w = make();
    w.apply(Command::SetParam(chachka_core::Param::Temperature, 40.0))
        .unwrap();
    let before = w.snapshot().commands.len();
    w.apply(Command::Reset(42)).unwrap();
    let snap = w.snapshot();
    assert!(!snap
        .commands
        .iter()
        .any(|c| matches!(c, Command::SetParam(..))));
    assert_eq!(snap.commands.len(), 1);
    assert!(before >= 1);
}

#[test]
fn events_survive_a_successful_step() {
    let mut w = make();
    let events = w.step(0.05).unwrap();
    assert_eq!(w.view().events.len(), events.len());
}
