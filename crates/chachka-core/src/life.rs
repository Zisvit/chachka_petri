use std::collections::HashMap;

use crate::types::{ChachkaError, LifeLevel, OrganismId, Substrate, VisualStyle};

pub const LEVEL_UP_UNICELLULAR: f32 = 4.0;
pub const LEVEL_UP_MULTICELLULAR: f32 = 7.0;

pub const SUBSTRATES: [Substrate; 6] = [
    Substrate::Glucose,
    Substrate::Lactose,
    Substrate::AminoAcids,
    Substrate::Phosphate,
    Substrate::Sulfate,
    Substrate::TraceElements,
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Molecule {
    pub substrate: usize,
    pub count: u32,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellBody {
    pub organism_id: OrganismId,
    pub radius: f32,
    pub granules: u8,
    pub flagellum: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColonyKind {
    Cluster,
    Filament,
    Tissue,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Colony {
    pub id: u64,
    pub kind: ColonyKind,
    pub x: f32,
    pub y: f32,
    pub members: Vec<OrganismId>,
}

impl Colony {
    pub fn kind_for(style: VisualStyle) -> ColonyKind {
        match style {
            VisualStyle::A => ColonyKind::Cluster,
            VisualStyle::B => ColonyKind::Filament,
            VisualStyle::C => ColonyKind::Tissue,
        }
    }
}

pub fn level_up_threshold(level: LifeLevel) -> Option<f32> {
    match level {
        LifeLevel::Molecular => Some(LEVEL_UP_UNICELLULAR),
        LifeLevel::Unicellular => Some(LEVEL_UP_MULTICELLULAR),
        LifeLevel::Multicellular => None,
    }
}

use crate::world::World;

/// Rebuild rendering layers and apply the rules of the active level.
pub fn sync(world: &mut World, dt: f32) -> Result<(), ChachkaError> {
    world.cells.clear();
    for o in &world.organisms {
        world.cells.push(CellBody {
            organism_id: o.id,
            radius: (2.0 + o.mass * 3.0).min(9.0),
            granules: (o.energy * 4.0).clamp(0.0, 8.0) as u8,
            flagellum: (o.genome.traits[2] * std::f32::consts::TAU * world.time as f32).sin(),
        });
    }

    let mut positions: HashMap<crate::types::OrganismId, (f32, f32)> = HashMap::new();
    for o in &world.organisms {
        positions.insert(o.id, (o.x, o.y));
    }

    let mut buckets: HashMap<(usize, usize), Vec<crate::types::OrganismId>> = HashMap::new();
    for o in &world.organisms {
        let key = ((o.x / 8.0) as usize, (o.y / 8.0) as usize);
        buckets.entry(key).or_default().push(o.id);
    }
    let mut keys: Vec<(usize, usize)> = buckets.keys().copied().collect();
    keys.sort_unstable();

    let mut next_colony_id = 1u64;
    world.colonies.clear();
    for key in keys {
        let members = buckets[&key].clone();
        if members.len() < 3 {
            continue;
        }
        let (mut sx, mut sy) = (0.0_f32, 0.0_f32);
        for id in &members {
            if let Some(&(x, y)) = positions.get(id) {
                sx += x;
                sy += y;
            }
        }
        let n = members.len() as f32;
        world.colonies.push(Colony {
            id: next_colony_id,
            kind: Colony::kind_for(world.visual_style),
            x: sx / n,
            y: sy / n,
            members,
        });
        next_colony_id += 1;
    }

    match world.level {
        crate::types::LifeLevel::Molecular => {
            if world.fidelity == crate::types::Fidelity::Full {
                step_molecules(world, dt);
            }
        }
        crate::types::LifeLevel::Unicellular => {
            for o in &mut world.organisms {
                let (gx, gy) = chemotaxis(
                    &world.env,
                    o.x,
                    o.y,
                    world.config.grid_width,
                    world.config.grid_height,
                );
                o.x = (o.x + gx * dt * 2.0).clamp(0.0, world.config.grid_width as f32 - 1.0);
                o.y = (o.y + gy * dt * 2.0).clamp(0.0, world.config.grid_height as f32 - 1.0);
            }
        }
        crate::types::LifeLevel::Multicellular => {
            for colony in &world.colonies {
                let x = (colony.x as usize).min(world.config.grid_width - 1);
                let y = (colony.y as usize).min(world.config.grid_height - 1);
                let bonus = 0.01 * colony.members.len() as f32 * dt;
                world
                    .env
                    .add_substrate(Substrate::AminoAcids, x, y, bonus)?;
            }
        }
    }
    Ok(())
}

fn step_molecules(world: &mut World, dt: f32) {
    for molecule in &mut world.molecules {
        let substrate = SUBSTRATES[molecule.substrate];
        let x = (molecule.x as usize).min(world.config.grid_width - 1);
        let y = (molecule.y as usize).min(world.config.grid_height - 1);
        let propensity = world.env.substrate(substrate, x, y) / 10.0;
        let counts = [molecule.count];
        let next =
            crate::stochastic::gillespie_step(&counts, &[-1], &[propensity], &mut world.rng, dt);
        molecule.count = next[0];
    }
}

pub fn chemotaxis(
    env: &crate::physics::Environment,
    x: f32,
    y: f32,
    width: usize,
    height: usize,
) -> (f32, f32) {
    let cx = (x.clamp(0.0, width as f32 - 1.0)) as usize;
    let cy = (y.clamp(0.0, height as f32 - 1.0)) as usize;
    let left = env.substrate(Substrate::Glucose, cx.saturating_sub(1), cy);
    let right = env.substrate(Substrate::Glucose, (cx + 1).min(width - 1), cy);
    let up = env.substrate(Substrate::Glucose, cx, cy.saturating_sub(1));
    let down = env.substrate(Substrate::Glucose, cx, (cy + 1).min(height - 1));
    ((right - left) * 0.5, (down - up) * 0.5)
}

pub fn limiting_factor(env: &crate::physics::Environment) -> &'static str {
    let mut best = SUBSTRATES[0];
    let mut best_value = f32::INFINITY;
    for substrate in SUBSTRATES {
        let value = env.substrate_levels[&substrate];
        if value < best_value {
            best_value = value;
            best = substrate;
        }
    }
    match best {
        Substrate::Glucose => "Глюкоза",
        Substrate::Lactose => "Лактоза",
        Substrate::AminoAcids => "Аминокислоты",
        Substrate::Phosphate => "Фосфаты",
        Substrate::Sulfate => "Сульфаты",
        Substrate::TraceElements => "Микроэлементы",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Both operands are consts, so clippy flags this const assertion; the
    // ordering check is still the intended invariant here.
    #[test]
    #[allow(clippy::assertions_on_constants)]
    fn thresholds_are_ordered() {
        assert!(LEVEL_UP_UNICELLULAR < LEVEL_UP_MULTICELLULAR);
    }

    #[test]
    fn colonies_have_centroids_inside_the_dish() {
        use crate::types::{Fidelity, SpeciesSeed};
        use crate::{World, WorldConfig};
        let mut world = World::new(WorldConfig {
            seed: 5,
            grid_width: 16,
            grid_height: 16,
            fidelity: Fidelity::Fast,
            initial_species: vec![SpeciesSeed {
                name: "A".into(),
                color: [100, 100, 100],
                traits: [0.5; 5],
                count: 40,
            }],
        });
        super::sync(&mut world, 0.05).unwrap();
        assert!(!world.colonies.is_empty());
        for c in &world.colonies {
            assert!(c.x >= 0.0 && c.x <= 16.0);
            assert!(c.y >= 0.0 && c.y <= 16.0);
            assert!(!c.members.is_empty());
        }
    }

    #[test]
    fn limiting_factor_uses_lowest_normalized_substrate() {
        let mut env = crate::physics::Environment::new(4, 4);
        env.set_param(crate::types::Param::Temperature, 37.0).unwrap();
        env.set_substrate(crate::types::Substrate::Glucose, 0.05).unwrap();
        assert_eq!(limiting_factor(&env), "Глюкоза");
    }
}
