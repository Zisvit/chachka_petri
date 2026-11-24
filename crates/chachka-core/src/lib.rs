#![forbid(unsafe_code)]

pub mod types;
pub mod chemistry;
pub mod physics;
pub mod genetics;
pub mod organism;
pub mod world;
pub mod engine;
pub mod ecology;
pub mod speciation;
pub mod stochastic;
pub mod life;
pub use types::*;
pub use world::{World, WorldConfig};
