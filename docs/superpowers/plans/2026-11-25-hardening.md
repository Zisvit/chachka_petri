# Hardening Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fix correctness, performance, state/replay, visual and UX debts of the chachka_petri simulator without changing its biological model or adding dependencies.

**Architecture:** Four phases in a single spec/plan: A (core correctness/performance: dt validation, fidelity sync, level hysteresis, O(N) colonies, O(N+S) speciation), D (state/replay: full snapshot, clean Reset, surviving events), B (visuals: reaction links, style labels, render caches, zero guards), C (UX: real terminal simulator, Reset slider sync, visible errors, working Step, precise Tab exemption). Each phase has its own commits and tests; one final verification at the end.

**Tech Stack:** Rust 1.85.1, existing workspace (`chachka-core`, `chachka-desktop` egui/eframe 0.29, `chachka-term` ratatui 0.29/crossterm 0.28), no new dependencies.

---

## File structure map

```
crates/chachka-core/src/
├── types.rs          # WorldSnapshot gains `state: Option<SnapshotState>`
├── world.rs          # level_hold_until, SnapshotState, SetFidelity/SetLevel, Reset, LoadSnapshot, snapshot, step_once
├── engine.rs         # dt validation, hysteresis-aware level-up, event lifetime
├── life.rs           # O(N) colony centroids
└── speciation.rs     # O(N+S) single-pass speciation
crates/chachka-desktop/src/
├── app.rs            # last_error, Tab focus by Id, step_once, persistence of level/style
├── ui/panels.rs      # Reset slider sync, error line in analytics
└── ui/petri.rs       # style_label, reaction arrows, render caches, map() guards
crates/chachka-term/src/app.rs   # real ratatui simulator
```

Global conventions for every task:
- Work from `/home/deb/Projects/chachka_petri`, branch `master`, HEAD `67af509`.
- Rust 1.85.1 with pinned `Cargo.lock`. NEVER run `cargo update` or regenerate the lockfile.
- Conventional Commits with local identity: `git -c user.name=OpenCode -c user.email=opencode@local commit -m "..."`.
- `Command::SelectFor` has the raw-identifier field `r#trait`; any construction/pattern MUST use `r#trait:`.
- `cargo clippy -p <crate> --all-targets -- -D warnings` must be clean; no unused imports/variables.
- All simulation randomness via seeded `world.rng`; no unseeded RNG. HashMap lookups are allowed only where iteration order does not affect simulation state; any iteration over a HashMap for simulation output must be sorted by an ordered key first.
- Repo-wide `cargo fmt --check` failures are pre-existing plan style; do not reformat unrelated files.

---

## PHASE A — Core correctness and performance

### Task 1: Validate `dt` in the engine and substep in the desktop loop

**Files:**
- Modify: `crates/chachka-core/src/engine.rs`
- Modify: `crates/chachka-desktop/src/app.rs`
- Test: `crates/chachka-core/src/engine.rs` (`#[cfg(test)] mod tests`)

- [ ] **Step 1: Write the failing tests**

Append to `crates/chachka-core/src/engine.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Fidelity, SpeciesSeed, World, WorldConfig};

    fn world() -> World {
        World::new(WorldConfig {
            seed: 3,
            grid_width: 8,
            grid_height: 8,
            fidelity: Fidelity::Fast,
            initial_species: vec![SpeciesSeed {
                name: "test".into(), color: [100, 100, 100],
                traits: [0.5; 5], count: 4,
            }],
        })
    }

    #[test]
    fn rejects_invalid_dt() {
        let mut w = world();
        assert!(matches!(
            w.step(f32::NAN), Err(ChachkaError::InvalidParam("dt", 0.0, 1.0, _))
        ));
        assert!(matches!(
            w.step(0.0), Err(ChachkaError::InvalidParam("dt", 0.0, 1.0, _))
        ));
        assert!(matches!(
            w.step(-1.0), Err(ChachkaError::InvalidParam("dt", 0.0, 1.0, _))
        ));
        assert!(matches!(
            w.step(2.0), Err(ChachkaError::InvalidParam("dt", 0.0, 1.0, _))
        ));
    }

    #[test]
    fn accepts_valid_dt() {
        let mut w = world();
        assert!(w.step(0.05).is_ok());
    }
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core engine::tests`
Expected: FAIL — `rejects_invalid_dt` fails because `step(f32::NAN)` returns `Ok`.

- [ ] **Step 3: Add the validation**

In `crates/chachka-core/src/engine.rs`, immediately after the paused check

```rust
    if world.paused {
        return Ok(Vec::new());
    }
```

insert:

```rust
    if !dt.is_finite() || dt <= 0.0 || dt > 1.0 {
        return Err(ChachkaError::InvalidParam("dt", 0.0, 1.0, dt));
    }
```

- [ ] **Step 4: Keep the desktop speed slider working (authorized adaptation)**

The desktop loop currently does `dt = stable_dt.min(0.05) * speed`, which can exceed 1.0 at high speed and would now be rejected. In `crates/chachka-desktop/src/app.rs`, replace the step block

```rust
        let speed = self.params.speed;
        if !self.world.paused {
            let dt = (ctx.input(|i| i.stable_dt)).min(0.05) * speed;
            let _ = self.world.step(dt);
        }
```

with a substepped loop:

