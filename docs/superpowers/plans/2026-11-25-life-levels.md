# Life Levels and Organism Visuals Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace dot-organisms with real visual forms and add three life levels (molecular, unicellular, multicellular) with per-level objects/rules, automatic and manual transitions, and three switchable visual styles per level.

**Architecture:** One `chachka-core` `World` owns all three layers. `LifeLevel` selects active objects/laws and rendering; `VisualStyle {A,B,C}` selects one of three render styles per level. A deterministic complexity metric drives automatic upgrades; `Command::SetLevel` allows manual switching in both directions. `chachka-desktop` renders with `egui::Painter` primitives (membranes, granules, flagella, colony links) and persists level/style with `std::fs`, reusing the existing layout mechanism.

**Tech Stack:** Rust 1.85.1, Cargo workspace (`chachka-core`, `chachka-desktop`, `chachka-term`), rand 0.8 StdRng, egui/eframe 0.29, existing `gillespie_step`, conventional commits.

---

## File structure map

```
crates/chachka-core/src/
├── types.rs        # MODIFY: LifeLevel, VisualStyle, 2 commands, LevelChanged event
├── life.rs         # CREATE: Molecule, CellBody, Colony, complexity thresholds, sync/step rules
├── world.rs        # MODIFY: level/style/generations/layers fields, apply, view, complexity()
├── engine.rs       # MODIFY: generations, layer sync, chemotaxis, colonies, auto level-up
├── lib.rs          # MODIFY: pub mod life;
crates/chachka-core/tests/life_levels.rs  # CREATE: integration tests
crates/chachka-desktop/src/
├── app.rs          # MODIFY: View menues, level/style persistence, change detection
├── ui/petri.rs     # MODIFY: full organism rendering + level/style indicator
├── ui/panels.rs    # MODIFY: per-level analytics
crates/chachka-term/src/app.rs  # MODIFY: level indicator in monitor
```

## Global conventions (read before every task)

- Branch `feat/chachka-petri`; HEAD at plan start is `65da6d4`.
- Commit identity: `git -c user.name=OpenCode -c user.email=opencode@local commit -m "..."`. Conventional Commits mandatory.
- `Cargo.lock` is pinned for Rust 1.85.1. NEVER run `cargo update` or regenerate it.
- `Command::SelectFor` field is `r#trait` (keyword); all uses must write `r#trait:`.
- Clippy gate: `cargo clippy -p <crate> --all-targets -- -D warnings` must be clean. Avoid unused imports/variables.
- Repo-wide `cargo fmt --check` already fails from the approved plan's compact style; do not reformat unrelated files.
- Known base-plan debts (snapshot time, Reset journal, StepOnce, SetFidelity, NaN holes) are out of scope.
- All randomness must go through `world.rng`; no `HashMap` iteration for simulation state (iteration order is randomized) — use `Vec` scans.

---

### Task 1: Core types for levels and styles

**Files:**
- Modify: `crates/chachka-core/src/types.rs`
- Test: `crates/chachka-core/src/types.rs` (`#[cfg(test)]` block)

- [ ] **Step 1: Write the failing tests**

Append to the existing `#[cfg(test)] mod tests` in `types.rs`, inside the module (after `default_params_are_within_range`):

```rust
    #[test]
    fn life_levels_chain_and_have_labels() {
        assert_eq!(LifeLevel::default(), LifeLevel::Molecular);
        assert_eq!(LifeLevel::Molecular.as_str(), "МОЛЕКУЛЯРНЫЙ");
        assert_eq!(LifeLevel::Unicellular.as_str(), "ОДНОКЛЕТОЧНЫЙ");
        assert_eq!(LifeLevel::Multicellular.as_str(), "МНОГОКЛЕТОЧНЫЙ");
        assert_eq!(LifeLevel::Molecular.next(), Some(LifeLevel::Unicellular));
        assert_eq!(LifeLevel::Unicellular.next(), Some(LifeLevel::Multicellular));
        assert_eq!(LifeLevel::Multicellular.next(), None);
    }

    #[test]
    fn visual_styles_have_stable_labels() {
        assert_eq!(VisualStyle::default(), VisualStyle::A);
        assert_eq!(VisualStyle::A.as_str(), "A");
        assert_eq!(VisualStyle::B.as_str(), "B");
        assert_eq!(VisualStyle::C.as_str(), "C");
    }
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core life_levels_chain_and_have_labels`
Expected: FAIL — `cannot find type LifeLevel in this scope`.

- [ ] **Step 3: Add the types**

Insert after the `Fidelity` enum in `types.rs` (before `Rect`):

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LifeLevel {
    #[default]
    Molecular,
    Unicellular,
    Multicellular,
}

