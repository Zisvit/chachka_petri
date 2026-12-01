use crate::life;
use crate::types::{ChachkaError, StepEvent, Substrate};
use crate::world::World;

const MUTATION_RATE: f32 = 0.02;

pub fn step_world(world: &mut World, dt: f32) -> Result<Vec<StepEvent>, ChachkaError> {
    if world.paused {
        return Ok(Vec::new());
    }

    if !dt.is_finite() || dt <= 0.0 || dt > 1.0 {
        return Err(ChachkaError::InvalidParam("dt", 0.0, 1.0, dt));
    }

    world.events.clear();

    world.env.step(dt)?;
    let temp = world.env.temperature();
    let ph = world.env.ph();
    let toxin = world.env.toxin();
    let width = world.config.grid_width;
    let height = world.config.grid_height;

    let mut newborns = Vec::new();
    let mut next_id = world.next_org_id;

    for o in world.organisms.iter_mut() {
        let x = (o.x.clamp(0.0, width as f32 - 1.0)) as usize;
        let y = (o.y.clamp(0.0, height as f32 - 1.0)) as usize;
        let food = world.env.substrate(Substrate::Glucose, x, y);
        o.uptake(food, temp, ph, dt);
        let consumed = food.min(0.05 * o.mass * dt);
        world
            .env
            .add_substrate(Substrate::Glucose, x, y, -consumed)?;
        world
            .env
            .add_substrate(Substrate::AminoAcids, x, y, consumed * 0.2)?;

        let motility = o.genome.traits[2];
        o.x = (o.x + (motility - 0.5) * dt * 2.0).clamp(0.0, width as f32 - 1.0);
        o.y = (o.y + (motility - 0.5) * dt * 2.0).clamp(0.0, height as f32 - 1.0);

        if !o.maintain(dt, toxin) {
            world.events.push(StepEvent::Death(o.id));
        } else if let Some(mut child) = o.try_divide(next_id) {
            child.genome = child.genome.mutate(&mut world.rng, MUTATION_RATE);
            world.events.push(StepEvent::Birth(child.id));
            world.generations += 1;
            newborns.push(child);
            next_id += 1;
        }
    }

    world.organisms.retain(|o| o.alive);
    world.organisms.extend(newborns);
    world.next_org_id = next_id;

    crate::ecology::interact(world)?;
    crate::speciation::update(world);

    if world.auto_level {
        if let Some(threshold) = crate::life::level_up_threshold(world.level) {
            let complexity = world.complexity();
            if complexity >= threshold && complexity >= world.level_hold_until {
                if let Some(next_level) = world.level.next() {
                    world.level = next_level;
                    world.level_hold_until = complexity + 2.0;
                    world.events.push(StepEvent::LevelChanged(next_level));
                }
            }
        }
    }
    life::sync(world, dt)?;

    world.time += dt as f64;
    let events = world.events.clone();
    if !events.iter().any(|e| matches!(e, StepEvent::Error(_))) {
        Ok(events)
    } else {
        Err(ChachkaError::Instability(world.time as u64))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Fidelity, SpeciesSeed};
    use crate::{World, WorldConfig};

    fn world() -> World {
        World::new(WorldConfig {
            seed: 3,
            grid_width: 8,
            grid_height: 8,
            fidelity: Fidelity::Fast,
            initial_species: vec![SpeciesSeed {
                name: "test".into(),
                color: [100, 100, 100],
                traits: [0.5; 5],
                count: 4,
            }],
        })
    }

    #[test]
    fn rejects_invalid_dt() {
        let mut w = world();
        assert!(matches!(
            w.step(f32::NAN),
            Err(ChachkaError::InvalidParam("dt", 0.0, 1.0, _))
        ));
        assert!(matches!(
            w.step(0.0),
            Err(ChachkaError::InvalidParam("dt", 0.0, 1.0, _))
        ));
        assert!(matches!(
            w.step(-1.0),
            Err(ChachkaError::InvalidParam("dt", 0.0, 1.0, _))
        ));
        assert!(matches!(
            w.step(2.0),
            Err(ChachkaError::InvalidParam("dt", 0.0, 1.0, _))
        ));
    }

    #[test]
    fn accepts_valid_dt() {
        let mut w = world();
        assert!(w.step(0.05).is_ok());
    }

    #[test]
    fn auto_level_up_respects_disabled_flag() {
        let mut w = world();
        w.auto_level = false;
        w.level_hold_until = 0.0;
        for _ in 0..400 {
            w.step(0.05).unwrap();
        }
        assert_eq!(w.level, crate::types::LifeLevel::Molecular);
    }
}