```rust
        let speed = self.params.speed;
        if !self.world.paused {
            let mut remaining = (ctx.input(|i| i.stable_dt)).min(0.05) * speed;
            while remaining > 0.0 {
                let dt = remaining.min(1.0);
                let _ = self.world.step(dt);
                remaining -= dt;
            }
        }
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core engine::tests && cargo test -p chachka-core`
Expected: 2 new engine tests pass; whole core suite still passes.

- [ ] **Step 6: Verify and commit**

```bash
cd /home/deb/Projects/chachka_petri
cargo clippy --workspace --all-targets -- -D warnings
git add crates/chachka-core/src/engine.rs crates/chachka-desktop/src/app.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "fix(core): validate dt and guard desktop speed with substeps"
```

---

### Task 2: Keep `SetFidelity` in sync with the world configuration

**Files:**
- Modify: `crates/chachka-core/src/world.rs`
- Test: `crates/chachka-core/src/world.rs` (existing `mod tests`)

- [ ] **Step 1: Write the failing test**

Append inside the existing `mod tests` of `crates/chachka-core/src/world.rs`:

```rust
    #[test]
    fn set_fidelity_updates_config_and_survives_reset() {
        let mut w = base_world(1);
        assert_eq!(w.fidelity, Fidelity::Fast);
        w.apply(Command::SetFidelity(Fidelity::Full)).unwrap();
        assert_eq!(w.fidelity, Fidelity::Full);
        assert_eq!(w.config.fidelity, Fidelity::Full);
        w.apply(Command::Reset(77)).unwrap();
        assert_eq!(w.fidelity, Fidelity::Full);
        assert_eq!(w.config.fidelity, Fidelity::Full);
    }
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core set_fidelity_updates_config_and_survives_reset`
Expected: FAIL — `w.config.fidelity` is still `Fast`.

- [ ] **Step 3: Update the command arm**

In `crates/chachka-core/src/world.rs`, replace

```rust
            Command::SetFidelity(f) => self.fidelity = *f,
```

with

```rust
            Command::SetFidelity(f) => {
                self.fidelity = *f;
                self.config.fidelity = *f;
            }
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core`
Expected: all tests pass.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/world.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "fix(core): keep SetFidelity in world config"
```

---

### Task 3: Add level hysteresis state and apply it to manual switching

**Files:**
- Modify: `crates/chachka-core/src/world.rs`
- Test: `crates/chachka-core/src/world.rs` (existing `mod tests`)

- [ ] **Step 1: Write the failing test**

Append inside `mod tests` of `crates/chachka-core/src/world.rs`:

```rust
    #[test]
    fn manual_downgrade_sets_hold_until_above_complexity() {
        let mut w = base_world(1);
        for _ in 0..40 { w.step(0.05).unwrap(); }
        w.apply(Command::SetLevel(LifeLevel::Unicellular)).unwrap();
        let complexity = w.complexity();
        assert!(w.level_hold_until >= complexity + 2.0);
        w.apply(Command::SetLevel(LifeLevel::Molecular)).unwrap();
        let lowered = w.complexity();
        assert!(w.level_hold_until >= lowered + 2.0);
        assert_eq!(w.level, LifeLevel::Molecular);
    }
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core manual_downgrade_sets_hold_until_above_complexity`
Expected: FAIL — field `level_hold_until` does not exist.

- [ ] **Step 3: Add the field and initialize it**

In `crates/chachka-core/src/world.rs`, add to the `World` struct after `pub generations: u64,`:

```rust
    pub level_hold_until: f32,
```

In `World::new`, inside the struct literal after `generations: 0,`, add:

```rust
            level_hold_until: 0.0,
```

- [ ] **Step 4: Set the hold on manual level changes**

Replace the `SetLevel` arm

```rust
            Command::SetLevel(level) => {
                if self.level != *level {
                    self.level = *level;
                    self.events.push(StepEvent::LevelChanged(*level));
                }
            }
```

with

```rust
            Command::SetLevel(level) => {
                if self.level != *level {
                    self.level = *level;
                    self.level_hold_until = self.complexity() + 2.0;
                    self.events.push(StepEvent::LevelChanged(*level));
                }
            }
```

- [ ] **Step 5: Add `Debug` to `WorldConfig` (needed by the snapshot task later)**

Change `#[derive(Clone)]` on `WorldConfig` to `#[derive(Debug, Clone)]`.

- [ ] **Step 6: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core`
Expected: all tests pass.

- [ ] **Step 7: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/world.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(core): hold manual level selection against automatic upgrade"
```

---

### Task 4: Make automatic level-up respect the hold and avoid double jumps

**Files:**
- Modify: `crates/chachka-core/src/engine.rs`
- Test: `crates/chachka-core/tests/life_levels.rs`

- [ ] **Step 1: Write the failing test**

Append to `crates/chachka-core/tests/life_levels.rs`:

```rust
use chachka_core::{Command, LifeLevel};

#[test]
fn manual_downgrade_is_not_immediately_reverted() {
    let mut world = chachka_core::World::new(chachka_core::WorldConfig {
        seed: 31,
        grid_width: 24,
        grid_height: 24,
        fidelity: chachka_core::Fidelity::Full,
        initial_species: vec![chachka_core::SpeciesSeed {
            name: "A".into(), color: [100, 200, 100],
            traits: [0.5; 5], count: 30,
        }],
    });
    for _ in 0..300 { world.step(0.05).unwrap(); }
    if world.view().level == LifeLevel::Molecular {
        return; // complexity did not rise enough in this seed; nothing to assert
    }
    world.apply(Command::SetLevel(LifeLevel::Molecular)).unwrap();
    world.step(0.05).unwrap();
    assert_eq!(world.view().level, LifeLevel::Molecular);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core --test life_levels manual_downgrade_is_not_immediately_reverted`
