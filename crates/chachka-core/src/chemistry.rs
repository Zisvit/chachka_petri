use crate::types::ChachkaError;

const R: f32 = 8.314;

/// Monod growth rate: mu = mu_max * S / (Ks + S).
pub fn monod(substrate: f32, mu_max: f32, ks: f32) -> f32 {
    if substrate <= 0.0 {
        return 0.0;
    }
    mu_max * substrate / (ks + substrate)
}

/// Arrhenius rate constant: k = A * exp(-Ea / (R*T)), T in Kelvin.
pub fn arrhenius(temp_celsius: f32, a: f32, ea_j_per_mol: f32) -> f32 {
    let t = temp_celsius + 273.15;
    if t <= 0.0 {
        return 0.0;
    }
    a * (-ea_j_per_mol / (R * t)).exp()
}

/// Michaelis-Menten enzyme rate: v = Vmax * S / (Km + S).
pub fn michaelis_menten(substrate: f32, vmax: f32, km: f32) -> f32 {
    if substrate <= 0.0 {
        return 0.0;
    }
    vmax * substrate / (km + substrate)
}

/// Gaussian pH activity profile around the enzyme optimum.
pub fn ph_profile(ph: f32, optimum: f32, width: f32) -> f32 {
    (-((ph - optimum) / width).powi(2)).exp()
}

/// One explicit diffusion step with zero-flux (Neumann) boundaries.
pub fn diffuse(
    field: &[f32],
    width: usize,
    height: usize,
    d: f32,
    dt: f32,
) -> Result<Vec<f32>, ChachkaError> {
    let cfl = d * dt;
    if cfl > 0.25 {
        return Err(ChachkaError::InvalidParam("d*dt", 0.0, 0.25, cfl));
    }
    let mut out = vec![0.0; field.len()];
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            let c = field[i];
            let left = if x > 0 { field[i - 1] } else { c };
            let right = if x + 1 < width { field[i + 1] } else { c };
            let up = if y > 0 { field[i - width] } else { c };
            let down = if y + 1 < height { field[i + width] } else { c };
            out[i] = c + d * dt * (left + right + up + down - 4.0 * c);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monod_saturates() {
        assert_eq!(monod(0.0, 1.0, 0.1), 0.0);
        let v = monod(1.0, 1.0, 0.1);
        assert!(v > 0.8 && v < 1.0, "monod = {}", v);
    }

    #[test]
    fn arrhenius_is_bounded_by_prefactor() {
        let k = arrhenius(37.0, 1e10, 50_000.0);
        assert!(k.is_finite() && k > 0.0 && k < 1e10, "k = {}", k);
    }

    #[test]
    fn diffusion_conserves_mass() {
        let field = vec![0.0, 1.0, 0.0, 1.0, 2.0, 1.0, 0.0, 1.0, 0.0];
        let out = diffuse(&field, 3, 3, 0.1, 1.0).unwrap();
        let before: f32 = field.iter().sum();
        let after: f32 = out.iter().sum();
        assert!((before - after).abs() < 1e-4, "{} vs {}", before, after);
    }

    #[test]
    fn diffusion_rejects_cfl_violation() {
        let field = vec![1.0; 16];
        assert!(diffuse(&field, 4, 4, 1.0, 1.0).is_err());
    }
}
