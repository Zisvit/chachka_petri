use crate::genetics::Genome;
use crate::life::{CellBody, Colony, Molecule};
use crate::organism::Organism;
use crate::physics::Environment;
use crate::types::*;
use rand::rngs::StdRng;
use rand::SeedableRng;

const STEP_ONCE_DT: f32 = 0.05;

#[derive(Debug, Clone)]
pub struct WorldConfig {
    pub seed: u64,
    pub grid_width: usize,
    pub grid_height: usize,
    pub fidelity: Fidelity,
    pub initial_species: Vec<SpeciesSeed>,
}

pub struct World {
    pub config: WorldConfig,
    pub rng: StdRng,
    pub env: Environment,
    pub organisms: Vec<Organism>,
    pub species: Vec<Species>,
    pub next_org_id: OrganismId,
    pub next_species_id: SpeciesId,
    pub time: f64,
    pub speed: f32,
    pub paused: bool,
    pub auto_level: bool,
    pub fidelity: Fidelity,
    pub events: Vec<StepEvent>,
    pub journal: Vec<Command>,
    pub level: LifeLevel,
    pub visual_style: VisualStyle,
    pub generations: u64,
    pub level_hold_until: f32,
    pub molecules: Vec<Molecule>,
    pub cells: Vec<CellBody>,
    pub colonies: Vec<Colony>,
}

pub struct WorldView<'a> {
    pub time: f64,
    pub temperature: f32,
    pub ph: f32,
    pub population: usize,
    pub species: &'a [Species],
    pub organisms: Vec<OrganismView>,
    pub substrate: &'a [f32],
    pub field_width: usize,
    pub field_height: usize,
    pub events: &'a [StepEvent],
    pub auto_level: bool,
    pub level: LifeLevel,
    pub visual_style: VisualStyle,
    pub generations: u64,
    pub complexity: f32,
    pub limiting_factor: &'static str,
    pub molecules: &'a [Molecule],
    pub cells: &'a [CellBody],
    pub colonies: &'a [Colony],
}

#[derive(Debug, Clone)]
pub struct SnapshotState {
    pub organisms: Vec<crate::organism::Organism>,
    pub species: Vec<crate::types::Species>,
    pub molecules: Vec<crate::life::Molecule>,
    pub cells: Vec<crate::life::CellBody>,
    pub colonies: Vec<crate::life::Colony>,
    pub next_org_id: crate::types::OrganismId,
    pub next_species_id: crate::types::SpeciesId,
    pub generations: u64,
    pub level: crate::types::LifeLevel,
    pub visual_style: crate::types::VisualStyle,
    pub level_hold_until: f32,
    pub time: f64,
    pub env: Environment,
    pub rng: StdRng,
    pub config: WorldConfig,
}

impl World {
    pub fn new(config: WorldConfig) -> Self {
        let rng = StdRng::seed_from_u64(config.seed);
        let env = Environment::new(config.grid_width, config.grid_height);
        let mut world = Self {
            config: config.clone(),
            rng,
            env,
            organisms: Vec::new(),
            species: Vec::new(),
            next_org_id: 1,
            next_species_id: 1,
            time: 0.0,
            speed: 1.0,
            paused: false,
            auto_level: true,
            fidelity: config.fidelity,
            events: Vec::new(),
            journal: Vec::new(),
            level: LifeLevel::default(),
            visual_style: VisualStyle::default(),
            generations: 0,
            level_hold_until: 0.0,
            molecules: (0..crate::life::SUBSTRATES.len())
                .map(|i| Molecule {
                    substrate: i,
                    count: 50,
                    x: (i as f32 + 1.0) * (config.grid_width as f32 / 8.0),
                    y: config.grid_height as f32 * 0.5,
                })
                .collect(),
            cells: Vec::new(),
            colonies: Vec::new(),
        };
        for seed in &config.initial_species {
            world.add_species(seed.clone());
        }
        world
    }

    fn add_species(&mut self, seed: SpeciesSeed) {
        let id = self.next_species_id;
        self.next_species_id += 1;
        self.species.push(Species {
            id,
            name: seed.name,
            color: seed.color,
            traits: seed.traits,
            origin_time: self.time,
            population: 0,
        });
        for _ in 0..seed.count {
            let x = rand::Rng::gen_range(&mut self.rng, 1..self.config.grid_width - 1) as f32;
            let y = rand::Rng::gen_range(&mut self.rng, 1..self.config.grid_height - 1) as f32;
            let genome = Genome::from_traits(seed.traits);
            self.organisms
                .push(Organism::new(self.next_org_id, id, genome, x, y));
            self.next_org_id += 1;
        }
    }