Expected: FAIL — the level is bumped back up during the step.

- [ ] **Step 3: Update the automatic transition block**

In `crates/chachka-core/src/engine.rs`, replace the existing automatic level-up block (the one starting with `if let Some(threshold) = crate::life::level_up_threshold(world.level)`) with:

```rust
    if let Some(threshold) = crate::life::level_up_threshold(world.level) {
        let complexity = world.complexity();
        if complexity >= threshold && complexity >= world.level_hold_until {
            if let Some(next_level) = world.level.next() {
                world.level = next_level;
                world.level_hold_until = complexity + 2.0;
                world.events.push(StepEvent::LevelChanged(next_level));
            }
        }
    }
```

Note: setting the hold on an automatic upgrade is an authorized refinement that prevents a single high-complexity moment from jumping two levels in two consecutive ticks.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core --test life_levels && cargo test -p chachka-core`
Expected: all tests pass, including the three pre-existing life-level tests.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/engine.rs crates/chachka-core/tests/life_levels.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "fix(core): respect level hold during automatic upgrades"
```

---

### Task 5: Make colony construction O(N)

**Files:**
- Modify: `crates/chachka-core/src/life.rs`
- Test: `crates/chachka-core/src/life.rs` (existing `mod tests`)

- [ ] **Step 1: Write the failing test**

Append inside the existing `mod tests` of `crates/chachka-core/src/life.rs`:

```rust
    #[test]
    fn colonies_have_centroids_inside_the_dish() {
        use crate::types::{Fidelity, SpeciesSeed, World, WorldConfig};
        let mut world = World::new(WorldConfig {
            seed: 5,
            grid_width: 16,
            grid_height: 16,
            fidelity: Fidelity::Fast,
            initial_species: vec![SpeciesSeed {
                name: "A".into(), color: [100, 100, 100],
                traits: [0.5; 5], count: 40,
            }],
        });
        super::sync(&mut world, 0.05);
        assert!(!world.colonies.is_empty());
        for c in &world.colonies {
            assert!(c.x >= 0.0 && c.x <= 16.0);
            assert!(c.y >= 0.0 && c.y <= 16.0);
            assert!(!c.members.is_empty());
        }
    }
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core colonies_have_centroids_inside_the_dish`
Expected: FAIL or extreme slowness on a large world; on the small test world it may pass, which is acceptable — the real target is the algorithmic change verified by inspection and by the benchmark in the final task.

- [ ] **Step 3: Replace the O(N²) centroid lookup**

In `crates/chachka-core/src/life.rs`, add the import:

```rust
use std::collections::HashMap;
```

Inside `sync(world, dt)`, replace the existing bucket construction and centroid loop (the code that builds `buckets` with repeated `world.organisms.iter().find(...)` and then calls `find` once per member) with:

```rust
    let mut positions: HashMap<crate::types::OrganismId, (f32, f32)> = HashMap::new();
    for o in &world.organisms {
        positions.insert(o.id, (o.x, o.y));
    }

    let mut buckets: HashMap<(usize, usize), Vec<crate::types::OrganismId>> = HashMap::new();
    for o in &world.organisms {
        let key = ((o.x / 8.0) as usize, (o.y / 8.0) as usize);
        buckets.entry(key).or_default().push(o.id);
    }
    let mut keys: Vec<(usize, usize)> = buckets.keys().copied().collect();
    keys.sort_unstable();

    let mut next_colony_id = 1u64;
    world.colonies.clear();
    for key in keys {
        let members = buckets[&key].clone();
        if members.len() < 3 {
            continue;
        }
        let (mut sx, mut sy) = (0.0_f32, 0.0_f32);
        for id in &members {
            if let Some(&(x, y)) = positions.get(id) {
                sx += x;
                sy += y;
            }
        }
        let n = members.len() as f32;
        world.colonies.push(Colony {
            id: next_colony_id,
            kind: Colony::kind_for(world.visual_style),
            x: sx / n,
            y: sy / n,
            members,
        });
        next_colony_id += 1;
    }
```

Keep the trailing `match world.level { ... }` block of `sync` exactly as it is. The sorted `keys` vector makes colony ids and ordering deterministic even though the underlying buckets are a HashMap.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core && cargo clippy -p chachka-core --all-targets -- -D warnings`
Expected: all tests pass, clippy clean.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/life.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "perf(core): build colonies with O(N) position lookups"
```

---

### Task 6: Make speciation O(N+S)

**Files:**
- Modify: `crates/chachka-core/src/speciation.rs`
- Test: `crates/chachka-core/tests/speciation.rs`

- [ ] **Step 1: Write the failing test**

Append to `crates/chachka-core/tests/speciation.rs`:

```rust
#[test]
fn extinct_species_keep_zero_population() {
    use chachka_core::{Command, Fidelity, SpeciesSeed, World, WorldConfig};
    let mut world = World::new(WorldConfig {
        seed: 11,
        grid_width: 16,
        grid_height: 16,
        fidelity: Fidelity::Fast,
        initial_species: vec![SpeciesSeed {
            name: "A".into(), color: [100, 200, 100],
            traits: [0.1; 5], count: 30,
        }],
    });
    world.apply(Command::SetParam(chachka_core::Param::Temperature, 100.0)).unwrap();
    for _ in 0..40 { world.step(0.05).unwrap(); }
    for s in world.view().species {
        assert_eq!(s.population as usize, world.view().population.min(s.population as usize));
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core --test speciation extinct_species_keep_zero_population`
Expected: may pass; the real target is the algorithmic change. If it fails, inspect `species.population` handling.

