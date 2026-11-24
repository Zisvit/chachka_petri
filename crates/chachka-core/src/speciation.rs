use crate::genetics::Genome;
use crate::types::{Species, StepEvent};
use crate::world::World;
use rand::Rng;

/// Reproduction clones the parent genome, so observable drift comes from
/// mutagenesis and selection; 0.15 is the level a strongly diverging
/// population actually reaches within a run.
const DIVERGENCE_THRESHOLD: f32 = 0.15;

/// When a population's mean genome drifts far enough from the ancestor,
/// it is split into a new species. This makes the species counter grow
/// without player intervention.
pub fn update(world: &mut World) {
    let species_snapshot = world.species.clone();
    for species in &species_snapshot {
        let mut population = 0usize;
        let mut mean = [0.0_f32; 5];
        for o in &world.organisms {
            if o.species_id == species.id {
                population += 1;
                for (m, t) in mean.iter_mut().zip(o.genome.traits.iter()) {
                    *m += *t;
                }
            }
        }
        if population > 0 {
            for v in mean.iter_mut() {
                *v /= population as f32;
            }
        }

        let ancestor = Genome::from_traits(species.traits);
        let drifted = Genome::from_traits(mean).distance(&ancestor);

        if drifted >= DIVERGENCE_THRESHOLD && population >= 8 {
            let new_id = world.next_species_id;
            world.next_species_id += 1;
            world.species.push(Species {
                id: new_id,
                name: format!("mutant-{}", new_id),
                color: [
                    (world.rng.gen::<f32>() * 255.0) as u8,
                    (world.rng.gen::<f32>() * 255.0) as u8,
                    (world.rng.gen::<f32>() * 255.0) as u8,
                ],
                traits: mean,
                origin_time: world.time,
                population,
            });
            for o in world.organisms.iter_mut().filter(|o| o.species_id == species.id) {
                o.species_id = new_id;
            }
            if let Some(old) = world.species.iter_mut().find(|s| s.id == species.id) {
                old.population = 0;
            }
            world.events.push(StepEvent::NewSpecies(new_id));
        } else if let Some(entry) = world.species.iter_mut().find(|s| s.id == species.id) {
            entry.population = population;
        }
    }
}
