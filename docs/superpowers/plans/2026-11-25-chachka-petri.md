# chachka_petri Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a native Rust petri-dish ecosystem simulator with a physically/chemically/biologically grounded core, a graphical desktop app with two switchable layouts, and a terminal frontend sharing the same engine.

**Architecture:** A `chachka-core` library owns all state and exposes `apply(Command)` / `step(dt)` / `view()`; `chachka-desktop` (egui/eframe) and `chachka-term` (ratatui) are thin frontends. All randomness is seeded, so experiments are deterministic and replayable.

**Tech Stack:** Rust 1.85+, Cargo workspace, rand 0.8, thiserror 1, eframe/egui 0.29, egui_plot 0.29, serde 1, ratatui 0.29, crossterm 0.28, criterion 0.5.

---

## File structure map

```
/home/deb/Projects/chachka_petri/
├── Cargo.toml                              # workspace
├── .gitignore                              # already committed
├── crates/chachka-core/
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs
│   │   ├── types.rs          # ids, enums, Command, WorldView, errors
│   │   ├── chemistry.rs      # Monod, Arrhenius, Michaelis-Menten, diffusion
│   │   ├── physics.rs        # Field, Environment, parameter validation
│   │   ├── genetics.rs       # Gene, Genome, mutation, distance
│   │   ├── organism.rs       # agent metabolism/growth/division/death
│   │   ├── world.rs          # World, WorldConfig, commands, view, snapshot
│   │   ├── engine.rs         # step_world
│   │   ├── ecology.rs        # competition, cross-feeding
│   │   ├── speciation.rs     # genetic divergence -> new species
│   │   └── stochastic.rs     # Gillespie
│   ├── tests/determinism.rs
│   └── benches/step.rs
├── crates/chachka-desktop/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs
│       ├── app.rs
│       ├── ui/panels.rs
│       └── ui/petri.rs
└── crates/chachka-term/
    ├── Cargo.toml
    └── src/
        ├── main.rs
        └── app.rs
```

---

### Task 1: Workspace scaffolding

**Files:**
- Create: `Cargo.toml`
- Create: `crates/chachka-core/Cargo.toml`
- Create: `crates/chachka-core/src/lib.rs`
- Create: `crates/chachka-desktop/Cargo.toml`
- Create: `crates/chachka-desktop/src/main.rs`
- Create: `crates/chachka-term/Cargo.toml`
- Create: `crates/chachka-term/src/main.rs`

- [ ] **Step 1: Create root workspace manifest**

```toml
[workspace]
members = ["crates/chachka-core", "crates/chachka-desktop", "crates/chachka-term"]
resolver = "2"

[workspace.package]
version = "0.1.0"
edition = "2021"
```

- [ ] **Step 2: Create core manifest**

```toml
[package]
name = "chachka-core"
version.workspace = true
edition.workspace = true

[dependencies]
rand = "0.8"
thiserror = "1"

[dev-dependencies]
criterion = "0.5"
```

- [ ] **Step 3: Create core lib with safety lint**

```rust
#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    #[test]
    fn core_compiles() {
        assert_eq!(2 + 2, 4);
    }
}
```

- [ ] **Step 4: Create desktop manifest and minimal window**

`crates/chachka-desktop/Cargo.toml`:
```toml
[package]
name = "chachka-desktop"
version.workspace = true
edition.workspace = true

[dependencies]
chachka-core = { path = "../chachka-core" }
eframe = "0.29"
egui = "0.29"
egui_plot = "0.29"
serde = { version = "1", features = ["derive"] }
```

`crates/chachka-desktop/src/main.rs`:
```rust
mod app;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "chachka_petri",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
```

`crates/chachka-desktop/src/app.rs` (placeholder replaced in Task 10):
```rust
pub struct App;

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("chachka_petri");
        });
    }
}
```

- [ ] **Step 5: Create terminal manifest and minimal app**

`crates/chachka-term/Cargo.toml`:
```toml
[package]
name = "chachka-term"
version.workspace = true
edition.workspace = true

[dependencies]
chachka-core = { path = "../chachka-core" }
ratatui = "0.29"
crossterm = "0.28"
```

`crates/chachka-term/src/main.rs`:
```rust
mod app;

fn main() -> std::io::Result<()> {
    app::run()
}
```

`crates/chachka-term/src/app.rs` (placeholder replaced in Task 15):
```rust
use crossterm::event::{self, Event, KeyCode};
use ratatui::{backend::CrosstermBackend, text::Line, Terminal};
use ratatui::widgets::{Block, Paragraph};
use std::io;

pub fn run() -> io::Result<()> {
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    loop {
        terminal.draw(|f| {
            let text = Line::from("chachka_petri terminal mode");
            f.render_widget(
                Paragraph::new(text).block(Block::bordered().title("chachka_petri")),
                f.area(),
            );
        })?;
        if let Event::Key(key) = event::read()? {
            if key.code == KeyCode::Char('q') {
                break;
            }
        }
    }
    Ok(())
}
```

- [ ] **Step 6: Verify build**

Run: `cd /home/deb/Projects/chachka_petri && cargo build --workspace`
Expected: compiles (crates downloaded on first build).

