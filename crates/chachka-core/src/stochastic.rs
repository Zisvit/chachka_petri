use rand::Rng;

/// One direct-method Gillespie step. `stoich` is a flat vector where
/// `stoich[i]` is the change in species 0 caused by reaction i.
/// Only the single-species case is needed for metabolite pools in a cell.
pub fn gillespie_step<R: Rng>(
    counts: &[u32],
    stoich: &[i32],
    propensities: &[f32],
    rng: &mut R,
    dt: f32,
) -> Vec<u32> {
    let mut result = counts.to_vec();
    let total: f32 = propensities.iter().sum();
    if total <= 0.0 {
        return result;
    }
    let r1: f32 = rng.gen::<f32>().max(1e-9);
    let tau = -r1.ln() / total;
    if tau > dt {
        return result;
    }
    let r2: f32 = rng.gen::<f32>() * total;
    let mut cumulative = 0.0;
    for (i, a) in propensities.iter().enumerate() {
        cumulative += a;
        if r2 <= cumulative {
            let index = 0usize;
            let change = stoich.get(i).copied().unwrap_or(0);
            let current = result[index] as i64 + change as i64;
            result[index] = current.max(0) as u32;
            break;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn zero_propensity_is_noop() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(1);
        let counts = vec![5];
        let out = gillespie_step(&counts, &[-1], &[0.0], &mut rng, 100.0);
        assert_eq!(out, counts);
    }
}