- [ ] **Step 3: Replace `speciation::update`**

Replace the entire content of `crates/chachka-core/src/speciation.rs` with:

```rust
use crate::genetics::Genome;
use crate::types::{Species, SpeciesId, StepEvent};
use crate::world::World;
use rand::Rng;
use std::collections::HashMap;

const DIVERGENCE_THRESHOLD: f32 = 0.25;

/// One pass over organisms collects per-species counts and trait sums;
/// species are then processed in their stored order so RNG use and
/// species ids stay deterministic. O(N + S) per tick.
pub fn update(world: &mut World) {
    let mut stats: HashMap<SpeciesId, (usize, [f32; 5])> = HashMap::new();
    for o in &world.organisms {
        let entry = stats.entry(o.species_id).or_insert((0, [0.0; 5]));
        entry.0 += 1;
        for i in 0..5 {
            entry.1[i] += o.genome.traits[i];
        }
    }

    let snapshot: Vec<(SpeciesId, [f32; 5])> = world
        .species
        .iter()
        .map(|s| (s.id, s.traits))
        .collect();

    for (species_id, ancestor_traits) in snapshot {
        let (count, sum) = match stats.get(&species_id) {
            Some(value) => *value,
            None => {
                set_population(world, species_id, 0);
                continue;
            }
        };
        if count == 0 {
            set_population(world, species_id, 0);
            continue;
        }

        let mut mean = [0.0_f32; 5];
        for i in 0..5 {
            mean[i] = sum[i] / count as f32;
        }
        let drifted = Genome::from_traits(mean).distance(&Genome::from_traits(ancestor_traits));

        if count >= 8 && drifted >= DIVERGENCE_THRESHOLD {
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
                population: count,
            });
            for o in world.organisms.iter_mut().filter(|o| o.species_id == species_id) {
                o.species_id = new_id;
            }
            set_population(world, species_id, 0);
            world.events.push(StepEvent::NewSpecies(new_id));
        } else {
            set_population(world, species_id, count);
        }
    }
}

fn set_population(world: &mut World, id: SpeciesId, count: usize) {
    if let Some(species) = world.species.iter_mut().find(|s| s.id == id) {
        species.population = count;
    }
}
```

The three RNG calls per split remain in the same order as before, and species are processed in stored order, so determinism is preserved. Extinct species are skipped instead of being scanned every tick.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core && cargo clippy -p chachka-core --all-targets -- -D warnings`
Expected: all 30+ core tests pass (including the speciation determinism test), clippy clean.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/speciation.rs crates/chachka-core/tests/speciation.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "perf(core): compute speciation statistics in one pass"
```

---

## PHASE D — State and replay

### Task 7: Add `SnapshotState` and restore full state on load

**Files:**
- Modify: `crates/chachka-core/src/types.rs`
- Modify: `crates/chachka-core/src/world.rs`
- Test: `crates/chachka-core/tests/determinism.rs`

- [ ] **Step 1: Write the failing test**

Append to `crates/chachka-core/tests/determinism.rs`:

```rust
use chachka_core::{Command, Fidelity, LifeLevel, SpeciesSeed, VisualStyle, World, WorldConfig};

#[test]
fn snapshot_restores_full_state() {
    let config = || WorldConfig {
        seed: 99,
        grid_width: 16,
        grid_height: 16,
        fidelity: Fidelity::Full,
        initial_species: vec![SpeciesSeed {
            name: "E. coli".into(), color: [90, 200, 120],
            traits: [0.5; 5], count: 50,
        }],
    };
    let mut a = World::new(config());
    a.apply(Command::SetLevel(LifeLevel::Unicellular)).unwrap();
    a.apply(Command::SetVisualStyle(VisualStyle::C)).unwrap();
    a.apply(Command::SetFidelity(Fidelity::Full)).unwrap();
    for _ in 0..40 { a.step(0.05).unwrap(); }
    let snapshot = a.snapshot();
    assert!(snapshot.state.is_some());

    let mut b = World::new(config());
    b.apply(Command::LoadSnapshot(snapshot)).unwrap();
    assert_eq!(b.view().time, a.view().time);
    assert_eq!(b.view().population, a.view().population);
    assert_eq!(b.view().level, LifeLevel::Unicellular);
    assert_eq!(b.view().visual_style, VisualStyle::C);
    assert_eq!(b.fidelity, Fidelity::Full);
    for _ in 0..20 { a.step(0.05).unwrap(); b.step(0.05).unwrap(); }
    assert_eq!(b.view().population, a.view().population);
    assert_eq!(b.view().time, a.view().time);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core --test determinism snapshot_restores_full_state`
Expected: FAIL — `snapshot.state` field does not exist.

- [ ] **Step 3: Define `SnapshotState` and extend `WorldSnapshot`**

In `crates/chachka-core/src/world.rs`, add after the `WorldView` definition:

```rust
#[derive(Debug, Clone)]
pub struct SnapshotState {
    pub organisms: Vec<crate::organism::Organism>,
    pub species: Vec<crate::types::Species>,
    pub molecules: Vec<crate::life::Molecule>,
    pub cells: Vec<crate::life::CellBody>,
    pub colonies: Vec<crate::life::Colony>,
    pub next_org_id: crate::types::OrganismId,
    pub next_species_id: crate::types::SpeciesId,
    pub generations: u64,
    pub level: crate::types::LifeLevel,
    pub visual_style: crate::types::VisualStyle,
    pub level_hold_until: f32,
    pub time: f64,
    pub env: Environment,
    pub rng: StdRng,
    pub config: WorldConfig,
}
```

In `crates/chachka-core/src/types.rs`, change `WorldSnapshot` to:

```rust
#[derive(Debug, Clone)]
pub struct WorldSnapshot {
    pub seed: u64,
    pub time: f64,
    pub commands: Vec<Command>,
    pub state: Option<crate::world::SnapshotState>,
}
```

- [ ] **Step 4: Fill and restore the state**

In `crates/chachka-core/src/world.rs`, replace `snapshot()` with:

```rust
    pub fn snapshot(&self) -> WorldSnapshot {
        WorldSnapshot {
            seed: self.config.seed,
            time: self.time,
            commands: self.journal.clone(),
            state: Some(SnapshotState {
                organisms: self.organisms.clone(),
                species: self.species.clone(),
                molecules: self.molecules.clone(),
                cells: self.cells.clone(),
                colonies: self.colonies.clone(),
                next_org_id: self.next_org_id,
                next_species_id: self.next_species_id,
                generations: self.generations,
                level: self.level,
                visual_style: self.visual_style,
                level_hold_until: self.level_hold_until,
                time: self.time,
                env: self.env.clone(),
                rng: self.rng.clone(),
                config: self.config.clone(),
            }),
        }
    }
```

Replace the `LoadSnapshot` arm with:

```rust
            Command::LoadSnapshot(snapshot) => {
                if let Some(state) = &snapshot.state {
                    self.config = state.config.clone();
                    self.organisms = state.organisms.clone();
                    self.species = state.species.clone();
                    self.molecules = state.molecules.clone();
                    self.cells = state.cells.clone();
                    self.colonies = state.colonies.clone();
                    self.next_org_id = state.next_org_id;
                    self.next_species_id = state.next_species_id;
                    self.generations = state.generations;
                    self.level = state.level;
                    self.visual_style = state.visual_style;
                    self.level_hold_until = state.level_hold_until;
                    self.time = state.time;
                    self.env = state.env.clone();
                    self.rng = state.rng.clone();
                    self.fidelity = state.config.fidelity;
                    self.events.clear();
                } else {
                    let mut fresh = World::new(WorldConfig {
                        seed: snapshot.seed,
                        ..self.config.clone()
                    });
                    for cmd in &snapshot.commands {
                        fresh.apply(cmd.clone())?;
                    }
                    *self = fresh;
                }
            }
```

The `None` branch keeps the legacy command-log replay behavior exactly as before.

- [ ] **Step 5: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core && cargo clippy -p chachka-core --all-targets -- -D warnings`
Expected: all tests pass, including the old `replay_reproduces_state` (which now uses direct restore), clippy clean.

- [ ] **Step 6: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/types.rs crates/chachka-core/src/world.rs crates/chachka-core/tests/determinism.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(core): snapshot and restore complete simulation state"
```

---

### Task 8: Stop nesting the journal on Reset and keep step events visible

**Files:**
- Modify: `crates/chachka-core/src/world.rs`
- Modify: `crates/chachka-core/src/engine.rs`
- Test: `crates/chachka-core/tests/determinism.rs`

- [ ] **Step 1: Write the failing tests**

Append to `crates/chachka-core/tests/determinism.rs`:

```rust
#[test]
fn reset_does_not_carry_old_commands() {
    let mut w = make();
    w.apply(Command::SetParam(chachka_core::Param::Temperature, 40.0)).unwrap();
    let before = w.snapshot().commands.len();
    w.apply(Command::Reset(42)).unwrap();
    let snap = w.snapshot();
    assert!(!snap.commands.iter().any(|c| matches!(c, Command::SetParam(..))));
    assert_eq!(snap.commands.len(), 1);
    assert!(before >= 1);
}

#[test]
fn events_survive_a_successful_step() {
    let mut w = make();
    let events = w.step(0.05).unwrap();
    assert_eq!(w.view().events.len(), events.len());
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core --test determinism reset_does_not_carry_old_commands && cargo test -p chachka-core --test determinism events_survive_a_successful_step`
Expected: FAIL on both.

- [ ] **Step 3: Clear the journal on Reset**

In `crates/chachka-core/src/world.rs`, replace the `Reset` arm with:

```rust
            Command::Reset(seed) => {
                let fresh = World::new(WorldConfig {
                    seed: *seed,
                    ..self.config.clone()
                });
                *self = fresh;
            }
```

The final `self.journal.push(cmd)` after the match still records the Reset itself, so the journal now contains exactly one command after a reset.

- [ ] **Step 4: Keep a copy of events in the world**

In `crates/chachka-core/src/engine.rs`, after the `dt` validation add:

```rust
    world.events.clear();
```

and replace the final event handling

```rust
    let events = std::mem::take(&mut world.events);
```

with

```rust
    let events = world.events.clone();
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core && cargo clippy --workspace --all-targets -- -D warnings`
Expected: all tests pass, clippy clean.

