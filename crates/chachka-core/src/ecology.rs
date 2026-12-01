use crate::types::{ChachkaError, Substrate};
use crate::world::World;

/// Returns the amino-acid cross-feeding boost, capped at 0.1.
pub fn cross_feeding_boost(amino: f32) -> f32 {
    if !amino.is_finite() || amino <= 0.0 {
        return 0.0;
    }
    (amino * 0.04).min(0.1)
}

/// Competition is implicit: organisms deplete the shared glucose field in the engine.
/// Here we add cross-feeding: a fraction of consumed substrate becomes amino acids.
pub fn interact(world: &mut World) -> Result<(), ChachkaError> {
    let width = world.config.grid_width;
    let height = world.config.grid_height;
    for o in &world.organisms {
        let x = (o.x.clamp(0.0, width as f32 - 1.0)) as usize;
        let y = (o.y.clamp(0.0, height as f32 - 1.0)) as usize;
        let waste = 0.001 * o.mass;
        world
            .env
            .add_substrate(Substrate::AminoAcids, x, y, waste)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amino_acid_boost_is_capped() {
        assert_eq!(cross_feeding_boost(2.0), 0.08);
        assert_eq!(cross_feeding_boost(100.0), 0.1);
    }
}