impl LifeLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            LifeLevel::Molecular => "МОЛЕКУЛЯРНЫЙ",
            LifeLevel::Unicellular => "ОДНОКЛЕТОЧНЫЙ",
            LifeLevel::Multicellular => "МНОГОКЛЕТОЧНЫЙ",
        }
    }

    pub fn next(self) -> Option<Self> {
        match self {
            LifeLevel::Molecular => Some(LifeLevel::Unicellular),
            LifeLevel::Unicellular => Some(LifeLevel::Multicellular),
            LifeLevel::Multicellular => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum VisualStyle {
    #[default]
    A,
    B,
    C,
}

impl VisualStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            VisualStyle::A => "A",
            VisualStyle::B => "B",
            VisualStyle::C => "C",
        }
    }
}
```

In `StepEvent`, add a new variant after `NewSpecies(SpeciesId)`:

```rust
    LevelChanged(LifeLevel),
```

In `Command`, add two variants before `Reset(u64)`:

```rust
    SetLevel(LifeLevel),
    SetVisualStyle(VisualStyle),
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core`
Expected: 23 unit tests pass (21 existing + 2 new).

- [ ] **Step 5: Verify and commit**

Run: `cd /home/deb/Projects/chachka_petri && cargo clippy -p chachka-core --all-targets -- -D warnings`

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/types.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(core): add life level and visual style types"
```

---

### Task 2: Life layer data and World state

**Files:**
- Create: `crates/chachka-core/src/life.rs`
- Modify: `crates/chachka-core/src/world.rs`
- Modify: `crates/chachka-core/src/lib.rs`
- Test: `crates/chachka-core/src/life.rs` (`#[cfg(test)]` block)

- [ ] **Step 1: Write the failing tests**

Create `crates/chachka-core/src/life.rs` with only this test module plus module wiring in `lib.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thresholds_are_ordered() {
        assert!(LEVEL_UP_UNICELLULAR < LEVEL_UP_MULTICELLULAR);
    }
}
```

Add to `crates/chachka-core/src/lib.rs` after `pub mod stochastic;`:

```rust
pub mod life;
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core thresholds_are_ordered`
Expected: FAIL — `cannot find value LEVEL_UP_UNICELLULAR`.

- [ ] **Step 3: Implement life layer data**

Full content of `crates/chachka-core/src/life.rs` (prepend to the test block):

```rust
use crate::types::{LifeLevel, OrganismId, Substrate, VisualStyle};

pub const LEVEL_UP_UNICELLULAR: f32 = 4.0;
pub const LEVEL_UP_MULTICELLULAR: f32 = 7.0;

pub const SUBSTRATES: [Substrate; 6] = [
    Substrate::Glucose, Substrate::Lactose, Substrate::AminoAcids,
    Substrate::Phosphate, Substrate::Sulfate, Substrate::TraceElements,
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Molecule {
    pub substrate: usize,
    pub count: u32,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellBody {
    pub organism_id: OrganismId,
    pub radius: f32,
    pub granules: u8,
    pub flagellum: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColonyKind { Cluster, Filament, Tissue }

#[derive(Debug, Clone, PartialEq)]
pub struct Colony {
    pub id: u64,
    pub kind: ColonyKind,
    pub x: f32,
    pub y: f32,
    pub members: Vec<OrganismId>,
}

impl Colony {
    pub fn kind_for(style: VisualStyle) -> ColonyKind {
        match style {
            VisualStyle::A => ColonyKind::Cluster,
            VisualStyle::B => ColonyKind::Filament,
            VisualStyle::C => ColonyKind::Tissue,
        }
    }
}

pub fn level_up_threshold(level: LifeLevel) -> Option<f32> {
    match level {
        LifeLevel::Molecular => Some(LEVEL_UP_UNICELLULAR),
        LifeLevel::Unicellular => Some(LEVEL_UP_MULTICELLULAR),
        LifeLevel::Multicellular => None,
    }
}
```

- [ ] **Step 4: Extend World**

In `world.rs`, add imports after `use crate::genetics::Genome;`:

```rust
use crate::life::{CellBody, Colony, Molecule};
```

Add fields to `World` after `pub journal: Vec<Command>,`:

```rust
    pub level: LifeLevel,
    pub visual_style: VisualStyle,
    pub generations: u64,
    pub molecules: Vec<Molecule>,
    pub cells: Vec<CellBody>,
    pub colonies: Vec<Colony>,
```

Add fields to `WorldView` after `pub events: &'a [StepEvent],`:

```rust
    pub level: LifeLevel,
    pub visual_style: VisualStyle,
    pub generations: u64,
    pub complexity: f32,
    pub molecules: &'a [Molecule],
    pub cells: &'a [CellBody],
    pub colonies: &'a [Colony],
```

In `World::new`, insert after `journal: Vec::new(),` inside the struct literal:

```rust
            level: LifeLevel::default(),
            visual_style: VisualStyle::default(),
            generations: 0,
            molecules: (0..crate::life::SUBSTRATES.len())
                .map(|i| Molecule {
                    substrate: i,
                    count: 50,
                    x: (i as f32 + 1.0) * (config.grid_width as f32 / 8.0),
                    y: config.grid_height as f32 * 0.5,
                })
                .collect(),
            cells: Vec::new(),
            colonies: Vec::new(),
```

In `apply`, add two arms before `Command::SetSpeed(speed) => self.speed = *speed,`:

