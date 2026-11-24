use crate::genetics::Genome;
use crate::organism::Organism;
use crate::physics::Environment;
use crate::types::*;
use rand::rngs::StdRng;
use rand::SeedableRng;

#[derive(Clone)]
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
    pub fidelity: Fidelity,
    pub events: Vec<StepEvent>,
    pub journal: Vec<Command>,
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
            fidelity: config.fidelity,
            events: Vec::new(),
            journal: Vec::new(),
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
            self.organisms.push(Organism::new(self.next_org_id, id, genome, x, y));
            self.next_org_id += 1;
        }
    }

    pub fn apply(&mut self, cmd: Command) -> Result<(), ChachkaError> {
        match &cmd {
            Command::SetParam(p, v) => self.env.set_param(*p, *v)?,
            Command::SetSubstrate(s, v) => self.env.set_substrate(*s, *v)?,
            Command::AddSpecies(seed) => self.add_species(seed.clone()),
            Command::InjectMutagen { strength, region } => {
                for o in &mut self.organisms {
                    let inside = region.map_or(true, |r| {
                        (o.x as usize) >= r.x && (o.x as usize) < r.x + r.w
                            && (o.y as usize) >= r.y && (o.y as usize) < r.y + r.h
                    });
                    if inside {
                        o.genome = o.genome.mutate(&mut self.rng, *strength);
                    }
                }
            }
            Command::Cross { a, b } => {
                let ga = self.organisms.iter().find(|o| o.id == *a).map(|o| o.genome.traits);
                let gb = self.organisms.iter().find(|o| o.id == *b).map(|o| o.genome.traits);
                if let (Some(ta), Some(tb)) = (ga, gb) {
                    let mut traits = [0.0; 5];
                    for i in 0..5 { traits[i] = (ta[i] + tb[i]) * 0.5; }
                    let species_id = self.organisms.iter().find(|o| o.id == *a).unwrap().species_id;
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
            Command::SetSpeed(speed) => self.speed = *speed,
            Command::Pause => self.paused = true,
            Command::Resume => self.paused = false,
            Command::StepOnce => self.paused = false,
            Command::SetFidelity(f) => self.fidelity = *f,
            Command::SetLevel(_) | Command::SetVisualStyle(_) => {}
            Command::Reset(seed) => {
                let mut fresh = World::new(WorldConfig {
                    seed: *seed,
                    ..self.config.clone()
                });
                fresh.journal = self.journal.clone();
                *self = fresh;
            }
            Command::LoadSnapshot(snapshot) => {
                let mut fresh = World::new(WorldConfig {
                    seed: snapshot.seed,
                    ..self.config.clone()
                });
                for cmd in &snapshot.commands { fresh.apply(cmd.clone())?; }
                *self = fresh;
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
        }
    }

    pub fn view(&self) -> WorldView<'_> {
        let organisms = self.organisms.iter().map(|o| OrganismView {
            id: o.id,
            species_id: o.species_id,
            x: o.x,
            y: o.y,
            mass: o.mass,
            age: o.age,
            energy: o.energy,
        }).collect();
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
        w.apply(Command::SetParam(Param::Temperature, 45.0)).unwrap();
        assert_eq!(w.view().temperature, 45.0);
    }

    #[test]
    fn same_seed_is_deterministic() {
        let mut a = base_world(7);
        let mut b = base_world(7);
        for _ in 0..200 { a.step(0.05).unwrap(); b.step(0.05).unwrap(); }
        assert_eq!(a.view().population, b.view().population);
        assert_eq!(a.view().time, b.view().time);
    }

    #[test]
    fn manual_selection_and_crossing_work() {
        let mut w = base_world(3);
        let ids: Vec<_> = w.organisms.iter().take(2).map(|o| o.id).collect();
        if ids.len() == 2 {
            w.apply(Command::Cross { a: ids[0], b: ids[1] }).unwrap();
            w.apply(Command::SelectFor { r#trait: Trait::GrowthRate, intensity: 0.1 }).unwrap();
            w.step(0.05).unwrap();
            assert!(w.view().population >= 40);
        }
    }
}