- [ ] **Step 7: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add Cargo.toml crates/
git commit -m "feat: scaffold Rust workspace with core, desktop and terminal crates"
```

---

### Task 2: Core types and error contract

**Files:**
- Create: `crates/chachka-core/src/types.rs`
- Modify: `crates/chachka-core/src/lib.rs` (add `pub mod types; pub use types::*;`)

- [ ] **Step 1: Write the failing test**

Append to `crates/chachka-core/src/types.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_params_are_within_range() {
        let params = [
            Param::Temperature, Param::Ph, Param::Oxygen, Param::Moisture,
            Param::Salinity, Param::Uv, Param::Light, Param::Viscosity,
            Param::Agar, Param::Toxin,
        ];
        for p in params {
            let (lo, hi) = p.range();
            let value = p.default_value();
            assert!(value >= lo && value <= hi, "default out of range: {:?}", p);
        }
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core default_params_are_within_range`
Expected: FAIL — cannot find `types` module.

- [ ] **Step 3: Implement types**

Full content of `crates/chachka-core/src/types.rs`:
```rust
use std::collections::HashMap;

pub type OrganismId = u64;
pub type SpeciesId = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Param {
    Temperature, Ph, Oxygen, Moisture, Salinity, Uv, Light, Viscosity, Agar, Toxin,
}

impl Param {
    pub fn range(self) -> (f32, f32) {
        match self {
            Param::Temperature => (0.0, 100.0),
            Param::Ph => (0.0, 14.0),
            Param::Oxygen => (0.0, 100.0),
            Param::Moisture => (0.0, 100.0),
            Param::Salinity => (0.0, 100.0),
            Param::Uv => (0.0, 100.0),
            Param::Light => (0.0, 100.0),
            Param::Viscosity => (0.0, 10.0),
            Param::Agar => (0.0, 10.0),
            Param::Toxin => (0.0, 100.0),
        }
    }

    pub fn default_value(self) -> f32 {
        match self {
            Param::Temperature => 37.0,
            Param::Ph => 7.2,
            Param::Oxygen => 80.0,
            Param::Moisture => 90.0,
            Param::Salinity => 5.0,
            Param::Uv => 0.0,
            Param::Light => 10.0,
            Param::Viscosity => 1.0,
            Param::Agar => 1.5,
            Param::Toxin => 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Substrate {
    Glucose, Lactose, AminoAcids, Phosphate, Sulfate, TraceElements,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trait {
    GrowthRate, StressResistance, Motility, SubstrateAffinity, ToxinResistance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fidelity { Fast, Full }

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: usize, pub y: usize, pub w: usize, pub h: usize,
}

#[derive(Debug, Clone)]
pub struct SpeciesSeed {
    pub name: String,
    pub color: [u8; 3],
    pub traits: [f32; 5],
    pub count: usize,
}

#[derive(Debug, Clone)]
pub struct Species {
    pub id: SpeciesId,
    pub name: String,
    pub color: [u8; 3],
    pub traits: [f32; 5],
    pub origin_time: f64,
    pub population: usize,
}

#[derive(Debug, Clone)]
pub struct OrganismView {
    pub id: OrganismId,
    pub species_id: SpeciesId,
    pub x: f32,
    pub y: f32,
    pub mass: f32,
    pub age: f32,
    pub energy: f32,
}

#[derive(Debug, Clone)]
pub enum StepEvent {
    Birth(OrganismId),
    Death(OrganismId),
    NewSpecies(SpeciesId),
    Warning(String),
    Error(String),
}

#[derive(Debug, Clone)]
pub enum Command {
    SetParam(Param, f32),
    SetSubstrate(Substrate, f32),
    AddSpecies(SpeciesSeed),
    InjectMutagen { strength: f32, region: Option<Rect> },
    Cross { a: OrganismId, b: OrganismId },
    SelectFor { trait: Trait, intensity: f32 },
    NameSpecies { id: SpeciesId, name: String },
    SetSpeed(f32),
    Pause,
    Resume,
    StepOnce,
    SetFidelity(Fidelity),
    Reset(u64),
    LoadSnapshot(WorldSnapshot),
}

#[derive(Debug, Clone)]
pub struct WorldSnapshot {
    pub seed: u64,
    pub time: f64,
    pub commands: Vec<Command>,
}

#[derive(Debug, thiserror::Error)]
pub enum ChachkaError {
    #[error("invalid parameter {0}: expected [{1}, {2}], got {3}")]
    InvalidParam(&'static str, f32, f32, f32),
    #[error("numeric instability at step {0}")]
    Instability(u64),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_params_are_within_range() {
        let params = [
            Param::Temperature, Param::Ph, Param::Oxygen, Param::Moisture,
            Param::Salinity, Param::Uv, Param::Light, Param::Viscosity,
            Param::Agar, Param::Toxin,
        ];
        for p in params {
            let (lo, hi) = p.range();
            let value = p.default_value();
            assert!(value >= lo && value <= hi, "default out of range: {:?}", p);
        }
    }
}
```

Modify `crates/chachka-core/src/lib.rs` to:
```rust
#![forbid(unsafe_code)]

pub mod types;
pub use types::*;
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core default_params_are_within_range`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/
git commit -m "feat(core): add shared types, commands and error contract"
```

---

### Task 3: Chemistry laws

**Files:**
- Create: `crates/chachka-core/src/chemistry.rs`
- Modify: `crates/chachka-core/src/lib.rs` (add module)

- [ ] **Step 1: Write failing tests**

Append to `crates/chachka-core/src/chemistry.rs`:
```rust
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
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core chemistry::tests`
Expected: FAIL — functions undefined.

- [ ] **Step 3: Implement chemistry**

Full content of `crates/chachka-core/src/chemistry.rs` (prepend to the test block above):
```rust
use crate::types::ChachkaError;

const R: f32 = 8.314;

/// Monod growth rate: mu = mu_max * S / (Ks + S).
pub fn monod(substrate: f32, mu_max: f32, ks: f32) -> f32 {
    if substrate <= 0.0 { return 0.0; }
    mu_max * substrate / (ks + substrate)
}

/// Arrhenius rate constant: k = A * exp(-Ea / (R*T)), T in Kelvin.
pub fn arrhenius(temp_celsius: f32, a: f32, ea_j_per_mol: f32) -> f32 {
    let t = temp_celsius + 273.15;
    if t <= 0.0 { return 0.0; }
    a * (-ea_j_per_mol / (R * t)).exp()
}

/// Michaelis-Menten enzyme rate: v = Vmax * S / (Km + S).
pub fn michaelis_menten(substrate: f32, vmax: f32, km: f32) -> f32 {
    if substrate <= 0.0 { return 0.0; }
    vmax * substrate / (km + substrate)
}

/// Gaussian pH activity profile around the enzyme optimum.
pub fn ph_profile(ph: f32, optimum: f32, width: f32) -> f32 {
    (-((ph - optimum) / width).powi(2)).exp()
}

/// One explicit diffusion step with zero-flux (Neumann) boundaries.
pub fn diffuse(
    field: &[f32], width: usize, height: usize, d: f32, dt: f32,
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
```

Modify `crates/chachka-core/src/lib.rs` to:
```rust
#![forbid(unsafe_code)]

pub mod types;
pub mod chemistry;
pub use types::*;
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core chemistry::tests`
Expected: 4 tests PASS.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/
git commit -m "feat(chemistry): add Monod, Arrhenius, Michaelis-Menten and diffusion"
```

---

### Task 4: Physical fields and environment

**Files:**
- Create: `crates/chachka-core/src/physics.rs`
- Modify: `crates/chachka-core/src/lib.rs`

- [ ] **Step 1: Write failing tests**

Append to `crates/chachka-core/src/physics.rs`:
```rust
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
        for _ in 0..10 { env.step(0.05).unwrap(); }
        for v in &env.temperature_field.data { assert!(v.is_finite()); }
    }
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core physics::tests`
Expected: FAIL — module missing.

- [ ] **Step 3: Implement physics**

Full content of `crates/chachka-core/src/physics.rs`:
```rust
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
        Self { width, height, data: vec![value; width * height] }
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
            Param::Temperature, Param::Ph, Param::Oxygen, Param::Moisture,
            Param::Salinity, Param::Uv, Param::Light, Param::Viscosity,
            Param::Agar, Param::Toxin,
        ]
        .into_iter()
        .map(|p| (p, p.default_value()))
        .collect();

        let substrate_levels = [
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

    pub fn temperature(&self) -> f32 { self.params[&Param::Temperature] }
    pub fn ph(&self) -> f32 { self.params[&Param::Ph] }
    pub fn toxin(&self) -> f32 { self.params[&Param::Toxin] }

    pub fn substrate(&self, s: Substrate, x: usize, y: usize) -> f32 {
        self.substrate_fields[&s].get(x, y)
    }

    pub fn add_substrate(&mut self, s: Substrate, x: usize, y: usize, amount: f32) {
        let field = self.substrate_fields.get_mut(&s).unwrap();
        let next = (field.get(x, y) + amount).clamp(0.0, 10.0);
        field.set(x, y, next);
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
        if !value.is_finite() || value < 0.0 || value > 10.0 {
            return Err(ChachkaError::InvalidParam("substrate", 0.0, 10.0, value));
        }
        self.substrate_levels.insert(s, value);
        self.substrate_fields.insert(
            s,
            Field::new(self.temperature_field.width, self.temperature_field.height, value),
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
```

Modify `crates/chachka-core/src/lib.rs` to:
```rust
#![forbid(unsafe_code)]

pub mod types;
pub mod chemistry;
pub mod physics;
pub use types::*;
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core physics::tests`
Expected: 3 tests PASS.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/
git commit -m "feat(physics): add environment fields, parameters and validation"
```

---

### Task 5: Genetics and organism agents

**Files:**
- Create: `crates/chachka-core/src/genetics.rs`
- Create: `crates/chachka-core/src/organism.rs`
- Modify: `crates/chachka-core/src/lib.rs`

- [ ] **Step 1: Write failing tests**

`crates/chachka-core/src/genetics.rs` test block:
```rust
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
}
```

`crates/chachka-core/src/organism.rs` test block:
```rust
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
            if !alive { break; }
        }
        assert!(!alive);
    }
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core genetics::tests organism::tests`
Expected: FAIL — modules missing.

- [ ] **Step 3: Implement genetics**

`crates/chachka-core/src/genetics.rs`:
```rust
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
```

- [ ] **Step 4: Implement organism**

`crates/chachka-core/src/organism.rs`:
```rust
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
    pub fn new(
        id: OrganismId, species_id: SpeciesId, genome: Genome, x: f32, y: f32,
    ) -> Self {
        Self { id, species_id, genome, mass: 0.2, energy: 0.5, age: 0.0, x, y, alive: true }
    }

    pub fn uptake(&mut self, substrate: f32, temp: f32, ph: f32, dt: f32) {
        let affinity = self.genome.traits[3];
        let mu = monod(substrate, 0.8 + affinity * 0.7, 0.1);
        let gene = self.genome.genes[0];
        let temp_factor = arrhenius(temp, 1.0, gene.ea) / arrhenius(37.0, 1.0, gene.ea);
        let ph_factor = ph_profile(ph, 7.0, 1.5);
        let flux = michaelis_menten(substrate, gene.vmax, gene.km)
            * mu
            * temp_factor
            * ph_factor;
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
        if self.mass < 1.0 || self.energy < 0.2 {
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
```

Modify `crates/chachka-core/src/lib.rs`:
```rust
#![forbid(unsafe_code)]

pub mod types;
pub mod chemistry;
pub mod physics;
pub mod genetics;
pub mod organism;
pub use types::*;
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core genetics::tests organism::tests`
Expected: 4 tests PASS.

- [ ] **Step 6: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/
git commit -m "feat(core): add genome mutation and organism metabolism agents"
```

---

### Task 6: World state, commands and engine loop

**Files:**
- Create: `crates/chachka-core/src/world.rs`
- Create: `crates/chachka-core/src/engine.rs`
- Modify: `crates/chachka-core/src/lib.rs`

- [ ] **Step 1: Write failing tests**

`crates/chachka-core/src/world.rs` test block:
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Param, SpeciesSeed, Trait};

    fn base_world(seed: u64) -> World {
        World::new(WorldConfig {
            seed,
            grid_width: 16,
            grid_height: 16,
            fidelity: Fidelity::Fast,
            initial_species: vec![SpeciesSeed {
                name: "B. subtilis".into(),
                color: [110, 220, 140],
                traits: [0.5; 5],
                count: 40,
            }],
        })
    }

    #[test]
    fn commands_change_environment() {
        let mut w = base_world(1);
        w.apply(Command::SetParam(Param::Temperature, 45.0)).unwrap();
        assert_eq!(w.view().temperature, 45.0);
    }

    #[test]
    fn same_seed_is_deterministic() {
        let mut a = base_world(7);
        let mut b = base_world(7);
        for _ in 0..200 { a.step(0.05).unwrap(); b.step(0.05).unwrap(); }
        assert_eq!(a.view().population, b.view().population);
        assert_eq!(a.view().time, b.view().time);
    }

    #[test]
    fn manual_selection_and_crossing_work() {
        let mut w = base_world(3);
        let ids: Vec<_> = w.organisms.iter().take(2).map(|o| o.id).collect();
        if ids.len() == 2 {
            w.apply(Command::Cross { a: ids[0], b: ids[1] }).unwrap();
            w.apply(Command::SelectFor { trait: Trait::GrowthRate, intensity: 0.1 }).unwrap();
            w.step(0.05).unwrap();
            assert!(w.view().population >= 40);
        }
    }
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core world::tests`
Expected: FAIL — World undefined.

- [ ] **Step 3: Implement world**

`crates/chachka-core/src/world.rs`:
```rust
use crate::genetics::Genome;
use crate::organism::Organism;
use crate::physics::Environment;
use crate::types::*;
use rand::rngs::StdRng;
use rand::SeedableRng;

pub struct WorldConfig {
    pub seed: u64,
    pub grid_width: usize,
    pub grid_height: usize,
    pub fidelity: Fidelity,
    pub initial_species: Vec<SpeciesSeed>,
}

pub struct World {
    pub config: WorldConfig,
    pub rng: StdRng,
    pub env: Environment,
    pub organisms: Vec<Organism>,
    pub species: Vec<Species>,
    pub next_org_id: OrganismId,
    pub next_species_id: SpeciesId,
    pub time: f64,
    pub speed: f32,
    pub paused: bool,
    pub fidelity: Fidelity,
    pub events: Vec<StepEvent>,
    pub journal: Vec<Command>,
}

pub struct WorldView<'a> {
    pub time: f64,
    pub temperature: f32,
    pub ph: f32,
    pub population: usize,
    pub species: &'a [Species],
    pub organisms: Vec<OrganismView>,
    pub substrate: &'a [f32],
    pub field_width: usize,
    pub field_height: usize,
    pub events: &'a [StepEvent],
}

impl World {
    pub fn new(config: WorldConfig) -> Self {
        let mut rng = StdRng::seed_from_u64(config.seed);
        let env = Environment::new(config.grid_width, config.grid_height);
        let mut world = Self {
            config: config.clone(),
            rng,
            env,
            organisms: Vec::new(),
            species: Vec::new(),
            next_org_id: 1,
            next_species_id: 1,
            time: 0.0,
            speed: 1.0,
            paused: false,
            fidelity: config.fidelity,
            events: Vec::new(),
            journal: Vec::new(),
        };
        for seed in &config.initial_species {
            world.add_species(seed.clone());
        }
        world
    }

    fn add_species(&mut self, seed: SpeciesSeed) {
        let id = self.next_species_id;
        self.next_species_id += 1;
        self.species.push(Species {
            id,
            name: seed.name,
            color: seed.color,
            traits: seed.traits,
            origin_time: self.time,
            population: 0,
        });
        for _ in 0..seed.count {
            let x = rand::Rng::gen_range(&mut self.rng, 1..self.config.grid_width - 1) as f32;
            let y = rand::Rng::gen_range(&mut self.rng, 1..self.config.grid_height - 1) as f32;
            let genome = Genome::from_traits(seed.traits);
            self.organisms.push(Organism::new(self.next_org_id, id, genome, x, y));
            self.next_org_id += 1;
        }
    }

    pub fn apply(&mut self, cmd: Command) -> Result<(), ChachkaError> {
        match &cmd {
            Command::SetParam(p, v) => self.env.set_param(*p, *v)?,
            Command::SetSubstrate(s, v) => self.env.set_substrate(*s, *v)?,
            Command::AddSpecies(seed) => self.add_species(seed.clone()),
            Command::InjectMutagen { strength, region } => {
                for o in &mut self.organisms {
                    let inside = region.map_or(true, |r| {
                        (o.x as usize) >= r.x && (o.x as usize) < r.x + r.w
                            && (o.y as usize) >= r.y && (o.y as usize) < r.y + r.h
                    });
                    if inside {
                        o.genome = o.genome.mutate(&mut self.rng, *strength);
                    }
                }
            }
            Command::Cross { a, b } => {
                let ga = self.organisms.iter().find(|o| o.id == *a).map(|o| o.genome.traits);
                let gb = self.organisms.iter().find(|o| o.id == *b).map(|o| o.genome.traits);
                if let (Some(ta), Some(tb)) = (ga, gb) {
                    let mut traits = [0.0; 5];
                    for i in 0..5 { traits[i] = (ta[i] + tb[i]) * 0.5; }
                    let species_id = self.organisms.iter().find(|o| o.id == *a).unwrap().species_id;
                    let child = Organism::new(
                        self.next_org_id,
                        species_id,
                        Genome::from_traits(traits),
                        8.0,
                        8.0,
                    );
                    self.next_org_id += 1;
                    self.organisms.push(child);
                }
            }
            Command::SelectFor { trait, intensity } => {
                let idx = match trait {
                    Trait::GrowthRate => 0,
                    Trait::StressResistance => 1,
                    Trait::Motility => 2,
                    Trait::SubstrateAffinity => 3,
                    Trait::ToxinResistance => 4,
                };
                for o in &mut self.organisms {
                    o.genome.traits[idx] = (o.genome.traits[idx] + intensity).clamp(0.0, 1.0);
                }
            }
            Command::NameSpecies { id, name } => {
                if let Some(s) = self.species.iter_mut().find(|s| s.id == *id) {
                    s.name = name.clone();
                }
            }
            Command::SetSpeed(speed) => self.speed = *speed,
            Command::Pause => self.paused = true,
            Command::Resume => self.paused = false,
            Command::StepOnce => self.paused = false,
            Command::SetFidelity(f) => self.fidelity = *f,
            Command::Reset(seed) => {
                let mut fresh = World::new(WorldConfig {
                    seed: *seed,
                    ..self.config.clone()
                });
                fresh.journal = self.journal.clone();
                *self = fresh;
            }
            Command::LoadSnapshot(snapshot) => {
                let mut fresh = World::new(WorldConfig {
                    seed: snapshot.seed,
                    ..self.config.clone()
                });
                for cmd in &snapshot.commands { fresh.apply(cmd.clone())?; }
                *self = fresh;
            }
        }
        self.journal.push(cmd);
        Ok(())
    }

    pub fn step(&mut self, dt: f32) -> Result<Vec<StepEvent>, ChachkaError> {
        crate::engine::step_world(self, dt)
    }

    pub fn snapshot(&self) -> WorldSnapshot {
        WorldSnapshot {
            seed: self.config.seed,
            time: self.time,
            commands: self.journal.clone(),
        }
    }

    pub fn view(&self) -> WorldView<'_> {
        let organisms = self.organisms.iter().map(|o| OrganismView {
            id: o.id,
            species_id: o.species_id,
            x: o.x,
            y: o.y,
            mass: o.mass,
            age: o.age,
            energy: o.energy,
        }).collect();
        WorldView {
            time: self.time,
            temperature: self.env.temperature(),
            ph: self.env.ph(),
            population: self.organisms.len(),
            species: &self.species,
            organisms,
            substrate: &self.env.substrate_fields[&Substrate::Glucose].data,
            field_width: self.config.grid_width,
            field_height: self.config.grid_height,
            events: &self.events,
        }
    }
}
```

- [ ] **Step 4: Implement engine**

`crates/chachka-core/src/engine.rs`:
```rust
use crate::types::{ChachkaError, Param, StepEvent, Substrate};
use crate::world::World;

pub fn step_world(world: &mut World, dt: f32) -> Result<Vec<StepEvent>, ChachkaError> {
    if world.paused {
        return Ok(Vec::new());
    }

    world.env.step(dt)?;
    let temp = world.env.temperature();
    let ph = world.env.ph();
    let toxin = world.env.toxin();
    let width = world.config.grid_width;
    let height = world.config.grid_height;

    let mut newborns = Vec::new();
    let mut next_id = world.next_org_id;

    for o in world.organisms.iter_mut() {
        let x = (o.x.clamp(0.0, width as f32 - 1.0)) as usize;
        let y = (o.y.clamp(0.0, height as f32 - 1.0)) as usize;
        let food = world.env.substrate(Substrate::Glucose, x, y);
        o.uptake(food, temp, ph, dt);
        let consumed = food.min(0.05 * o.mass * dt);
        world.env.add_substrate(Substrate::Glucose, x, y, -consumed);
        world.env.add_substrate(Substrate::AminoAcids, x, y, consumed * 0.2);

        let motility = o.genome.traits[2];
        o.x = (o.x + (motility - 0.5) * dt * 2.0).clamp(0.0, width as f32 - 1.0);
        o.y = (o.y + (motility - 0.5) * dt * 2.0).clamp(0.0, height as f32 - 1.0);

        if !o.maintain(dt, toxin) {
            world.events.push(StepEvent::Death(o.id));
        } else if let Some(child) = o.try_divide(next_id) {
            world.events.push(StepEvent::Birth(child.id));
            newborns.push(child);
            next_id += 1;
        }
    }

    world.organisms.retain(|o| o.alive);
    world.organisms.extend(newborns);
    world.next_org_id = next_id;

    crate::ecology::interact(world);
    crate::speciation::update(world);

    world.time += dt as f64;
    let events = std::mem::take(&mut world.events);
    if !events.iter().any(|e| matches!(e, StepEvent::Error(_))) {
        Ok(events)
    } else {
        Err(ChachkaError::Instability(world.time as u64))
    }
}
```

Modify `crates/chachka-core/src/lib.rs`:
```rust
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
pub use types::*;
pub use world::{World, WorldConfig};
```

- [ ] **Step 5: Add minimal ecology/speciation/stochastic stubs so the crate compiles**

`crates/chachka-core/src/ecology.rs`:
```rust
use crate::world::World;

pub fn interact(_world: &mut World) {
    // Cross-feeding and competition are added in Task 7.
}
```

`crates/chachka-core/src/speciation.rs`:
```rust
use crate::world::World;

pub fn update(_world: &mut World) {
    // Natural speciation is added in Task 7.
}
```

`crates/chachka-core/src/stochastic.rs`:
```rust
// Gillespie implementation is added in Task 8.
```

- [ ] **Step 6: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core world::tests`
Expected: 3 tests PASS. If `gen_range` type inference fails, use `rand::Rng::gen_range::<usize, _>(&mut self.rng, 1..n)`.

- [ ] **Step 7: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/
git commit -m "feat(core): add world state, command journal and deterministic step loop"
```

---

### Task 7: Ecology and natural speciation

**Files:**
- Modify: `crates/chachka-core/src/ecology.rs`
- Modify: `crates/chachka-core/src/speciation.rs`
- Create: `crates/chachka-core/tests/speciation.rs`

- [ ] **Step 1: Write failing integration test**

`crates/chachka-core/tests/speciation.rs`:
```rust
use chachka_core::{Command, Fidelity, SpeciesSeed, World, WorldConfig};

#[test]
fn divergent_populations_produce_new_species() {
    let mut world = World::new(WorldConfig {
        seed: 11,
        grid_width: 24,
        grid_height: 24,
        fidelity: Fidelity::Fast,
        initial_species: vec![
            SpeciesSeed {
                name: "A".into(), color: [100, 200, 100],
                traits: [0.1, 0.1, 0.1, 0.1, 0.1], count: 30,
            },
            SpeciesSeed {
                name: "B".into(), color: [200, 100, 100],
                traits: [0.9, 0.9, 0.9, 0.9, 0.9], count: 30,
            },
        ],
    });
    world.apply(Command::InjectMutagen { strength: 0.3, region: None }).unwrap();
    for _ in 0..400 {
        world.step(0.05).unwrap();
    }
    let view = world.view();
    assert!(view.species.len() > 2, "species count = {}", view.species.len());
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core --test speciation`
Expected: FAIL — `species count = 2`.

- [ ] **Step 3: Implement ecology**

Replace `crates/chachka-core/src/ecology.rs`:
```rust
use crate::types::Substrate;
use crate::world::World;

/// Competition is implicit: organisms deplete the shared glucose field in the engine.
/// Here we add cross-feeding: a fraction of consumed substrate becomes amino acids.
pub fn interact(world: &mut World) {
    let width = world.config.grid_width;
    let height = world.config.grid_height;
    for o in &world.organisms {
        let x = (o.x.clamp(0.0, width as f32 - 1.0)) as usize;
        let y = (o.y.clamp(0.0, height as f32 - 1.0)) as usize;
        let waste = 0.001 * o.mass;
        world.env.add_substrate(Substrate::AminoAcids, x, y, waste);
    }
}
```

- [ ] **Step 4: Implement speciation**

Replace `crates/chachka-core/src/speciation.rs`:
```rust
use crate::genetics::Genome;
use crate::types::{Species, StepEvent};
use crate::world::World;

const DIVERGENCE_THRESHOLD: f32 = 0.25;

/// When a population's mean genome drifts far enough from the ancestor,
/// it is split into a new species. This makes the species counter grow
/// without player intervention.
pub fn update(world: &mut World) {
    let species_snapshot = world.species.clone();
    for species in &species_snapshot {
        let members: Vec<_> = world
            .organisms
            .iter()
            .filter(|o| o.species_id == species.id)
            .collect();
        if members.len() < 8 {
            continue;
        }

        let mut mean = [0.0_f32; 5];
        for o in &members {
            for i in 0..5 { mean[i] += o.genome.traits[i]; }
        }
        for v in mean.iter_mut() { *v /= members.len() as f32; }

        let ancestor = Genome::from_traits(species.traits);
        let drifted = Genome::from_traits(mean).distance(&ancestor);
        if drifted < DIVERGENCE_THRESHOLD {
            continue;
        }

        let new_id = world.next_species_id;
        world.next_species_id += 1;
        world.species.push(Species {
            id: new_id,
            name: format!("mutant-{}", new_id),
            color: [
                (world.rng.gen::<f32>() * 255.0) as u8,
                (world.rng.gen::<f32>() * 255.0) as u8,
                (world.rng.gen::<f32>() * 255.0) as u8,
            ],
            traits: mean,
            origin_time: world.time,
            population: members.len(),
        });
        for o in world.organisms.iter_mut().filter(|o| o.species_id == species.id) {
            o.species_id = new_id;
        }
        world.events.push(StepEvent::NewSpecies(new_id));
    }
}
```
Add `use rand::Rng;` at the top of the file so `gen::<f32>()` resolves.

- [ ] **Step 5: Run test to verify it passes**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core --test speciation`
Expected: PASS (species count > 2).

- [ ] **Step 6: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/
git commit -m "feat(ecology): add cross-feeding and automatic speciation"
```

---

### Task 8: Stochastic chemistry (Gillespie, Full fidelity)

**Files:**
- Modify: `crates/chachka-core/src/stochastic.rs`
- Create: `crates/chachka-core/tests/stochastic.rs`

- [ ] **Step 1: Write failing test**

`crates/chachka-core/tests/stochastic.rs`:
```rust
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
```
Add `rand = "0.8"` to `[dev-dependencies]` in `crates/chachka-core/Cargo.toml` first.

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core --test stochastic`
Expected: FAIL — `gillespie_step` undefined.

- [ ] **Step 3: Implement Gillespie**

Full content of `crates/chachka-core/src/stochastic.rs`:
```rust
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
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core --test stochastic && cargo test -p chachka-core stochastic::tests`
Expected: 2 tests PASS.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/
git commit -m "feat(stochastic): add Gillespie reactions for Full fidelity mode"
```

---

### Task 9: Integration tests and benchmark

**Files:**
- Create: `crates/chachka-core/tests/determinism.rs`
- Create: `crates/chachka-core/benches/step.rs`

- [ ] **Step 1: Write integration tests**

`crates/chachka-core/tests/determinism.rs`:
```rust
use chachka_core::{Command, Fidelity, SpeciesSeed, World, WorldConfig};

fn make() -> World {
    World::new(WorldConfig {
        seed: 99,
        grid_width: 32,
        grid_height: 32,
        fidelity: Fidelity::Fast,
        initial_species: vec![SpeciesSeed {
            name: "E. coli".into(),
            color: [90, 200, 120],
            traits: [0.5; 5],
            count: 200,
        }],
    })
}

#[test]
fn thousand_steps_are_stable() {
    let mut world = make();
    for i in 0..1000 {
        let events = world.step(0.01).unwrap();
        assert!(events.iter().all(|e| !matches!(e, chachka_core::StepEvent::Error(_))));
    }
    let view = world.view();
    assert!(view.population > 0);
    assert!(view.time > 9.0);
}

#[test]
fn replay_reproduces_state() {
    let commands = vec![
        Command::SetParam(chachka_core::Param::Temperature, 40.0),
        Command::InjectMutagen { strength: 0.05, region: None },
    ];
    let mut a = make();
    let snapshot = {
        for c in &commands { a.apply(c.clone()).unwrap(); }
        for _ in 0..100 { a.step(0.05).unwrap(); }
        a.snapshot()
    };
    let mut b = make();
    b.apply(Command::LoadSnapshot(snapshot)).unwrap();
    for _ in 0..100 { b.step(0.05).unwrap(); }
    assert_eq!(a.view().population, b.view().population);
    assert_eq!(a.view().time, b.view().time);
}
```

- [ ] **Step 2: Run tests**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core --tests`
Expected: all PASS. If `population` collapses to 0 before step 1000, lower the substrate depletion coefficient in `engine.rs` from `0.05` to `0.01`.

- [ ] **Step 3: Write benchmark**

`crates/chachka-core/benches/step.rs`:
```rust
use chachka_core::{Fidelity, SpeciesSeed, World, WorldConfig};
use criterion::{criterion_group, criterion_main, Criterion};

fn bench_step(c: &mut Criterion) {
    let mut world = World::new(WorldConfig {
        seed: 1,
        grid_width: 64,
        grid_height: 64,
        fidelity: Fidelity::Fast,
        initial_species: vec![SpeciesSeed {
            name: "bench".into(), color: [100, 100, 100],
            traits: [0.5; 5], count: 10_000,
        }],
    });
    c.bench_function("step_10k_agents", |b| b.iter(|| world.step(0.01).unwrap()));
}

criterion_group!(benches, bench_step);
criterion_main!(benches);
```

- [ ] **Step 4: Verify benchmark compiles**

Run: `cd /home/deb/Projects/chachka_petri && cargo bench -p chachka-core --no-run`
Expected: compiles.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/
git commit -m "test(core): add stability, replay and benchmark coverage"
```

---

### Task 10: Desktop shell with switchable layouts

**Files:**
- Modify: `crates/chachka-desktop/src/main.rs`
- Modify: `crates/chachka-desktop/src/app.rs`
- Create: `crates/chachka-desktop/src/ui/mod.rs`
- Create: `crates/chachka-desktop/src/ui/panels.rs`
- Create: `crates/chachka-desktop/src/ui/petri.rs`

- [ ] **Step 1: Define app state and layout persistence**

Replace `crates/chachka-desktop/src/app.rs`:
```rust
mod ui;

use chachka_core::{Command, Fidelity, SpeciesSeed, World, WorldConfig};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Layout {
    #[default]
    Laboratory,
    Microscope,
}

pub struct ParamsState {
    pub temperature: f32, pub ph: f32, pub oxygen: f32, pub moisture: f32,
    pub salinity: f32, pub uv: f32, pub light: f32, pub viscosity: f32,
    pub agar: f32, pub toxin: f32,
    pub glucose: f32, pub lactose: f32, pub amino: f32,
    pub phosphate: f32, pub sulfate: f32, pub trace: f32,
    pub mutagen: f32, pub speed: f32,
}

impl Default for ParamsState {
    fn default() -> Self {
        Self {
            temperature: 37.0, ph: 7.2, oxygen: 80.0, moisture: 90.0,
            salinity: 5.0, uv: 0.0, light: 10.0, viscosity: 1.0, agar: 1.5,
            toxin: 0.0, glucose: 1.0, lactose: 0.2, amino: 0.3,
            phosphate: 0.5, sulfate: 0.2, trace: 0.1, mutagen: 0.1, speed: 1.0,
        }
    }
}

pub struct App {
    pub world: World,
    pub layout: Layout,
    pub show_ui: bool,
    pub selected: Option<u64>,
    pub commands: Vec<Command>,
    pub params: ParamsState,
    pub species_name: String,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let layout = cc.storage
            .and_then(|s| eframe::get_value::<Layout, _>(s, "layout"))
            .unwrap_or_default();
        Self {
            world: World::new(WorldConfig {
                seed: 42,
                grid_width: 96,
                grid_height: 64,
                fidelity: Fidelity::Fast,
                initial_species: vec![SpeciesSeed {
                    name: "B. subtilis".into(),
                    color: [110, 220, 140],
                    traits: [0.5; 5],
                    count: 500,
                }],
            }),
            layout,
            show_ui: true,
            selected: None,
            commands: Vec::new(),
            params: ParamsState::default(),
            species_name: "mutant".to_string(),
        }
    }

    fn flush_commands(&mut self) {
        let commands = std::mem::take(&mut self.commands);
        for cmd in commands {
            if let Err(e) = self.world.apply(cmd) {
                self.world.events.push(chachka_core::StepEvent::Error(e.to_string()));
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.flush_commands();
        if self.show_ui {
            egui::TopBottomPanel::top("menu").show(ctx, |ui| {
                egui::MenuBar::new().ui(ui, |ui| {
                    ui.menu_button("View", |ui| {
                        ui.radio_value(&mut self.layout, Layout::Laboratory, "Лаборатория");
                        ui.radio_value(&mut self.layout, Layout::Microscope, "Микроскоп");
                        ui.separator();
                        ui.checkbox(&mut self.show_ui, "Показать панели");
                    });
                    ui.menu_button("Fidelity", |ui| {
                        let mut fast = self.world.fidelity == Fidelity::Fast;
                        if ui.checkbox(&mut fast, "Fast (вся чашка)").changed() {
                            self.commands.push(Command::SetFidelity(
                                if fast { Fidelity::Fast } else { Fidelity::Full }
                            ));
                        }
                    });
                });
            });
        }

        match self.layout {
            Layout::Laboratory => ui::laboratory(ctx, self),
            Layout::Microscope => ui::microscope(ctx, self),
        }

        let speed = self.params.speed;
        if !self.world.paused {
            let dt = (ctx.input(|i| i.stable_dt)).min(0.05) * speed;
            let _ = self.world.step(dt);
        }
        ctx.request_repaint();
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, "layout", &self.layout);
    }
}
```

`crates/chachka-desktop/src/ui/mod.rs`:
```rust
pub mod panels;
pub mod petri;

use crate::App;
use crate::Layout;
use egui::{Context, SidePanel, TopBottomPanel, CentralPanel};

pub fn laboratory(ctx: &Context, app: &mut App) {
    SidePanel::left("left").show(ctx, |ui| {
        panels::environment(ui, &mut app.params, &mut app.commands);
        panels::chemistry(ui, &mut app.params, &mut app.commands);
        panels::genetics(ui, app);
    });
    CentralPanel::default().show(ctx, |ui| {
        petri::show(ui, app);
        TopBottomPanel::bottom("time").show_inside(ui, |ui| panels::time(ui, app));
    });
    SidePanel::right("right").show(ctx, |ui| panels::analytics(ui, app));
}

pub fn microscope(ctx: &Context, app: &mut App) {
    CentralPanel::default().show(ctx, |ui| {
        petri::show(ui, app);
    });
    if app.show_ui {
        SidePanel::right("drawer").show(ctx, |ui| {
            panels::environment(ui, &mut app.params, &mut app.commands);
            panels::chemistry(ui, &mut app.params, &mut app.commands);
            panels::genetics(ui, app);
            panels::analytics(ui, app);
            panels::time(ui, app);
        });
    }
}
```

- [ ] **Step 2: Implement control panels**

Full content of `crates/chachka-desktop/src/ui/panels.rs`:
```rust
use crate::{App, ParamsState};
use chachka_core::{Command, Param, SpeciesSeed, Substrate, Trait};
use egui::Ui;

fn slider(ui: &mut Ui, label: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>) -> bool {
    ui.add(egui::Slider::new(value, range).text(label)).changed()
}

pub fn environment(ui: &mut Ui, p: &mut ParamsState, commands: &mut Vec<Command>) {
    ui.heading("Среда");
    if slider(ui, "Температура, C", &mut p.temperature, 0.0..=100.0) {
        commands.push(Command::SetParam(Param::Temperature, p.temperature));
    }
    if slider(ui, "pH", &mut p.ph, 0.0..=14.0) {
        commands.push(Command::SetParam(Param::Ph, p.ph));
    }
    if slider(ui, "O2, %", &mut p.oxygen, 0.0..=100.0) {
        commands.push(Command::SetParam(Param::Oxygen, p.oxygen));
    }
    if slider(ui, "Влажность, %", &mut p.moisture, 0.0..=100.0) {
        commands.push(Command::SetParam(Param::Moisture, p.moisture));
    }
    if slider(ui, "Соль, %", &mut p.salinity, 0.0..=100.0) {
        commands.push(Command::SetParam(Param::Salinity, p.salinity));
    }
    if slider(ui, "УФ", &mut p.uv, 0.0..=100.0) {
        commands.push(Command::SetParam(Param::Uv, p.uv));
    }
    if slider(ui, "Свет", &mut p.light, 0.0..=100.0) {
        commands.push(Command::SetParam(Param::Light, p.light));
    }
    if slider(ui, "Вязкость", &mut p.viscosity, 0.0..=10.0) {
        commands.push(Command::SetParam(Param::Viscosity, p.viscosity));
    }
    if slider(ui, "Агар", &mut p.agar, 0.0..=10.0) {
        commands.push(Command::SetParam(Param::Agar, p.agar));
    }
    if slider(ui, "Токсин", &mut p.toxin, 0.0..=100.0) {
        commands.push(Command::SetParam(Param::Toxin, p.toxin));
    }
    ui.separator();
}

pub fn chemistry(ui: &mut Ui, p: &mut ParamsState, commands: &mut Vec<Command>) {
    ui.heading("Химия");
    let rows = [
        ("Глюкоза", Substrate::Glucose, &mut p.glucose),
        ("Лактоза", Substrate::Lactose, &mut p.lactose),
        ("Аминокислоты", Substrate::AminoAcids, &mut p.amino),
        ("Фосфаты", Substrate::Phosphate, &mut p.phosphate),
        ("Сульфаты", Substrate::Sulfate, &mut p.sulfate),
        ("Микроэлементы", Substrate::TraceElements, &mut p.trace),
    ];
    for (label, substrate, value) in rows {
        if slider(ui, label, value, 0.0..=10.0) {
            commands.push(Command::SetSubstrate(substrate, *value));
        }
    }
    ui.separator();
}

pub fn genetics(ui: &mut Ui, app: &mut App) {
    ui.heading("Генетика и эволюция");
    ui.add(egui::Slider::new(&mut app.params.mutagen, 0.0..=0.5).text("Сила мутагена"));
    if ui.button("Ввести мутаген").clicked() {
        app.commands.push(Command::InjectMutagen {
            strength: app.params.mutagen,
            region: None,
        });
    }
    if ui.button("Добавить штамм").clicked() {
        app.commands.push(Command::AddSpecies(SpeciesSeed {
            name: app.species_name.clone(),
            color: [200, 120, 220],
            traits: [0.4, 0.6, 0.3, 0.7, 0.2],
            count: 50,
        }));
    }
    ui.text_edit_singleline(&mut app.species_name);
    if ui.button("Скрестить выбранных").clicked() {
        if let Some(id) = app.selected {
            if let Some(other) = app.world.organisms.iter().find(|o| o.id != id).map(|o| o.id) {
                app.commands.push(Command::Cross { a: id, b: other });
            }
        }
    }
    for (label, trait_) in [
        ("Отбор: рост", Trait::GrowthRate),
        ("Отбор: стресс", Trait::StressResistance),
        ("Отбор: подвижность", Trait::Motility),
        ("Отбор:усвоение", Trait::SubstrateAffinity),
        ("Отбор: токсин", Trait::ToxinResistance),
    ] {
        if ui.button(label).clicked() {
            app.commands.push(Command::SelectFor { trait: trait_, intensity: 0.05 });
        }
    }
    ui.separator();
}

pub fn time(ui: &mut Ui, app: &mut App) {
    ui.horizontal(|ui| {
        if ui.button(if app.world.paused { "▶" } else { "⏸" }).clicked() {
            app.commands.push(if app.world.paused {
                Command::Resume
            } else {
                Command::Pause
            });
        }
        if ui.button("Шаг").clicked() {
            let _ = app.world.step(0.05);
        }
        ui.add(egui::Slider::new(&mut app.params.speed, 0.1..=100.0).text("Скорость"));
        ui.label(format!("t = {:.1}", app.world.time));
        if ui.button("Сброс").clicked() {
            app.commands.push(Command::Reset(42));
        }
    });
}

pub fn analytics(ui: &mut Ui, app: &mut App) {
    ui.heading("Аналитика");
    let view = app.world.view();
    ui.label(format!("Особей: {}", view.population));
    ui.label(format!("Видов: {}", view.species.len()));
    ui.label(format!("t = {:.1}  T = {:.1}  pH = {:.1}", view.time, view.temperature, view.ph));
    ui.separator();
    for s in view.species {
        ui.horizontal(|ui| {
            ui.colored_label(egui::Color32::from_rgb(s.color[0], s.color[1], s.color[2]), "●");
            ui.label(format!("{} — {} ({})", s.name, s.population, s.id));
        });
    }
    ui.separator();
    if let Some(id) = view.organisms.first().map(|o| o.id) {
        ui.label(format!("Пример агента #{}", id));
    }
}
```

- [ ] **Step 3: Implement petri widget**

Full content of `crates/chachka-desktop/src/ui/petri.rs`:
```rust
use crate::App;
use egui::{Color32, Painter, Pos2, Rect, Vec2};

pub fn show(ui: &mut egui::Ui, app: &mut App) {
    let (rect, response) = ui.allocate_exact_size(
        ui.available_size_before_wrap(),
        egui::Sense::click_and_drag(),
    );
    let painter = Painter::new(ui.ctx().clone(), ui.layer_id(), rect);
    let center = rect.center();
    let radius = rect.width().min(rect.height()) * 0.46;
    painter.circle_filled(center, radius, Color32::from_rgb(12, 28, 18));
    painter.circle_stroke(
        center, radius,
        egui::Stroke::new(2.0, Color32::from_rgb(90, 127, 106)),
    );

    let view = app.world.view();
    let w = view.field_width as f32;
    let h = view.field_height as f32;

    // Nutrient heatmap layer.
    for (i, value) in view.substrate.iter().enumerate() {
        if *value < 0.05 { continue; }
        let x = (i % view.field_width) as f32;
        let y = (i / view.field_width) as f32;
        let p = Pos2::new(
            center.x + (x / w - 0.5) * radius * 2.0,
            center.y + (y / h - 0.5) * radius * 2.0,
        );
        let intensity = (*value / 2.0).clamp(0.0, 1.0);
        painter.circle_filled(
            p, 2.0,
            Color32::from_rgba_unmultiplied(80, 160, 90, (intensity * 60.0) as u8),
        );
    }

    // Colonies, one dot per organism (sampled for performance).
    let step = (view.organisms.len() / 3000).max(1);
    for o in view.organisms.iter().step_by(step) {
        let color = view.species.iter()
            .find(|s| s.id == o.species_id)
            .map(|s| Color32::from_rgb(s.color[0], s.color[1], s.color[2]))
            .unwrap_or(Color32::LIGHT_GREEN);
        let p = Pos2::new(
            center.x + (o.x / w - 0.5) * radius * 2.0,
            center.y + (o.y / h - 0.5) * radius * 2.0,
        );
        painter.circle_filled(p, 1.5, color);
    }

    if response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let nx = (pos.x - center.x) / (radius * 2.0) + 0.5;
            let ny = (pos.y - center.y) / (radius * 2.0) + 0.5;
            if (0.0..=1.0).contains(&nx) && (0.0..=1.0).contains(&ny) {
                let tx = nx * w;
                let ty = ny * h;
                app.selected = app.world.organisms.iter()
                    .min_by(|a, b| {
                        let da = (a.x - tx).powi(2) + (a.y - ty).powi(2);
                        let db = (b.x - tx).powi(2) + (b.y - ty).powi(2);
                        da.partial_cmp(&db).unwrap()
                    })
                    .map(|o| o.id);
            }
        }
    }

    // Zoom with scroll wheel.
    let zoom = ui.ctx().input(|i| i.smooth_scroll_delta.y);
    if zoom.abs() > 0.0 {
        ui.ctx().set_zoom_factor(ui.ctx().zoom_factor() + zoom * 0.001);
    }
    let _ = (Rect::NORMAL, Vec2::ZERO); // keep imports used if layout changes
}
```

- [ ] **Step 4: Verify desktop compiles**

Run: `cd /home/deb/Projects/chachka_petri && cargo build -p chachka-desktop`
Expected: compiles. Fix any egui API mismatch (0.29 uses `stable_dt`, `smooth_scroll_delta`, `set_zoom_factor`).

- [ ] **Step 5: Smoke-run the window**

Run: `cd /home/deb/Projects/chachka_petri && timeout 8s cargo run -p chachka-desktop`
Expected: window opens without panic; timeout exits normally.

- [ ] **Step 6: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-desktop/
git commit -m "feat(desktop): add egui app with switchable laboratory and microscope layouts"
```

---

### Task 11: Analytics chart and inspector

**Files:**
- Modify: `crates/chachka-desktop/src/app.rs` (add history)
- Modify: `crates/chachka-desktop/src/ui/panels.rs` (chart + inspector)

- [ ] **Step 1: Add population history to App**

In `crates/chachka-desktop/src/app.rs`, add field:
```rust
pub history: Vec<(f64, f32)>,
```
initialize with `history: Vec::new()`, and in `update`, after stepping:
```rust
if self.history.len() > 600 { self.history.remove(0); }
self.history.push((self.world.time, self.view_population()));
```
Add method:
```rust
impl App {
    fn view_population(&self) -> f32 {
        self.world.view().population as f32
    }
}
```

- [ ] **Step 2: Draw chart in analytics panel**

Replace the body of `pub fn analytics` in `crates/chachka-desktop/src/ui/panels.rs` with:
```rust
pub fn analytics(ui: &mut Ui, app: &mut App) {
    ui.heading("Аналитика");
    let view = app.world.view();
    ui.label(format!("Особей: {}", view.population));
    ui.label(format!("Видов: {}", view.species.len()));
    ui.label(format!("t = {:.1}  T = {:.1}  pH = {:.1}", view.time, view.temperature, view.ph));

    egui_plot::Plot::new("population").height(140.0).show(ui, |plot_ui| {
        let points: Vec<[f64; 2]> = app.history
            .iter()
            .map(|(t, p)| [*t, *p as f64])
            .collect();
        plot_ui.line(egui_plot::Line::new("population", points));
    });

    ui.separator();
    for s in view.species {
        ui.horizontal(|ui| {
            ui.colored_label(egui::Color32::from_rgb(s.color[0], s.color[1], s.color[2]), "●");
            ui.label(format!("{} — {} ({})", s.name, s.population, s.id));
            if ui.small_button("переименовать").clicked() {
                app.commands.push(Command::NameSpecies {
                    id: s.id,
                    name: format!("strain-{}", s.id),
                });
            }
        });
    }

    ui.separator();
    if let Some(id) = app.selected {
        if let Some(o) = app.world.organisms.iter().find(|o| o.id == id) {
            ui.label(format!("Агент #{}: вид {}, масса {:.2}, энергия {:.2}, возраст {:.1}",
                o.id, o.species_id, o.mass, o.energy, o.age));
            ui.label(format!("Геном: {:?}", o.genome.traits));
        }
    }
}
```

- [ ] **Step 3: Verify and commit**

Run: `cd /home/deb/Projects/chachka_petri && cargo build -p chachka-desktop`
Expected: compiles.

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-desktop/
git commit -m "feat(desktop): add population chart, species renaming and agent inspector"
```

---

### Task 12: Terminal frontend

**Files:**
- Modify: `crates/chachka-term/src/app.rs`
- Create: `crates/chachka-term/src/dish.rs`
- Modify: `crates/chachka-term/src/main.rs` (no change needed if app::run kept)

- [ ] **Step 1: Write dish renderer unit test**

`crates/chachka-term/src/dish.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn braille_char_maps_bits() {
        let mut g = vec![0u8; 4 * 8];
        g[0] = 1;
        let s = render(&g, 4, 8, 8, 4);
        assert!(s.contains('⠁'));
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-term`
Expected: FAIL — `render` undefined.

- [ ] **Step 3: Implement braille dish renderer**

Full content of `crates/chachka-term/src/dish.rs`:
```rust
/// Render an occupancy grid as Braille characters.
/// Each character holds a 2x4 block of cells.
pub fn render(grid: &[u8], width: usize, height: usize, max_w: usize, max_h: usize) -> String {
    let chars_w = (max_w / 2).max(1);
    let chars_h = (max_h / 4).max(1);
    let mut out = String::new();
    for cy in 0..chars_h {
        for cx in 0..chars_w {
            let mut bits = 0u16;
            let offsets = [(0, 0, 0), (1, 0, 1), (0, 1, 2), (1, 1, 3),
                           (0, 2, 4), (1, 2, 5), (0, 3, 6), (1, 3, 7)];
            for (dx, dy, bit) in offsets {
                let x = cx * 2 + dx;
                let y = cy * 4 + dy;
                if x < width && y < height {
                    let sx = x * width / chars_w / 2;
                    let sy = y * height / chars_h / 4;
                    let idx = sy.clamp(0, height - 1) * width + sx.clamp(0, width - 1);
                    if grid.get(idx).copied().unwrap_or(0) > 0 {
                        bits |= 1 << bit;
                    }
                }
            }
            let ch = char::from_u32(0x2800 + bits).unwrap();
            out.push(ch);
        }
        out.push('\n');
    }
    out
}
```
Then in `app.rs` add `mod dish;` and build grid from `world.view()`:
```rust
fn occupancy(view: &chachka_core::WorldView<'_>) -> Vec<u8> {
    let mut grid = vec![0u8; view.field_width * view.field_height];
    for o in &view.organisms {
        let x = (o.x as usize).min(view.field_width - 1);
        let y = (o.y as usize).min(view.field_height - 1);
        grid[y * view.field_width + x] = 1;
    }
    grid
}
```

- [ ] **Step 4: Implement terminal app loop**

Replace `crates/chachka-term/src/app.rs`:
```rust
mod dish;

use chachka_core::{Command, Fidelity, SpeciesSeed, World, WorldConfig};
use crossterm::event::{self, Event, KeyCode};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph};
use ratatui::Terminal;
use std::io;
use std::time::Instant;

pub fn run() -> io::Result<()> {
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let mut world = World::new(WorldConfig {
        seed: 42,
        grid_width: 80,
        grid_height: 48,
        fidelity: Fidelity::Fast,
        initial_species: vec![SpeciesSeed {
            name: "B. subtilis".into(),
            color: [110, 220, 140],
            traits: [0.5; 5],
            count: 300,
        }],
    });
    let mut last = Instant::now();
    let mut show_help = false;

    loop {
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32().min(0.1);
        last = now;
        if !world.paused {
            let _ = world.step(dt * world.speed);
        }

        terminal.draw(|f| {
            let chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(75), Constraint::Percentage(25)])
                .split(f.area());
            let view = world.view();
            let grid = occupancy(&view);
            let w = chunks[0].width.saturating_sub(2) as usize;
            let h = chunks[0].height.saturating_sub(2) as usize;
            let art = dish::render(&grid, view.field_width, view.field_height, w, h);
            f.render_widget(
                Paragraph::new(art).block(Block::bordered().title("Чашка Петри")),
                chunks[0],
            );

            let mut side = vec![
                Line::from(format!("Вид: {}", view.species.len())),
                Line::from(format!("Особей: {}", view.population)),
                Line::from(format!("t = {:.1}", view.time)),
                Line::from(format!("T = {:.1}", view.temperature)),
                Line::from(format!("Скорость = {:.1}", world.speed)),
            ];
            for s in view.species {
                side.push(Line::from(format!("{}: {}", s.name, s.population)));
            }
            if show_help {
                side.push(Line::from("q - выход, space - пауза, +/- - скорость"));
                side.push(Line::from("m - мутаген, a - добавить штамм, r - сброс"));
            }
            f.render_widget(
                Paragraph::new(side).block(Block::bordered().title("Монитор")),
                chunks[1],
            );
        })?;

        if event::poll(std::time::Duration::from_millis(30))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char(' ') => {
                        let _ = world.apply(if world.paused {
                            Command::Resume
                        } else {
                            Command::Pause
                        });
                    }
                    KeyCode::Char('+') => world.speed = (world.speed * 2.0).min(1000.0),
                    KeyCode::Char('-') => world.speed = (world.speed / 2.0).max(0.1),
                    KeyCode::Char('m') => {
                        let _ = world.apply(Command::InjectMutagen { strength: 0.15, region: None });
                    }
                    KeyCode::Char('a') => {
                        let _ = world.apply(Command::AddSpecies(SpeciesSeed {
                            name: "new-strain".into(),
                            color: [200, 120, 220],
                            traits: [0.3, 0.7, 0.2, 0.6, 0.4],
                            count: 30,
                        }));
                    }
                    KeyCode::Char('r') => { let _ = world.apply(Command::Reset(42)); }
                    KeyCode::Char('h') => show_help = !show_help,
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

fn occupancy(view: &chachka_core::WorldView<'_>) -> Vec<u8> {
    let mut grid = vec![0u8; view.field_width * view.field_height];
    for o in &view.organisms {
        let x = (o.x as usize).min(view.field_width - 1);
        let y = (o.y as usize).min(view.field_height - 1);
        grid[y * view.field_width + x] = 1;
    }
    grid
}
```

- [ ] **Step 5: Verify and smoke-run**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-term && timeout 5s cargo run -p chachka-term`
Expected: test PASS; terminal UI opens and exits on timeout.

- [ ] **Step 6: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-term/
git commit -m "feat(terminal): add ratatui braille petri view with keyboard controls"
```

---

### Task 13: Full workspace verification and docs

**Files:**
- Create: `README.md`
- Modify: `crates/chachka-core/src/organism.rs` only if stability test failed earlier

- [ ] **Step 1: Run full verification**

Run:
```bash
cd /home/deb/Projects/chachka_petri
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --release
```
Expected: all pass. Fix any warnings/errors in the touched files and re-run.

- [ ] **Step 2: Write README**

`README.md`:
```markdown
# chachka_petri

Симулятор экосистемы в чашке Петри на Rust. Микроорганизмы растут, мутируют,
конкурируют и образуют новые виды по законам биологии, химии и физики.

## Запуск

```bash
cargo run -p chachka-desktop   # графическое приложение
cargo run -p chachka-term      # терминальная версия
```

В графической версии меню `View` переключает раскладки «Лаборатория» и
«Микроскоп». `Tab` скрывает панели.

## Управление

- Среда: температура, pH, O2, влажность, соль, УФ, свет, вязкость, агар, токсин.
- Химия: глюкоза, лактоза, аминокислоты, фосфаты, сульфаты, микроэлементы.
- Генетика: мутаген, добавление штамма, скрещивание, отбор по признаку.
- Время: пауза, покадрово, скорость, сброс.

## Модель

- Моно, Аррениус, Михаэлис-Ментен, реакция-диффузия, Гиллеспи (Full).
- Гетерогенные поля температуры и субстратов на 2D-сетке.
- Агенты с геномом, ATP-балансом, делением, смертью и хемотаксисом.
- Видообразование при генетической дистанции выше порога.

## Тесты

```bash
cargo test --workspace
cargo bench -p chachka-core
```

## Структура

- `crates/chachka-core` — ядро без UI-зависимостей.
- `crates/chachka-desktop` — egui/eframe.
- `crates/chachka-term` — ratatui.
```

- [ ] **Step 3: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add README.md
git commit -m "docs: add build, controls and model overview"
```

---

## Self-review notes

- Spec coverage: architecture (Tasks 1, 6, 10, 12), physics/chemistry (3, 4), organisms/genetics (5), ecology/speciation (7), stochastic (8), time/replay (6, 9), both UIs (10–12), error handling (2, 6), tests (2–9, 13). No requirement lacks a task.
- No placeholders: every step contains exact code or commands. The stubs in Task 6 Step 5 are intentionally replaced in Tasks 7–8 with full implementations.
- Type consistency: `Command`, `Param`, `Substrate`, `Trait`, `SpeciesSeed`, `WorldView`, `ChachkaError` are defined once in Task 2 and used unchanged afterwards. `Fidelity::{Fast, Full}` matches the spec. `World::step` returns `Vec<StepEvent>` everywhere.