```rust
            Command::SetLevel(level) => {
                if self.level != *level {
                    self.level = *level;
                    self.events.push(StepEvent::LevelChanged(*level));
                }
            }
            Command::SetVisualStyle(style) => self.visual_style = *style,
```

Add a method to `impl World` before `pub fn view`:

```rust
    pub fn complexity(&self) -> f32 {
        if self.organisms.is_empty() {
            return self.generations as f32 / 50.0 + self.species.len() as f32 / 5.0;
        }
        let trait_sum: f32 = self.organisms.iter()
            .map(|o| o.genome.traits.iter().sum::<f32>())
            .sum();
        trait_sum / (self.organisms.len() as f32 * 5.0)
            + self.generations as f32 / 50.0
            + self.species.len() as f32 / 5.0
    }
```

In `view()`, add to the returned `WorldView` literal after `events: &self.events,`:

```rust
            level: self.level,
            visual_style: self.visual_style,
            generations: self.generations,
            complexity: self.complexity(),
            molecules: &self.molecules,
            cells: &self.cells,
            colonies: &self.colonies,
```

Add two unit tests inside `world.rs` `mod tests` (they use the existing `base_world` helper):

```rust
    #[test]
    fn manual_level_switch_updates_view_and_emits_event() {
        let mut w = base_world(1);
        assert_eq!(w.view().level, LifeLevel::Molecular);
        w.apply(Command::SetLevel(LifeLevel::Unicellular)).unwrap();
        assert_eq!(w.view().level, LifeLevel::Unicellular);
        assert!(w.events.iter().any(|e| matches!(
            e, StepEvent::LevelChanged(LifeLevel::Unicellular)
        )));
    }

    #[test]
    fn visual_style_command_updates_view() {
        let mut w = base_world(1);
        w.apply(Command::SetVisualStyle(VisualStyle::C)).unwrap();
        assert_eq!(w.view().visual_style, VisualStyle::C);
    }
```

- [ ] **Step 5: Run tests and verify**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core`
Expected: 26 tests pass (23 unit from Task 1 + 2 world tests + 1 life test; integration tests still pass).
Run: `cd /home/deb/Projects/chachka_petri && cargo clippy -p chachka-core --all-targets -- -D warnings`
Expected: clean.

- [ ] **Step 6: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(core): add life layers and level commands to world"
```

---

### Task 3: Per-level simulation rules and automatic transition

**Files:**
- Modify: `crates/chachka-core/src/life.rs`
- Modify: `crates/chachka-core/src/engine.rs`
- Test: `crates/chachka-core/tests/life_levels.rs`

- [ ] **Step 1: Write the failing integration test**

Create `crates/chachka-core/tests/life_levels.rs`:

