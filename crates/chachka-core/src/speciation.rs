use crate::genetics::Genome;
use crate::types::{Species, SpeciesId, StepEvent};
use crate::world::World;
use rand::Rng;
use std::collections::HashMap;

const DIVERGENCE_THRESHOLD: f32 = 0.25;

/// One pass over organisms collects per-species counts and trait sums;
/// species are then processed in their stored order so RNG use and
/// species ids stay deterministic. O(N + S) per tick.
pub fn update(world: &mut World) {
    let mut stats: HashMap<SpeciesId, (usize, [f32; 5])> = HashMap::new();
    for o in &world.organisms {
        let entry = stats.entry(o.species_id).or_insert((0, [0.0; 5]));
        entry.0 += 1;
        for i in 0..5 {
            entry.1[i] += o.genome.traits[i];
        }
    }

    let snapshot: Vec<(SpeciesId, [f32; 5])> =
        world.species.iter().map(|s| (s.id, s.traits)).collect();

    for (species_id, ancestor_traits) in snapshot {
        let (count, sum) = match stats.get(&species_id) {
            Some(value) => *value,
            None => {
                set_population(world, species_id, 0);
                continue;
            }
        };
        if count == 0 {
            set_population(world, species_id, 0);
            continue;
        }

        let mut mean = [0.0_f32; 5];
        for i in 0..5 {
            mean[i] = sum[i] / count as f32;
        }
        let drifted = Genome::from_traits(mean).distance(&Genome::from_traits(ancestor_traits));

        if count >= 8 && drifted >= DIVERGENCE_THRESHOLD {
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
                population: count,
            });
            for o in world
                .organisms
                .iter_mut()
                .filter(|o| o.species_id == species_id)
            {
                o.species_id = new_id;
            }
            set_population(world, species_id, 0);
            world.events.push(StepEvent::NewSpecies(new_id));
        } else {
            set_population(world, species_id, count);
        }
    }
}

pub fn split_subpopulation(members: &[crate::types::OrganismId]) -> Vec<crate::types::OrganismId> {
    members.iter().copied().step_by(2).collect()
}

fn set_population(world: &mut World, id: SpeciesId, count: usize) {
    if let Some(species) = world.species.iter_mut().find(|s| s.id == id) {
        species.population = count;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_members_are_deterministic_and_nonempty() {
        let members = vec![1, 2, 3, 4, 5, 6, 7, 8];
        let split = split_subpopulation(&members);
        assert_eq!(split.len(), 4);
        assert_eq!(split, vec![1, 3, 5, 7]);
    }
}
