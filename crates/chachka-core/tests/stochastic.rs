use chachka_core::stochastic::gillespie_step;
use rand::SeedableRng;

#[test]
fn single_reaction_consumes_one_molecule() {
    let mut rng = rand::rngs::StdRng::seed_from_u64(5);
    let counts = vec![10];
    let stoich = vec![-1];
    let propensities = vec![1.0];
    let out = gillespie_step(&counts, &stoich, &propensities, &mut rng, 10.0);
    assert_eq!(out[0], 9);
}