```rust
use chachka_core::{
    Command, Fidelity, LifeLevel, SpeciesSeed, StepEvent, VisualStyle, World, WorldConfig,
};

fn make(level: LifeLevel) -> World {
    let mut world = World::new(WorldConfig {
        seed: 31,
        grid_width: 24,
        grid_height: 24,
        fidelity: Fidelity::Full,
        initial_species: vec![SpeciesSeed {
            name: "test".into(),
            color: [100, 200, 120],
            traits: [0.5; 5],
            count: 30,
        }],
    });
    world.apply(Command::SetLevel(level)).unwrap();
    world
}

#[test]
fn automatic_transition_raises_level_and_emits_event() {
    let mut world = make(LifeLevel::Molecular);
    world.generations = 200;
    let events = world.step(0.05).unwrap();
    assert_eq!(world.view().level, LifeLevel::Unicellular);
    assert!(events.iter().any(|e| matches!(
        e, StepEvent::LevelChanged(LifeLevel::Unicellular)
    )));
}

#[test]
fn manual_level_switch_is_bidirectional() {
    let mut world = make(LifeLevel::Molecular);
    world.apply(Command::SetLevel(LifeLevel::Multicellular)).unwrap();
    assert_eq!(world.view().level, LifeLevel::Multicellular);
    world.apply(Command::SetLevel(LifeLevel::Molecular)).unwrap();
    assert_eq!(world.view().level, LifeLevel::Molecular);
}

#[test]
fn long_run_is_deterministic_in_every_level() {
    for level in [LifeLevel::Molecular, LifeLevel::Unicellular, LifeLevel::Multicellular] {
        let mut a = make(level);
        let mut b = make(level);
        a.apply(Command::SetVisualStyle(VisualStyle::B)).unwrap();
        b.apply(Command::SetVisualStyle(VisualStyle::B)).unwrap();
        for _ in 0..300 {
            a.step(0.01).unwrap();
            b.step(0.01).unwrap();
        }
        assert_eq!(a.view().population, b.view().population);
        assert_eq!(a.view().time, b.view().time);
        assert_eq!(a.view().molecules.len(), b.view().molecules.len());
        assert_eq!(a.view().cells.len(), b.view().cells.len());
        assert_eq!(a.view().colonies.len(), b.view().colonies.len());
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core --test life_levels`
Expected: FAIL — `world.generations` field missing (Task 2 adds it, so this task's test actually fails on automatic transition: level stays Molecular).

- [ ] **Step 3: Implement layer synchronization and rules**

Append to `crates/chachka-core/src/life.rs` (after `level_up_threshold`, before the test block):

```rust
use crate::world::World;
use rand::Rng;

/// Rebuild rendering layers and apply the rules of the active level.
pub fn sync(world: &mut World, dt: f32) {
    world.cells.clear();
    for o in &world.organisms {
        world.cells.push(CellBody {
            organism_id: o.id,
            radius: (2.0 + o.mass * 3.0).min(9.0),
            granules: (o.energy * 4.0).clamp(0.0, 8.0) as u8,
            flagellum: (o.genome.traits[2] * std::f32::consts::TAU * world.time as f32).sin(),
        });
    }

    // Deterministic spatial buckets (Vec scan; no HashMap iteration).
    let mut buckets: Vec<(usize, usize, Vec<crate::types::OrganismId>)> = Vec::new();
    for o in &world.organisms {
        let bx = (o.x as usize) / 4;
        let by = (o.y as usize) / 4;
        if let Some(bucket) = buckets.iter_mut().find(|b| b.0 == bx && b.1 == by) {
            bucket.2.push(o.id);
        } else {
            buckets.push((bx, by, vec![o.id]));
        }
    }
    world.colonies.clear();
    for (index, (bx, by, members)) in buckets.into_iter().enumerate() {
        let mut sx = 0.0;
        let mut sy = 0.0;
        for id in &members {
            if let Some(o) = world.organisms.iter().find(|o| o.id == *id) {
                sx += o.x;
                sy += o.y;
            }
        }
        let count = members.len().max(1) as f32;
        world.colonies.push(Colony {
            id: index as u64 + 1,
            kind: Colony::kind_for(world.visual_style),
            x: sx / count,
            y: sy / count,
            members,
        });
        let _ = (bx, by);
    }

    match world.level {
        crate::types::LifeLevel::Molecular => {
            if world.fidelity == crate::types::Fidelity::Full {
                step_molecules(world, dt);
            }
        }
        crate::types::LifeLevel::Unicellular => {
            for o in &mut world.organisms {
                let (gx, gy) = chemotaxis(
                    &world.env, o.x, o.y,
                    world.config.grid_width, world.config.grid_height,
                );
                o.x = (o.x + gx * dt * 2.0).clamp(0.0, world.config.grid_width as f32 - 1.0);
                o.y = (o.y + gy * dt * 2.0).clamp(0.0, world.config.grid_height as f32 - 1.0);
            }
        }
        crate::types::LifeLevel::Multicellular => {
            for colony in &world.colonies {
                let x = (colony.x as usize).min(world.config.grid_width - 1);
                let y = (colony.y as usize).min(world.config.grid_height - 1);
                let bonus = 0.01 * colony.members.len() as f32 * dt;
                world.env.add_substrate(Substrate::AminoAcids, x, y, bonus);
            }
        }
    }
}

fn step_molecules(world: &mut World, dt: f32) {
    for molecule in &mut world.molecules {
        let substrate = SUBSTRATES[molecule.substrate];
        let x = (molecule.x as usize).min(world.config.grid_width - 1);
        let y = (molecule.y as usize).min(world.config.grid_height - 1);
        let propensity = world.env.substrate(substrate, x, y) / 10.0;
        let counts = [molecule.count];
        let next = crate::stochastic::gillespie_step(
            &counts, &[-1], &[propensity], &mut world.rng, dt,
        );
        molecule.count = next[0];
    }
}

pub fn chemotaxis(
    env: &crate::physics::Environment, x: f32, y: f32, width: usize, height: usize,
) -> (f32, f32) {
    let cx = (x.clamp(0.0, width as f32 - 1.0)) as usize;
    let cy = (y.clamp(0.0, height as f32 - 1.0)) as usize;
    let left = env.substrate(Substrate::Glucose, cx.saturating_sub(1), cy);
    let right = env.substrate(Substrate::Glucose, (cx + 1).min(width - 1), cy);
    let up = env.substrate(Substrate::Glucose, cx, cy.saturating_sub(1));
    let down = env.substrate(Substrate::Glucose, cx, (cy + 1).min(height - 1));
    ((right - left) * 0.5, (down - up) * 0.5)
}
```

Note: `use rand::Rng;` is intentionally present because `gillespie_step` requires the `Rng` trait bound to be in scope for the generic call? It is not needed at the call site — if clippy reports `unused_imports`, delete that line. The `Substrate` import is already at the top of `life.rs`; keep it.

- [ ] **Step 4: Wire the engine**

In `engine.rs`, add `use crate::life;` at the top (after existing imports).

In the organism loop, after `let mut child ... next_id += 1;` block (inside the `else if`), add `world.generations += 1;` immediately after `world.events.push(StepEvent::Birth(child.id));`.

Before `world.time += dt as f64;`, insert:

```rust
    if let Some(next) = crate::life::level_up_threshold(world.level) {
        if world.complexity() >= next {
            world.level = next;
            world.events.push(StepEvent::LevelChanged(next));
        }
    }
    life::sync(world, dt);
```

- [ ] **Step 5: Run tests and verify**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core`
Expected: 29 tests pass (26 unit/integration from before + 3 new integration).
Run: `cd /home/deb/Projects/chachka_petri && cargo clippy -p chachka-core --all-targets -- -D warnings`
Expected: clean (remove the `use rand::Rng;` line in `life.rs` if flagged).

- [ ] **Step 6: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(core): add per-level rules and automatic level transition"
```

---

### Task 4: Organism visuals instead of dots

**Files:**
- Modify: `crates/chachka-desktop/src/ui/petri.rs`
- Test: `crates/chachka-desktop/src/ui/petri.rs` (`#[cfg(test)]` block)

- [ ] **Step 1: Write the failing test**

Append to `petri.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn granules_are_evenly_spaced_and_inside_cell() {
        let center = Pos2::new(50.0, 50.0);
        let points = granule_positions(center, 8.0, 4);
        assert_eq!(points.len(), 4);
        for p in points {
            assert!(p.distance(center) <= 8.0);
        }
    }

    #[test]
    fn style_label_contains_level_and_style() {
        let label = indicator_text(chachka_core::LifeLevel::Unicellular,
            chachka_core::VisualStyle::B);
        assert!(label.contains("ОДНОКЛЕТОЧНЫЙ"));
        assert!(label.contains("B"));
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-desktop`
Expected: FAIL — `granule_positions` undefined.

- [ ] **Step 3: Replace the renderer**

Replace the entire content of `crates/chachka-desktop/src/ui/petri.rs` with:

```rust
use crate::App;
use chachka_core::{CellBody, Colony, ColonyKind, LifeLevel, VisualStyle};
use egui::{Color32, Painter, Pos2, Stroke, Vec2};

pub fn indicator_text(level: LifeLevel, style: VisualStyle) -> String {
    format!("{} · Стиль {}", level.as_str(), style.as_str())
}

pub fn granule_positions(center: Pos2, radius: f32, count: u8) -> Vec<Pos2> {
    if count == 0 {
        return Vec::new();
    }
    (0..count).map(|i| {
        let angle = i as f32 * std::f32::consts::TAU / count as f32;
        let r = radius * 0.45;
        Pos2::new(center.x + angle.cos() * r, center.y + angle.sin() * r)
    }).collect()
}

fn shade(color: Color32, factor: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        (color.r() as f32 * factor) as u8,
        (color.g() as f32 * factor) as u8,
        (color.b() as f32 * factor) as u8,
        color.a(),
    )
}

fn map(center: Pos2, radius: f32, x: f32, y: f32, w: f32, h: f32) -> Pos2 {
    Pos2::new(
        center.x + (x / w - 0.5) * radius * 2.0,
        center.y + (y / h - 0.5) * radius * 2.0,
    )
}

fn draw_body(painter: &Painter, p: Pos2, cell: &CellBody, color: Color32, style: VisualStyle) {
    let r = cell.radius;
    match style {
        VisualStyle::A => {
            painter.circle_filled(p, r * 0.7, shade(color, 0.9));
            painter.circle_stroke(p, r * 0.7, Stroke::new(1.0, shade(color, 1.2)));
        }
        VisualStyle::B => {
            painter.circle_filled(p, r, shade(color, 0.35));
            painter.circle_stroke(p, r, Stroke::new(1.5, color));
            for g in granule_positions(p, r, cell.granules) {
                painter.circle_filled(g, 1.2, shade(color, 1.4));
            }
            let tail = Vec2::new(-4.0 - cell.flagellum * 3.0, cell.flagellum * 2.0);
            painter.line_segment([p + Vec2::new(r, 0.0), p + Vec2::new(r, 0.0) + tail],
                Stroke::new(1.0, shade(color, 0.8)));
        }
        VisualStyle::C => {
            painter.circle_filled(p, r * 1.4, shade(color, 0.12));
            painter.circle_filled(p, r, shade(color, 0.30));
            painter.circle_stroke(p, r, Stroke::new(2.0, color));
            for g in granule_positions(p, r, cell.granules.max(2)) {
                painter.circle_filled(g, 1.5, shade(color, 1.5));
            }
        }
    }
}

fn draw_colony(painter: &Painter, colony: &Colony, color: Color32,
               w: f32, h: f32, center: Pos2, radius: f32) {
    let p = map(center, radius, colony.x, colony.y, w, h);
    match colony.kind {
        ColonyKind::Cluster => {
            let r = 4.0 + colony.members.len() as f32 * 0.7;
            painter.circle_filled(p, r, shade(color, 0.25));
            painter.circle_stroke(p, r, Stroke::new(1.5, color));
            for g in granule_positions(p, r * 0.7, (colony.members.len().min(8)) as u8) {
                painter.circle_filled(g, 2.0, shade(color, 1.3));
            }
        }
        ColonyKind::Filament => {
            let count = colony.members.len().min(8) as f32;
            for i in 0..colony.members.len().min(8) {
                let q = Pos2::new(p.x - count * 2.5 + i as f32 * 5.0, p.y);
                painter.circle_filled(q, 3.0, shade(color, 0.5));
                painter.circle_stroke(q, 3.0, Stroke::new(1.0, color));
                if i > 0 {
                    painter.line_segment(
                        [Pos2::new(q.x - 5.0, q.y), q], Stroke::new(1.0, shade(color, 0.8)));
                }
            }
        }
        ColonyKind::Tissue => {
            let r = 6.0 + colony.members.len() as f32;
            painter.circle_filled(p, r, shade(color, 0.18));
            painter.circle_stroke(p, r, Stroke::new(2.0, shade(color, 1.2)));
            for g in granule_positions(p, r * 0.6, (colony.members.len().min(10)) as u8) {
                painter.circle_filled(g, 2.5, shade(color, 1.4));
            }
        }
    }
}

pub fn show(ui: &mut egui::Ui, app: &mut App) {
    let (rect, response) = ui.allocate_exact_size(
        ui.available_size_before_wrap(),
        egui::Sense::click_and_drag(),
    );
    let painter = Painter::new(ui.ctx().clone(), ui.layer_id(), rect);
    let center = rect.center();
    let radius = rect.width().min(rect.height()) * 0.46;
    painter.circle_filled(center, radius, Color32::from_rgb(12, 28, 18));
    painter.circle_stroke(center, radius,
        Stroke::new(2.0, Color32::from_rgb(90, 127, 106)));

    let view = app.world.view();
    let w = view.field_width as f32;
    let h = view.field_height as f32;

    for (i, value) in view.substrate.iter().enumerate() {
        if *value < 0.05 { continue; }
        let x = (i % view.field_width) as f32;
        let y = (i / view.field_width) as f32;
        let p = map(center, radius, x, y, w, h);
        let intensity = (*value / 2.0).clamp(0.0, 1.0);
        painter.circle_filled(p, 2.0,
            Color32::from_rgba_unmultiplied(80, 160, 90, (intensity * 60.0) as u8));
    }

    let style = view.visual_style;
    if view.level == LifeLevel::Molecular && (style == VisualStyle::A || style == VisualStyle::C) {
        for molecule in view.molecules {
            let p = map(center, radius, molecule.x, molecule.y, w, h);
            let size = (molecule.count as f32).sqrt().min(6.0);
            let tint = match molecule.substrate {
                0 => Color32::from_rgb(127, 224, 160),
                1 => Color32::from_rgb(224, 208, 127),
                2 => Color32::from_rgb(127, 184, 224),
                _ => Color32::from_rgb(200, 160, 220),
            };
            painter.circle_filled(p, size, shade(tint, 0.7));
            painter.circle_stroke(p, size, Stroke::new(1.0, tint));
        }
    }

    if view.level == LifeLevel::Molecular && style == VisualStyle::A {
        // Style A is chemistry-only: molecules and reactions, no cell bodies.
    } else if view.level == LifeLevel::Multicellular {
        for colony in view.colonies {
            let color = view.species.iter()
                .find(|s| s.id == colony.members.first().copied().unwrap_or(0))
                .map(|s| Color32::from_rgb(s.color[0], s.color[1], s.color[2]))
                .unwrap_or(Color32::LIGHT_GREEN);
            draw_colony(&painter, colony, color, w, h, center, radius);
        }
    } else {
        let step = (view.cells.len() / 1500).max(1);
        for cell in view.cells.iter().step_by(step) {
            let organism = view.organisms.iter().find(|o| o.id == cell.organism_id);
            let Some(organism) = organism else { continue; };
            let color = view.species.iter()
                .find(|s| s.id == organism.species_id)
                .map(|s| Color32::from_rgb(s.color[0], s.color[1], s.color[2]))
                .unwrap_or(Color32::LIGHT_GREEN);
            let p = map(center, radius, organism.x, organism.y, w, h);
            draw_body(&painter, p, cell, color, style);
        }
    }

    if app.show_ui {
        painter.text(
            rect.left_top() + Vec2::new(8.0, 8.0),
            egui::Align2::LEFT_TOP,
            indicator_text(view.level, view.visual_style),
            egui::FontId::proportional(11.0),
            Color32::from_rgb(159, 216, 176),
        );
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

    let zoom = ui.ctx().input(|i| i.smooth_scroll_delta.y);
    if zoom.abs() > 0.0 {
        ui.ctx().set_zoom_factor(ui.ctx().zoom_factor() + zoom * 0.001);
    }
}
```

- [ ] **Step 4: Verify**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-desktop && cargo clippy -p chachka-desktop --all-targets -- -D warnings && cargo check --workspace --all-targets`
Expected: 5 desktop tests pass (3 existing + 2 new), clippy clean, workspace check clean.
Then: `cd /home/deb/Projects/chachka_petri && timeout 8s cargo run -p chachka-desktop`
Expected: window stays alive, no panic (exit 124 from timeout is OK).

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-desktop/src/ui/petri.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(desktop): draw organisms as cells, vesicles and colonies"
```

---

### Task 5: View menu, persistence and per-level analytics

**Files:**
- Modify: `crates/chachka-desktop/src/app.rs`
- Modify: `crates/chachka-desktop/src/ui/panels.rs`
- Modify: `crates/chachka-term/src/app.rs`
- Test: `crates/chachka-desktop/src/app.rs`

- [ ] **Step 1: Write failing tests**

Append to `app.rs` `mod tests`:

```rust
    #[test]
    fn level_and_style_strings_round_trip() {
        for level in [LifeLevel::Molecular, LifeLevel::Unicellular, LifeLevel::Multicellular] {
            assert_eq!(level_from_str(level.as_str()), level);
        }
        for style in [VisualStyle::A, VisualStyle::B, VisualStyle::C] {
            assert_eq!(style_from_str(style.as_str()), style);
        }
    }
```

- [ ] **Step 2: Run to verify failure**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-desktop level_and_style_strings_round_trip`
Expected: FAIL — `level_from_str` undefined.

- [ ] **Step 3: Implement persistence helpers and menu**

In `app.rs`, change the import to:

```rust
use chachka_core::{Command, Fidelity, LifeLevel, SpeciesSeed, VisualStyle, World, WorldConfig};
```

Add after `fn persist_layout`:

```rust
fn view_file(name: &str) -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(name)
}

