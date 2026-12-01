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

/// One direct-method Gillespie step for a reaction network with multiple species.
/// `stoich[i][j]` is the change in species j caused by reaction i.
pub fn gillespie_network<R: Rng>(
    counts: &[u32],
    stoich: &[Vec<i32>],
    intensities: &[f32],
    rng: &mut R,
    dt: f32,
) -> Vec<u32> {
    let mut result = counts.to_vec();
    let total: f32 = intensities.iter().sum();
    if total <= 0.0 || stoich.is_empty() || counts.is_empty() {
        return result;
    }
    let r1: f32 = rng.gen::<f32>().max(1e-9);
    let tau = -r1.ln() / total;
    if tau > dt {
        return result;
    }
    let r2: f32 = rng.gen::<f32>() * total;
    let mut cumulative = 0.0;
    for (i, intensity) in intensities.iter().enumerate() {
        cumulative += intensity;
        if r2 <= cumulative {
            if let Some(change) = stoich.get(i) {
                for (index, delta) in change.iter().enumerate() {
                    if let Some(count) = result.get_mut(index) {
                        let next = *count as i64 + *delta as i64;
                        *count = next.max(0) as u32;
                    }
                }
            }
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

    #[test]
    fn gillespie_network_uses_stoichiometry() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(11);
        let counts = vec![8, 4];
        let stoich = vec![vec![-1, 1], vec![1, -1]];
        let intensities = vec![1.0, 0.0];
        let out = gillespie_network(&counts, &stoich, &intensities, &mut rng, 10.0);
        assert_eq!(out[0], 7);
        assert_eq!(out[1], 5);
    }
}