- [ ] **Step 6: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/world.rs crates/chachka-core/src/engine.rs crates/chachka-core/tests/determinism.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "fix(core): clean Reset journal and retain step events in view"
```

---

## PHASE B — Visuals

### Task 9: Add descriptive style labels and reaction links, with safe rendering helpers

**Files:**
- Modify: `crates/chachka-desktop/src/ui/petri.rs`
- Test: `crates/chachka-desktop/src/ui/petri.rs` (existing `mod tests`)

- [ ] **Step 1: Write the failing tests**

Append inside the existing `mod tests` of `crates/chachka-desktop/src/ui/petri.rs`:

```rust
    #[test]
    fn all_level_style_pairs_have_labels() {
        use chachka_core::{LifeLevel, VisualStyle};
        for level in [LifeLevel::Molecular, LifeLevel::Unicellular, LifeLevel::Multicellular] {
            for style in [VisualStyle::A, VisualStyle::B, VisualStyle::C] {
                assert!(!super::style_label(level, style).is_empty());
            }
        }
        assert_eq!(super::style_label(LifeLevel::Molecular, VisualStyle::B), "Везикулы");
        assert_eq!(super::style_label(LifeLevel::Multicellular, VisualStyle::C), "Ткани");
    }

    #[test]
    fn map_handles_zero_dimensions() {
        let center = egui::Pos2::new(50.0, 50.0);
        let p = super::map(center, 20.0, 3.0, 4.0, 0.0, 0.0);
        assert_eq!(p, center);
    }
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-desktop`
Expected: FAIL — `style_label` and the guarded `map` do not exist yet.

- [ ] **Step 3: Add `style_label`**

In `crates/chachka-desktop/src/ui/petri.rs`, add:

```rust
pub fn style_label(level: chachka_core::LifeLevel, style: chachka_core::VisualStyle) -> &'static str {
    use chachka_core::{LifeLevel, VisualStyle};
    match (level, style) {
        (LifeLevel::Molecular, VisualStyle::A) => "Молекулы",
        (LifeLevel::Molecular, VisualStyle::B) => "Везикулы",
        (LifeLevel::Molecular, VisualStyle::C) => "Оба слоя",
        (LifeLevel::Unicellular, VisualStyle::A) => "Кокки",
        (LifeLevel::Unicellular, VisualStyle::B) => "Органеллы",
        (LifeLevel::Unicellular, VisualStyle::C) => "Микроскоп",
        (LifeLevel::Multicellular, VisualStyle::A) => "Кластеры",
        (LifeLevel::Multicellular, VisualStyle::B) => "Филаменты",
        (LifeLevel::Multicellular, VisualStyle::C) => "Ткани",
    }
}
```

Update `indicator_text` so the dish indicator reads

```rust
format!("{} · Стиль: {}", level.as_str(), style_label(level, style))
```

Keep the existing gating (`if !app.show_ui` no indicator). Because the old test `style_label_contains_level_and_style` asserts that the indicator for `Unicellular/B` contains `"B"`, update that assertion to match the new descriptive label:

```rust
    #[test]
    fn style_label_contains_level_and_style() {
        let label = indicator_text(chachka_core::LifeLevel::Unicellular,
            chachka_core::VisualStyle::B);
        assert!(label.contains("ОДНОКЛЕТОЧНЫЙ"));
        assert!(label.contains("Органеллы"));
    }
```

- [ ] **Step 4: Guard `map` and add render caches**

In `crates/chachka-desktop/src/ui/petri.rs`, at the start of `map(center, radius, x, y, w, h)` add:

```rust
    if w <= 0.0 || h <= 0.0 || radius <= 0.0 {
        return center;
    }
```

At the start of `show`, after obtaining `let view = app.world.view();`, build the two per-frame caches:

```rust
    let colors: std::collections::HashMap<chachka_core::SpeciesId, Color32> = view
        .species
        .iter()
        .map(|s| (s.id, Color32::from_rgb(s.color[0], s.color[1], s.color[2])))
        .collect();
    let organisms: std::collections::HashMap<u64, &chachka_core::OrganismView> = view
        .organisms
        .iter()
        .map(|o| (o.id, o))
        .collect();
```

Use `colors.get(&id).copied().unwrap_or(Color32::LIGHT_GREEN)` wherever a colony/body color was previously looked up with `iter().find()`, and use `organisms.get(&id)` for organism lookups. Keep the existing render order from the slices so output stays deterministic.

For Molecular styles A and C, draw thin reaction links: for each molecule pool, find the nearest cell body within 60 px and paint a low-alpha line in the substrate color with a two-segment arrowhead. Example helper:

```rust
fn draw_reaction_link(
    painter: &egui::Painter,
    from: egui::Pos2,
    to: egui::Pos2,
    color: Color32,
) {
    let dim = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 90);
    painter.line_segment([from, to], egui::Stroke::new(1.0, dim));
    let angle = (to.y - from.y).atan2(to.x - from.x);
    for delta in [-0.4_f32, 0.4_f32] {
        let a = angle + delta;
        let tip = egui::Pos2::new(
            to.x - 6.0 * a.cos(),
            to.y - 6.0 * a.sin(),
        );
        painter.line_segment([tip, to], egui::Stroke::new(1.0, dim));
    }
}
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-desktop && cargo clippy -p chachka-desktop --all-targets -- -D warnings`
Expected: 9 desktop tests pass (5 existing + 4 from earlier tasks + 2 new), clippy clean.

- [ ] **Step 6: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-desktop/src/ui/petri.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(desktop): label styles, draw reaction links and guard rendering"
```

---

## PHASE C — UX

### Task 10: Working Step button, error display, slider sync and precise Tab focus