#[allow(clippy::should_implement_trait)]
fn level_from_str(value: &str) -> LifeLevel {
    match value.trim() {
        "unicellular" => LifeLevel::Unicellular,
        "multicellular" => LifeLevel::Multicellular,
        _ => LifeLevel::Molecular,
    }
}

fn level_to_str(level: LifeLevel) -> &'static str {
    match level {
        LifeLevel::Molecular => "molecular",
        LifeLevel::Unicellular => "unicellular",
        LifeLevel::Multicellular => "multicellular",
    }
}

#[allow(clippy::should_implement_trait)]
fn style_from_str(value: &str) -> VisualStyle {
    match value.trim() {
        "B" => VisualStyle::B,
        "C" => VisualStyle::C,
        _ => VisualStyle::A,
    }
}

fn persist_view(level: LifeLevel, style: VisualStyle) {
    let _ = std::fs::write(view_file(".chachka_petri_level"), level_to_str(level));
    let _ = std::fs::write(view_file(".chachka_petri_style"), style.as_str());
}
```

Add fields to `App`:

```rust
    saved_level: LifeLevel,
    saved_style: VisualStyle,
```

In `App::new`, before the struct literal:

```rust
        let level = std::fs::read_to_string(view_file(".chachka_petri_level"))
            .map(|s| level_from_str(&s))
            .unwrap_or_default();
        let style = std::fs::read_to_string(view_file(".chachka_petri_style"))
            .map(|s| style_from_str(&s))
            .unwrap_or_default();
