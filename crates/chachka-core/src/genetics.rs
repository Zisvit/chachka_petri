use rand::Rng;

#[derive(Debug, Clone, Copy)]
pub struct Gene {
    pub km: f32,
    pub vmax: f32,
    pub ea: f32,
}

#[derive(Debug, Clone)]
pub struct Genome {
    pub genes: Vec<Gene>,
    pub traits: [f32; 5],
}

impl Genome {
    pub fn from_traits(traits: [f32; 5]) -> Self {
        let genes = traits
            .iter()
            .map(|t| Gene {
                km: 0.1 + t * 0.5,
                vmax: 0.5 + t * 2.0,
                ea: 30_000.0 + t * 20_000.0,
            })
            .collect();
        Self { genes, traits }
    }

    pub fn mutate<R: Rng>(&self, rng: &mut R, strength: f32) -> Self {
        let strength = if strength.is_finite() && strength >= 0.0 {
            strength
        } else {
            0.0
        };
        let mut traits = self.traits;
        for t in traits.iter_mut() {
            *t = (*t + rng.gen_range(-strength..=strength)).clamp(0.0, 1.0);
        }
        Self::from_traits(traits)
    }

    pub fn distance(&self, other: &Self) -> f32 {
        self.traits
            .iter()
            .zip(other.traits.iter())
            .map(|(a, b)| (a - b).powi(2))
            .sum::<f32>()
            .sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn mutation_is_deterministic_for_a_seed() {
        let g = Genome::from_traits([0.5; 5]);
        let mut a = rand::rngs::StdRng::seed_from_u64(42);
        let mut b = rand::rngs::StdRng::seed_from_u64(42);
        let ma = g.mutate(&mut a, 0.1);
        let mb = g.mutate(&mut b, 0.1);
        assert_eq!(ma.traits, mb.traits);
        assert!(ma.traits.iter().all(|t| *t >= 0.0 && *t <= 1.0));
    }

    #[test]
    fn distance_is_zero_for_identical_genomes() {
        let g = Genome::from_traits([0.2, 0.3, 0.4, 0.5, 0.6]);
        assert_eq!(g.distance(&g.clone()), 0.0);
    }

    #[test]
    fn mutation_ignores_invalid_strength() {
        let g = Genome::from_traits([0.5; 5]);
        let mut zero = rand::rngs::StdRng::seed_from_u64(42);
        let expected = g.mutate(&mut zero, 0.0);

        let mut negative = rand::rngs::StdRng::seed_from_u64(42);
        let with_negative = g.mutate(&mut negative, -0.1);
        assert_eq!(with_negative.traits, expected.traits);

        let mut nan = rand::rngs::StdRng::seed_from_u64(42);
        let with_nan = g.mutate(&mut nan, f32::NAN);
        assert_eq!(with_nan.traits, expected.traits);
    }
}