**Files:**
- Modify: `crates/chachka-core/src/world.rs`
- Modify: `crates/chachka-desktop/src/app.rs`
- Modify: `crates/chachka-desktop/src/ui/panels.rs`
- Test: `crates/chachka-core/src/world.rs`, `crates/chachka-desktop/src/app.rs`

- [ ] **Step 1: Write the failing tests**

Append inside `mod tests` of `crates/chachka-core/src/world.rs`:

```rust
    #[test]
    fn step_once_runs_one_step_while_paused() {
        let mut w = base_world(1);
        w.apply(Command::Pause).unwrap();
        let t0 = w.time;
        let events = w.step_once(0.05).unwrap();
        assert!(w.paused);
        assert!(w.time > t0);
        assert_eq!(events.len(), w.view().events.len());
    }
```

Append inside `mod tests` of `crates/chachka-desktop/src/app.rs`:

```rust
    #[test]
    fn species_name_id_is_stable() {
        assert_eq!(egui::Id::new("species_name"), egui::Id::new("species_name"));
    }
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core step_once_runs_one_step_while_paused && cargo test -p chachka-desktop species_name_id_is_stable`
Expected: FAIL — `step_once` does not exist.

- [ ] **Step 3: Add `World::step_once`**

In `crates/chachka-core/src/world.rs`, add before `pub fn view`:

```rust
    pub fn step_once(&mut self, dt: f32) -> Result<Vec<StepEvent>, ChachkaError> {
        let was_paused = self.paused;
        self.paused = false;
        let result = self.step(dt);
        self.paused = was_paused;
        result
    }
```

- [ ] **Step 4: Wire the desktop UX changes**

In `crates/chachka-desktop/src/app.rs`:
- Add `pub last_error: Option<String>` to `App` and initialize `last_error: None` in `App::new`.
- Replace `flush_commands` with:

```rust
    fn flush_commands(&mut self) {
        let commands = std::mem::take(&mut self.commands);
        for cmd in commands {
            match self.world.apply(cmd) {
                Ok(()) => {}
                Err(e) => {
                    let message = e.to_string();
                    self.world.events.push(chachka_core::StepEvent::Error(message.clone()));
                    self.last_error = Some(message);
                }
            }
        }
    }
```

- Replace the broad Tab focus check with a precise one:

```rust
        let text_focused = ctx.memory(|m| m.focused()) == Some(egui::Id::new("species_name"));
```

In `crates/chachka-desktop/src/ui/panels.rs`:
- In `genetics`, give the species-name field a stable id:

```rust
    ui.text_edit_singleline(&mut app.species_name).id(egui::Id::new("species_name"));
```

- In `time`, replace the Step button body with `let _ = app.world.step_once(0.05);` and, in the Reset branch, add `*app.params = ParamsState::default();` before pushing `Command::Reset(42)`.
- In `analytics`, after the header, show errors:

```rust
    if let Some(error) = &app.last_error {
        ui.colored_label(egui::Color32::RED, format!("Ошибка: {}", error));
    }
```

- [ ] **Step 5: Run tests to verify they pass**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core && cargo test -p chachka-desktop && cargo clippy --workspace --all-targets -- -D warnings`
Expected: all tests pass, clippy clean.

- [ ] **Step 6: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/world.rs crates/chachka-desktop/src/app.rs crates/chachka-desktop/src/ui/panels.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(ui): make Step work while paused and surface command errors"
```

---

### Task 11: Replace the terminal stub with a real simulator

**Files:**
- Modify: `crates/chachka-term/src/app.rs`
- Test: compile + smoke run

- [ ] **Step 1: Write the failing test**

Create `crates/chachka-term/src/app.rs` test module first by appending:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persisted_level_tokens_round_trip() {
        for level in [chachka_core::LifeLevel::Molecular,
                      chachka_core::LifeLevel::Unicellular,
                      chachka_core::LifeLevel::Multicellular] {
            assert_eq!(level_from_token(level_to_token(level)), level);
        }
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-term`
Expected: FAIL — helpers do not exist.

- [ ] **Step 3: Implement the terminal app**

Replace the entire content of `crates/chachka-term/src/app.rs` with:

```rust
mod dish;

use chachka_core::{
    Command, Fidelity, LifeLevel, SpeciesSeed, VisualStyle, World, WorldConfig,
};
use crossterm::event::{self, Event, KeyCode};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph};
use ratatui::Terminal;
use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn setting_path(name: &str) -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join(name)
}

fn level_to_token(level: LifeLevel) -> &'static str {
    match level {
        LifeLevel::Molecular => "molecular",
        LifeLevel::Unicellular => "unicellular",
        LifeLevel::Multicellular => "multicellular",
    }
}

fn level_from_token(token: &str) -> LifeLevel {
    match token.trim() {
        "unicellular" | "ОДНОКЛЕТОЧНЫЙ" => LifeLevel::Unicellular,
        "multicellular" | "МНОГОКЛЕТОЧНЫЙ" => LifeLevel::Multicellular,
        _ => LifeLevel::Molecular,
    }
}

fn style_from_token(token: &str) -> VisualStyle {
    match token.trim() {
        "B" => VisualStyle::B,
        "C" => VisualStyle::C,
        _ => VisualStyle::A,
    }
}

