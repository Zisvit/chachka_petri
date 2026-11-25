#![forbid(unsafe_code)]

pub mod chemistry;
pub mod ecology;
pub mod engine;
pub mod genetics;
pub mod life;
pub mod organism;
pub mod physics;
pub mod speciation;
pub mod stochastic;
pub mod types;
pub mod world;
pub use types::*;
pub use world::{World, WorldConfig};