```

After `let mut world = ...` (actually after building the world in the literal), add to the `Self { ... }` literal after `saved_layout: layout,`:

```rust
            saved_level: level,
            saved_style: style,
```

After constructing `let mut app = Self { ... };`, apply the loaded settings to the world before returning:

```rust
        let _ = app.world.apply(Command::SetLevel(level));
        let _ = app.world.apply(Command::SetVisualStyle(style));
        app
```

(Replace the final `Self { ... }` expression with `let mut app = Self { ... }; ... app`.)

In `update`, inside the `View` menu after the layout radios and before `ui.separator();`, insert:

```rust
                        ui.menu_button("Уровень", |ui| {
                            let mut level = self.world.level;
                            if ui.radio_value(&mut level, LifeLevel::Molecular, "Молекулярный").changed() {
                                self.commands.push(Command::SetLevel(level));
                            }
                            if ui.radio_value(&mut level, LifeLevel::Unicellular, "Одноклеточный").changed() {
                                self.commands.push(Command::SetLevel(level));
                            }
                            if ui.radio_value(&mut level, LifeLevel::Multicellular, "Многоклеточный").changed() {
                                self.commands.push(Command::SetLevel(level));
                            }
                        });
                        ui.menu_button("Стиль", |ui| {
                            let mut style = self.world.visual_style;
                            if ui.radio_value(&mut style, VisualStyle::A, "A — simplest").changed() {
                                self.commands.push(Command::SetVisualStyle(style));
                            }
                            if ui.radio_value(&mut style, VisualStyle::B, "B — detail").changed() {
                                self.commands.push(Command::SetVisualStyle(style));
                            }
                            if ui.radio_value(&mut style, VisualStyle::C, "C — microscope").changed() {
                                self.commands.push(Command::SetVisualStyle(style));
                            }
                        });
