use crate::chemistry::{arrhenius, michaelis_menten, monod, ph_profile};
use crate::genetics::Genome;
use crate::types::{OrganismId, SpeciesId};

#[derive(Debug, Clone)]
pub struct Organism {
    pub id: OrganismId,
    pub species_id: SpeciesId,
    pub genome: Genome,
    pub mass: f32,
    pub energy: f32,
    pub age: f32,
    pub x: f32,
    pub y: f32,
    pub alive: bool,
}

impl Organism {
    pub fn new(id: OrganismId, species_id: SpeciesId, genome: Genome, x: f32, y: f32) -> Self {
        Self {
            id,
            species_id,
            genome,
            mass: 0.2,
            energy: 0.5,
            age: 0.0,
            x,
            y,
            alive: true,
        }
    }

    pub fn uptake(&mut self, substrate: f32, temp: f32, ph: f32, dt: f32) {
        let affinity = self.genome.traits[3];
        let mu = monod(substrate, 0.8 + affinity * 0.7, 0.1);
        let gene = self.genome.genes[0];
        let temp_factor = arrhenius(temp, 1.0, gene.ea) / arrhenius(37.0, 1.0, gene.ea);
        let ph_factor = ph_profile(ph, 7.0, 1.5);
        let flux = michaelis_menten(substrate, gene.vmax, gene.km) * mu * temp_factor * ph_factor;
        let gained = (flux * dt).min(2.0);
        self.mass += gained * 0.5;
        self.energy += gained * 0.5;
    }

    pub fn maintain(&mut self, dt: f32, toxin: f32) -> bool {
        self.age += dt;
        self.energy -= dt * 0.05 * (1.0 + toxin * 0.1);
        self.mass -= dt * 0.01;
        self.alive = self.energy > 0.0 && self.mass > 0.05 && self.age < 200.0;
        self.alive
    }

    pub fn try_divide(&mut self, child_id: OrganismId) -> Option<Organism> {
        if !self.alive || self.mass < 1.0 || self.energy < 0.2 {
            return None;
        }
        self.mass = 0.5;
        self.energy = 0.25;
        let child = Organism::new(
            child_id,
            self.species_id,
            self.genome.clone(),
            self.x,
            self.y,
        );
        Some(child)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genetics::Genome;

    #[test]
    fn organism_grows_and_divides_with_food() {
        let mut o = Organism::new(1, 1, Genome::from_traits([0.5; 5]), 4.0, 4.0);
        for _ in 0..100 {
            o.uptake(1.0, 37.0, 7.2, 0.1);
            o.maintain(0.1, 0.0);
        }
        assert!(o.mass > 0.2, "mass = {}", o.mass);
        let child = o.try_divide(2);
        assert!(child.is_some());
    }

    #[test]
    fn organism_dies_without_food() {
        let mut o = Organism::new(1, 1, Genome::from_traits([0.5; 5]), 4.0, 4.0);
        let mut alive = true;
        for _ in 0..400 {
            o.uptake(0.0, 37.0, 7.2, 0.1);
            alive = o.maintain(0.1, 0.0);
            if !alive {
                break;
            }
        }
        assert!(!alive);
    }

    #[test]
    fn dead_organisms_do_not_divide() {
        let mut o = Organism::new(1, 1, Genome::from_traits([0.5; 5]), 4.0, 4.0);
        o.mass = 2.0;
        o.energy = 1.0;
        o.alive = false;
        assert!(o.try_divide(2).is_none());
    }
}