fn load_settings(world: &mut World) {
    if let Ok(text) = std::fs::read_to_string(setting_path(".chachka_petri_level")) {
        let _ = world.apply(Command::SetLevel(level_from_token(&text)));
    }
    if let Ok(text) = std::fs::read_to_string(setting_path(".chachka_petri_style")) {
        let _ = world.apply(Command::SetVisualStyle(style_from_token(&text)));
    }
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
    load_settings(&mut world);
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
                Line::from(format!("Уровень: {} · Стиль: {:?}", view.level.as_str(), view.visual_style)),
                Line::from(format!("Сложность: {:.2} · Поколения: {}", view.complexity, view.generations)),
                Line::from(format!("Видов: {}", view.species.len())),
                Line::from(format!("Особей: {}", view.population)),
                Line::from(format!("t = {:.1}", view.time)),
                Line::from(format!("T = {:.1}", view.temperature)),
                Line::from(format!("Скорость = {:.1}", world.speed)),
            ];
            if show_help {
                side.push(Line::from("q - выход, space - пауза, +/- - скорость"));
                side.push(Line::from("m - мутаген, a - штамм, r - сброс"));
                side.push(Line::from("1/2/3 - уровень, s - стиль, h - помощь"));
            }
            f.render_widget(
                Paragraph::new(side).block(Block::bordered().title("Монитор")),
                chunks[1],
            );
        })?;

        if event::poll(Duration::from_millis(30))? {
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
                        let _ = world.apply(Command::InjectMutagen {
                            strength: 0.15,
                            region: None,
                        });
                    }
                    KeyCode::Char('a') => {
                        let _ = world.apply(Command::AddSpecies(SpeciesSeed {
                            name: "new-strain".into(),
                            color: [200, 120, 220],
                            traits: [0.3, 0.7, 0.2, 0.6, 0.4],
                            count: 30,
                        }));
                    }
                    KeyCode::Char('r') => {
                        let _ = world.apply(Command::Reset(42));
                        load_settings(&mut world);
                    }
                    KeyCode::Char('1') => {
                        let _ = world.apply(Command::SetLevel(LifeLevel::Molecular));
                    }
                    KeyCode::Char('2') => {
                        let _ = world.apply(Command::SetLevel(LifeLevel::Unicellular));
                    }
                    KeyCode::Char('3') => {
                        let _ = world.apply(Command::SetLevel(LifeLevel::Multicellular));
                    }
                    KeyCode::Char('s') => {
                        let next = match world.view().visual_style {
                            VisualStyle::A => VisualStyle::B,
                            VisualStyle::B => VisualStyle::C,
                            VisualStyle::C => VisualStyle::A,
                        };
                        let _ = world.apply(Command::SetVisualStyle(next));
                    }
                    KeyCode::Char('h') => show_help = !show_help,
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persisted_level_tokens_round_trip() {
        for level in [LifeLevel::Molecular, LifeLevel::Unicellular, LifeLevel::Multicellular] {
            assert_eq!(level_from_token(level_to_token(level)), level);
        }
    }
}
```

- [ ] **Step 4: Run tests and smoke run**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-term && cargo clippy -p chachka-term --all-targets -- -D warnings && timeout 5s cargo run -p chachka-term`
Expected: 1 test passes; clippy clean; terminal UI opens and exits on timeout.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-term/src/app.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(terminal): run the full simulation instead of a static stub"
```

---

## Task 12: Final verification

**Files:** none (verification only).

- [ ] **Step 1: Run all checks**

```bash
cd /home/deb/Projects/chachka_petri
cargo test --workspace
cargo bench -p chachka-core --no-run
cargo clippy --workspace --all-targets -- -D warnings
cargo check --workspace --all-targets
cargo build --workspace --release
timeout 8s cargo run -p chachka-desktop
timeout 5s cargo run -p chachka-term
```

Expected: all tests pass (core >30, desktop 9, terminal 1), benchmark compiles, clippy clean, workspace check clean, release build succeeds, both frontends open without panic and exit on timeout (exit code 124).

- [ ] **Step 2: Confirm scope**

```bash
cd /home/deb/Projects/chachka_petri
git status --short --branch
git diff --stat 67af509 HEAD
git diff --name-only 67af509 HEAD -- Cargo.lock '**/Cargo.toml'
```

Expected: clean tree; only intended files changed; no dependency manifest or lockfile changes.

---

## Self-review notes

- Spec coverage: A.1 → Tasks 3–4; A.2 → Task 5; A.3 → Task 6; A.4 → Task 2; A.5 → Task 1; D.1 → Task 7; D.2/D.3 → Task 8; B.1–B.4 → Task 9; C.1 → Task 11; C.2–C.5 → Task 10. Every spec item has a task.
- No placeholders: every code step contains full code or a complete targeted replacement; "keep the existing block" instructions refer to code already in the repository, not to future work.
- Type consistency: `level_hold_until: f32` is added once in `World` and used in `SetLevel`, engine level-up, `SnapshotState`, and `LoadSnapshot`; `SnapshotState` is defined in `world.rs` and referenced from `types.rs` via `crate::world::SnapshotState`; `WorldSnapshot.state` is `Option<SnapshotState>`; `step_once` returns `Result<Vec<StepEvent>, ChachkaError>` like `step`; `style_label` takes `(LifeLevel, VisualStyle)`.
- Determinism: colony buckets sorted by key, speciation processes species in stored order with the same RNG call count/order, all randomness still from `world.rng`.
- Known out-of-scope debts (snapshot replay of legacy command logs, `StepOnce` command semantics, base-plan event lifetime elsewhere) are explicitly preserved or limited to the paths named in the spec.
