use crate::chemistry::diffuse;
use crate::types::{ChachkaError, Param, Substrate};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Field {
    pub width: usize,
    pub height: usize,
    pub data: Vec<f32>,
}

impl Field {
    pub fn new(width: usize, height: usize, value: f32) -> Self {
        Self {
            width,
            height,
            data: vec![value; width * height],
        }
    }

    pub fn get(&self, x: usize, y: usize) -> f32 {
        self.data[y * self.width + x]
    }

    pub fn set(&mut self, x: usize, y: usize, value: f32) {
        let i = y * self.width + x;
        self.data[i] = value;
    }

    pub fn diffuse(&self, d: f32, dt: f32) -> Result<Self, ChachkaError> {
        Ok(Self {
            width: self.width,
            height: self.height,
            data: diffuse(&self.data, self.width, self.height, d, dt)?,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Environment {
    pub params: HashMap<Param, f32>,
    pub substrate_levels: HashMap<Substrate, f32>,
    pub temperature_field: Field,
    pub substrate_fields: HashMap<Substrate, Field>,
}

impl Environment {
    pub fn new(width: usize, height: usize) -> Self {
        let params = [
            Param::Temperature,
            Param::Ph,
            Param::Oxygen,
            Param::Moisture,
            Param::Salinity,
            Param::Uv,
            Param::Light,
            Param::Viscosity,
            Param::Agar,
            Param::Toxin,
        ]
        .into_iter()
        .map(|p| (p, p.default_value()))
        .collect();

        let substrate_levels: HashMap<Substrate, f32> = [
            (Substrate::Glucose, 1.0),
            (Substrate::Lactose, 0.2),
            (Substrate::AminoAcids, 0.3),
            (Substrate::Phosphate, 0.5),
            (Substrate::Sulfate, 0.2),
            (Substrate::TraceElements, 0.1),
        ]
        .into_iter()
        .collect();

        let substrate_fields = substrate_levels
            .iter()
            .map(|(s, v)| (*s, Field::new(width, height, *v)))
            .collect();

        Self {
            params,
            substrate_levels,
            temperature_field: Field::new(width, height, 37.0),
            substrate_fields,
        }
    }

    pub fn temperature(&self) -> f32 {
        self.params[&Param::Temperature]
    }
    pub fn ph(&self) -> f32 {
        self.params[&Param::Ph]
    }
    pub fn toxin(&self) -> f32 {
        self.params[&Param::Toxin]
    }

    pub fn substrate(&self, s: Substrate, x: usize, y: usize) -> f32 {
        self.substrate_fields[&s].get(x, y)
    }

    pub fn add_substrate(
        &mut self,
        s: Substrate,
        x: usize,
        y: usize,
        amount: f32,
    ) -> Result<(), ChachkaError> {
        if !amount.is_finite() {
            return Err(ChachkaError::InvalidParam(
                "amount",
                f32::NEG_INFINITY,
                f32::INFINITY,
                amount,
            ));
        }
        let max_x = self.temperature_field.width.saturating_sub(1) as f32;
        if x as f32 > max_x {
            return Err(ChachkaError::InvalidParam("x", 0.0, max_x, x as f32));
        }
        let max_y = self.temperature_field.height.saturating_sub(1) as f32;
        if y as f32 > max_y {
            return Err(ChachkaError::InvalidParam("y", 0.0, max_y, y as f32));
        }
        let field = self.substrate_fields.get_mut(&s).unwrap();
        let next = (field.get(x, y) + amount).clamp(0.0, 10.0);
        field.set(x, y, next);
        Ok(())
    }

    pub fn set_param(&mut self, p: Param, value: f32) -> Result<(), ChachkaError> {
        let (lo, hi) = p.range();
        if !value.is_finite() || value < lo || value > hi {
            return Err(ChachkaError::InvalidParam("parameter", lo, hi, value));
        }
        self.params.insert(p, value);
        if p == Param::Temperature {
            self.temperature_field = Field::new(
                self.temperature_field.width,
                self.temperature_field.height,
                value,
            );
        }
        Ok(())
    }

    pub fn set_substrate(&mut self, s: Substrate, value: f32) -> Result<(), ChachkaError> {
        if !value.is_finite() || !(0.0..=10.0).contains(&value) {
            return Err(ChachkaError::InvalidParam("substrate", 0.0, 10.0, value));
        }
        self.substrate_levels.insert(s, value);
        self.substrate_fields.insert(
            s,
            Field::new(
                self.temperature_field.width,
                self.temperature_field.height,
                value,
            ),
        );
        Ok(())
    }

    pub fn step(&mut self, dt: f32) -> Result<(), ChachkaError> {
        self.temperature_field = self.temperature_field.diffuse(0.02, dt)?;
        for field in self.substrate_fields.values_mut() {
            *field = field.diffuse(0.05, dt)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn environment_starts_with_valid_defaults() {
        let env = Environment::new(8, 8);
        assert_eq!(env.temperature(), 37.0);
        assert_eq!(env.ph(), 7.2);
        assert!(env.substrate(Substrate::Glucose, 3, 3) > 0.0);
    }

    #[test]
    fn set_param_clamps_to_range() {
        let mut env = Environment::new(4, 4);
        assert!(env.set_param(Param::Temperature, 500.0).is_err());
        env.set_param(Param::Temperature, 50.0).unwrap();
        assert_eq!(env.temperature(), 50.0);
    }

    #[test]
    fn diffusion_keeps_fields_finite() {
        let mut env = Environment::new(8, 8);
        for _ in 0..10 {
            env.step(0.05).unwrap();
        }
        for v in &env.temperature_field.data {
            assert!(v.is_finite());
        }
    }

    #[test]
    fn add_substrate_rejects_invalid_amounts_and_coordinates() {
        let mut env = Environment::new(4, 4);
        assert!(env
            .add_substrate(Substrate::Glucose, 1, 1, f32::NAN)
            .is_err());
        assert!(env
            .add_substrate(Substrate::Glucose, 1, 1, f32::INFINITY)
            .is_err());
        assert!(env.add_substrate(Substrate::Glucose, 4, 1, 1.0).is_err());
        assert!(env.add_substrate(Substrate::Glucose, 1, 4, 1.0).is_err());
        assert!(env.add_substrate(Substrate::Glucose, 1, 1, 1.0).is_ok());
    }
}