    pub fn apply(&mut self, cmd: Command) -> Result<(), ChachkaError> {
        match &cmd {
            Command::SetParam(p, v) => self.env.set_param(*p, *v)?,
            Command::SetSubstrate(s, v) => self.env.set_substrate(*s, *v)?,
            Command::AddSpecies(seed) => self.add_species(seed.clone()),
            Command::InjectMutagen { strength, region } => {
                if !strength.is_finite() || *strength < 0.0 {
                    return Err(ChachkaError::InvalidParam(
                        "mutagen strength",
                        0.0,
                        f32::MAX,
                        *strength,
                    ));
                }
                for o in &mut self.organisms {
                    let inside = region.map_or(true, |r| {
                        (o.x as usize) >= r.x
                            && (o.x as usize) < r.x + r.w
                            && (o.y as usize) >= r.y
                            && (o.y as usize) < r.y + r.h
                    });
                    if inside {
                        o.genome = o.genome.mutate(&mut self.rng, *strength);
                    }
                }
            }
            Command::Cross { a, b } => {
                let ga = self
                    .organisms
                    .iter()
                    .find(|o| o.id == *a)
                    .map(|o| o.genome.traits);
                let gb = self
                    .organisms
                    .iter()
                    .find(|o| o.id == *b)
                    .map(|o| o.genome.traits);
                if let (Some(ta), Some(tb)) = (ga, gb) {
                    let mut traits = [0.0; 5];
                    for i in 0..5 {
                        traits[i] = (ta[i] + tb[i]) * 0.5;
                    }
                    let species_id = self
                        .organisms
                        .iter()
                        .find(|o| o.id == *a)
                        .unwrap()
                        .species_id;
                    let child = Organism::new(
                        self.next_org_id,
                        species_id,
                        Genome::from_traits(traits),
                        8.0,
                        8.0,
                    );
                    self.next_org_id += 1;
                    self.organisms.push(child);
                }
            }
            Command::SelectFor { r#trait, intensity } => {
                let idx = match r#trait {
                    Trait::GrowthRate => 0,
                    Trait::StressResistance => 1,
                    Trait::Motility => 2,
                    Trait::SubstrateAffinity => 3,
                    Trait::ToxinResistance => 4,
                };
                for o in &mut self.organisms {
                    o.genome.traits[idx] = (o.genome.traits[idx] + intensity).clamp(0.0, 1.0);
                }
            }
            Command::NameSpecies { id, name } => {
                if let Some(s) = self.species.iter_mut().find(|s| s.id == *id) {
                    s.name = name.clone();
                }
            }
            Command::SetLevel(level) => {
                if self.level != *level {
                    self.level = *level;
                    self.level_hold_until = self.complexity() + 2.0;
                    self.events.push(StepEvent::LevelChanged(*level));
                    self.auto_level = false;
                }
            }
            Command::SetVisualStyle(style) => self.visual_style = *style,
            Command::SetSpeed(speed) => self.speed = *speed,
            Command::Pause => self.paused = true,
            Command::Resume => self.paused = false,
            Command::StepOnce => {
                self.paused = false;
                let result = self.step(STEP_ONCE_DT);
                self.paused = true;
                result?;
            }
            Command::SetFidelity(f) => {
                self.fidelity = *f;
                self.config.fidelity = *f;
            }
            Command::SetAutoLevel(enabled) => self.auto_level = *enabled,
            Command::Reset(seed) => {
                let fresh = World::new(WorldConfig {
                    seed: *seed,
                    ..self.config.clone()
                });
                *self = fresh;
            }
            Command::LoadSnapshot(snapshot) => {
                if let Some(state) = &snapshot.state {
                    self.config = state.config.clone();
                    self.organisms = state.organisms.clone();
                    self.species = state.species.clone();
                    self.molecules = state.molecules.clone();
                    self.cells = state.cells.clone();
                    self.colonies = state.colonies.clone();
                    self.next_org_id = state.next_org_id;
                    self.next_species_id = state.next_species_id;
                    self.generations = state.generations;
                    self.level = state.level;
                    self.visual_style = state.visual_style;
                    self.level_hold_until = state.level_hold_until;
                    self.time = state.time;
                    self.env = state.env.clone();
                    self.rng = state.rng.clone();
                    self.fidelity = state.config.fidelity;
                    self.events.clear();
                } else {
                    let mut fresh = World::new(WorldConfig {
                        seed: snapshot.seed,
                        ..self.config.clone()
                    });
                    for cmd in &snapshot.commands {
                        fresh.apply(cmd.clone())?;
                    }
                    *self = fresh;
                }
            }
        }
        self.journal.push(cmd);
        Ok(())
    }

    pub fn step(&mut self, dt: f32) -> Result<Vec<StepEvent>, ChachkaError> {
        crate::engine::step_world(self, dt)
    }

    pub fn snapshot(&self) -> WorldSnapshot {
        WorldSnapshot {
            seed: self.config.seed,
            time: self.time,
            commands: self.journal.clone(),
            state: Some(SnapshotState {
                organisms: self.organisms.clone(),
                species: self.species.clone(),
                molecules: self.molecules.clone(),
                cells: self.cells.clone(),
                colonies: self.colonies.clone(),
                next_org_id: self.next_org_id,
                next_species_id: self.next_species_id,
                generations: self.generations,
                level: self.level,
                visual_style: self.visual_style,
                level_hold_until: self.level_hold_until,
                time: self.time,
                env: self.env.clone(),
                rng: self.rng.clone(),
                config: self.config.clone(),
            }),
        }
    }

    pub fn complexity(&self) -> f32 {
        if self.organisms.is_empty() {
            return self.generations as f32 / 50.0 + self.species.len() as f32 / 5.0;
        }
        let trait_sum: f32 = self
            .organisms
            .iter()
            .map(|o| o.genome.traits.iter().sum::<f32>())
            .sum();
        trait_sum / (self.organisms.len() as f32 * 5.0)
            + self.generations as f32 / 50.0
            + self.species.len() as f32 / 5.0
    }

    pub fn step_once(&mut self, dt: f32) -> Result<Vec<StepEvent>, ChachkaError> {
        let was_paused = self.paused;
        self.paused = false;
        let result = self.step(dt);
        self.paused = was_paused;
        result
    }

    pub fn view(&self) -> WorldView<'_> {
        let organisms = self
            .organisms
            .iter()
            .map(|o| OrganismView {
                id: o.id,
                species_id: o.species_id,
                x: o.x,
                y: o.y,
                mass: o.mass,
                age: o.age,
                energy: o.energy,
            })
            .collect();
        WorldView {
            time: self.time,
            temperature: self.env.temperature(),
            ph: self.env.ph(),
            population: self.organisms.len(),
            species: &self.species,
            organisms,
            substrate: &self.env.substrate_fields[&Substrate::Glucose].data,
            field_width: self.config.grid_width,
            field_height: self.config.grid_height,
            events: &self.events,
            auto_level: self.auto_level,
            level: self.level,
            visual_style: self.visual_style,
            generations: self.generations,
            complexity: self.complexity(),
            limiting_factor: crate::life::limiting_factor(&self.env),
            molecules: &self.molecules,
            cells: &self.cells,
            colonies: &self.colonies,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Param, SpeciesSeed, Trait};

    fn base_world(seed: u64) -> World {
        World::new(WorldConfig {
            seed,
            grid_width: 16,
            grid_height: 16,
            fidelity: Fidelity::Fast,
            initial_species: vec![SpeciesSeed {
                name: "B. subtilis".into(),
                color: [110, 220, 140],
                traits: [0.5; 5],
                count: 40,
            }],
        })
    }

    #[test]
    fn commands_change_environment() {
        let mut w = base_world(1);
        w.apply(Command::SetParam(Param::Temperature, 45.0))
            .unwrap();
        assert_eq!(w.view().temperature, 45.0);
    }

    #[test]
    fn same_seed_is_deterministic() {
        let mut a = base_world(7);
        let mut b = base_world(7);
        for _ in 0..200 {
            a.step(0.05).unwrap();
            b.step(0.05).unwrap();
        }
        assert_eq!(a.view().population, b.view().population);
        assert_eq!(a.view().time, b.view().time);
    }

    #[test]
    fn manual_level_switch_updates_view_and_emits_event() {
        let mut w = base_world(1);
        assert_eq!(w.view().level, LifeLevel::Molecular);
        w.apply(Command::SetLevel(LifeLevel::Unicellular)).unwrap();
        assert_eq!(w.view().level, LifeLevel::Unicellular);
        assert!(w
            .events
            .iter()
            .any(|e| matches!(e, StepEvent::LevelChanged(LifeLevel::Unicellular))));
    }

    #[test]
    fn visual_style_command_updates_view() {
        let mut w = base_world(1);
        w.apply(Command::SetVisualStyle(VisualStyle::C)).unwrap();
        assert_eq!(w.view().visual_style, VisualStyle::C);
    }

    #[test]
    fn manual_selection_and_crossing_work() {
        let mut w = base_world(3);
        let ids: Vec<_> = w.organisms.iter().take(2).map(|o| o.id).collect();
        if ids.len() == 2 {
            w.apply(Command::Cross {
                a: ids[0],
                b: ids[1],
            })
            .unwrap();
            w.apply(Command::SelectFor {
                r#trait: Trait::GrowthRate,
                intensity: 0.1,
            })
            .unwrap();
            w.step(0.05).unwrap();
            assert!(w.view().population >= 40);
        }
    }

    #[test]
    fn set_fidelity_updates_config_and_survives_reset() {
        let mut w = base_world(1);
        assert_eq!(w.fidelity, Fidelity::Fast);
        w.apply(Command::SetFidelity(Fidelity::Full)).unwrap();
        assert_eq!(w.fidelity, Fidelity::Full);
        assert_eq!(w.config.fidelity, Fidelity::Full);
        w.apply(Command::Reset(77)).unwrap();
        assert_eq!(w.fidelity, Fidelity::Full);
        assert_eq!(w.config.fidelity, Fidelity::Full);
    }

    #[test]
    fn manual_downgrade_sets_hold_until_above_complexity() {
        let mut w = base_world(1);
        for _ in 0..40 {
            w.step(0.05).unwrap();
        }
        w.apply(Command::SetLevel(LifeLevel::Unicellular)).unwrap();
        let complexity = w.complexity();
        assert!(w.level_hold_until >= complexity + 2.0);
        w.apply(Command::SetLevel(LifeLevel::Molecular)).unwrap();
        let lowered = w.complexity();
        assert!(w.level_hold_until >= lowered + 2.0);
        assert_eq!(w.level, LifeLevel::Molecular);
    }

    #[test]
    fn step_once_runs_one_step_while_paused() {
        let mut w = base_world(1);
        w.apply(Command::Pause).unwrap();
        let t0 = w.time;
        let events = w.step_once(0.05).unwrap();
        assert!(w.paused);
        assert!(w.time > t0);
        assert_eq!(events.len(), w.view().events.len());
    }

    #[test]
    fn inject_mutagen_rejects_invalid_strength_without_journaling() {
        let mut w = base_world(1);
        let before = w.journal.len();
        assert!(w
            .apply(Command::InjectMutagen {
                strength: -0.1,
                region: None,
            })
            .is_err());
        assert_eq!(w.journal.len(), before);
        assert!(w
            .apply(Command::InjectMutagen {
                strength: f32::NAN,
                region: None,
            })
            .is_err());
        assert_eq!(w.journal.len(), before);
    }

    #[test]
    fn step_once_advances_exactly_one_step_and_pauses() {
        let mut w = base_world(1);
        let before = w.time;
        w.apply(Command::StepOnce).unwrap();
        assert!((w.time - before - 0.05).abs() < 1e-6);
        assert!(w.paused);
    }

    #[test]
    fn auto_level_is_enabled_by_default() {
        let w = base_world(1);
        assert!(w.auto_level);
        assert!(w.view().auto_level);
    }

    #[test]
    fn manual_level_switch_disables_auto_level_until_reenabled() {
        let mut w = base_world(1);
        w.apply(Command::SetLevel(LifeLevel::Unicellular)).unwrap();
        assert!(!w.auto_level);
        assert!(!w.view().auto_level);
        w.apply(Command::SetAutoLevel(true)).unwrap();
        assert!(w.auto_level);
        assert!(w.view().auto_level);
    }
}