```

After the existing layout change-detection block, add:

```rust
        let current_level = self.world.level;
        let current_style = self.world.visual_style;
        if current_level != self.saved_level || current_style != self.saved_style {
            persist_view(current_level, current_style);
            self.saved_level = current_level;
            self.saved_style = current_style;
        }
```

In `fn save`, add `persist_view(self.world.level, self.world.visual_style);`.

- [ ] **Step 4: Per-level analytics**

In `panels.rs`, replace the body of `pub fn analytics(ui: &mut Ui, app: &mut App)` with:

```rust
pub fn analytics(ui: &mut Ui, app: &mut App) {
    ui.heading("Аналитика");
    let view = app.world.view();
    ui.label(format!("Уровень: {}", view.level.as_str()));
    ui.label(format!("Стиль: {}", view.visual_style.as_str()));
    ui.label(format!("Сложность: {:.2}", view.complexity));
    ui.label(format!("Поколения: {}", view.generations));
    match view.level {
        chachka_core::LifeLevel::Molecular => {
            ui.label(format!("Молекул: {}", view.molecules.len()));
        }
        chachka_core::LifeLevel::Unicellular => {
            ui.label(format!("Клеток: {}", view.cells.len()));
        }
        chachka_core::LifeLevel::Multicellular => {
            ui.label(format!("Колоний: {}", view.colonies.len()));
        }
    }
    ui.label(format!("Особей: {}", view.population));
    ui.label(format!("Видов: {}", view.species.len()));
    ui.label(format!("t = {:.1}  T = {:.1}  pH = {:.1}",
        view.time, view.temperature, view.ph));
    ui.separator();
    for s in view.species {
        ui.horizontal(|ui| {
            ui.colored_label(egui::Color32::from_rgb(s.color[0], s.color[1], s.color[2]), "●");
            ui.label(format!("{} — {} ({})", s.name, s.population, s.id));
        });
    }
}
```

- [ ] **Step 5: Terminal indicator**

In `crates/chachka-term/src/app.rs`, inside the `let mut side = vec![ ... ];` list, add as the first line:

```rust
                Line::from(format!("Уровень: {} · Стиль {}",
                    view.level.as_str(), view.visual_style.as_str())),
```

- [ ] **Step 6: Verify and commit**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-desktop && cargo test -p chachka-core && cargo clippy -p chachka-desktop --all-targets -- -D warnings && cargo check --workspace --all-targets`
Expected: 6 desktop tests pass, 26 core tests pass, clippy clean, workspace check clean.

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-desktop/ crates/chachka-term/
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(ui): add level/style menus, persistence and analytics"
```

---

### Task 6: Full regression and documentation

**Files:**
- Modify: `README.md`

- [ ] **Step 1: Update README**

Add after the existing `## Управление` section:

```markdown
## Уровни жизни

В меню `View → Уровень` доступны molecular/unicellular/multicellular уровни,
в `View → Стиль` — три стиля отрисовки (A/B/C) активного уровня. Уровень
повышается автоматически по мере роста сложности, но его можно переключить
вручную в любую сторону. Уровень и стиль сохраняются между запусками.
Организмы рисуются как везикулы, клетки с органеллами и колонии/ткани —
не как точки.
```

- [ ] **Step 2: Full verification**

Run from `/home/deb/Projects/chachka_petri`:

```bash
cargo test --workspace
cargo bench -p chachka-core --no-run
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace --release
timeout 8s cargo run -p chachka-desktop
```

Expected: all tests pass (26 core + 6 desktop), benchmark compiles, clippy clean, release build succeeds, window opens without panic.

- [ ] **Step 3: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add README.md
git -c user.name=OpenCode -c user.email=opencode@local commit -m "docs: describe life level controls and visuals"
```

---

## Self-review notes

- **Spec coverage:** §2 answers covered (auto+manual → Task 3/5; visuals+objects+rules → Tasks 3/4; three styles → Tasks 1/5; no dots → Task 4; harmonious placement → Task 5 View menus + corner indicator). §3 layers: molecules/Gillespie and vesicles → Task 3 `step_molecules` + Task 4 vesicle drawing; unicellular chemotaxis/organelles → Task 3 `chemotaxis` + Task 4 `draw_body`; multicellular colonies → Task 3 `sync` + Task 4 `draw_colony`. §4 visuals table → Task 4. §5 UI → Task 5. §6 core contract → Tasks 1–3. §7 tests → every task + Task 6. §8 non-goals honored. §9 success criteria addressed.
- **Placeholder scan:** no TBD/TODO; every code step contains concrete code and commands.
- **Type consistency:** `LifeLevel`, `VisualStyle`, `StepEvent::LevelChanged`, `Command::SetLevel/SetVisualStyle` defined once in Task 1 and used unchanged; `Molecule`, `CellBody`, `Colony`, `ColonyKind` defined once in Task 2; `WorldView` fields from Task 2 reused in Tasks 4–5; `r#trait` convention untouched.
- **Determinism:** all new RNG use goes through `world.rng`; colony grouping uses a `Vec` scan (no randomized `HashMap` iteration); molecule seeding is index-based.
- **Risk note:** Task 3's `use rand::Rng;` in `life.rs` may be flagged by clippy; the plan explicitly says to delete it if flagged. Task 5's `App::new` restructuring must preserve the existing `saved_layout` field.
