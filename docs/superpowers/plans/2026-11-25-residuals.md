# Residuals Closure Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Close all accepted residual defects and technical debt from the hardening cycle: defensive core API behavior, real one-step command semantics, UI/state polish, formatting, and documentation.

**Architecture:** All changes stay inside the existing three-crate workspace. The core gets defensive `Result`-returning helpers and exact command semantics; frontends consume those changes without gaining new dependencies. A final formatting commit and a documentation commit are deliberately separated so behavior changes remain reviewable.

**Tech Stack:** Rust 1.85.1, Cargo workspace, `chachka-core`, `chachka-desktop` (egui/eframe 0.29), `chachka-term` (ratatui 0.29). Pinned `Cargo.lock` — never run `cargo update`.

---

## File structure map

```text
/home/deb/Projects/chachka_petri/
├── crates/chachka-core/src/
│   ├── physics.rs      # add_substrate validation + Result
│   ├── genetics.rs     # mutate strength sanitization
│   ├── organism.rs     # try_divide alive guard
│   ├── ecology.rs      # propagate substrate Result
│   ├── life.rs         # propagate substrate Result from sync
│   ├── engine.rs       # propagate ecology/life Results
│   └── world.rs        # InjectMutagen validation + StepOnce semantics
├── crates/chachka-core/tests/
│   └── residuals.rs    # hardening invariant regression tests
├── crates/chachka-desktop/src/app.rs
├── crates/chachka-term/src/app.rs
└── README.md
```

Global conventions for every task:
- Work from branch `feat/residuals` created from `master` HEAD `a5bde13`.
- Commit with `git -c user.name=OpenCode -c user.email=opencode@local commit -m "..."`.
- Every commit message MUST be Conventional Commits.
- Never run `cargo update` or modify `Cargo.lock` / `Cargo.toml`.
- `Command::SelectFor` uses raw identifier `r#trait`; never write bare `trait:`.
- Clippy must pass with `-D warnings`; repo-wide rustfmt drift is handled only in Task 9.

---

### Task 1: Validate substrate writes

**Files:**
- Modify: `crates/chachka-core/src/physics.rs`
- Modify: `crates/chachka-core/src/engine.rs`
- Modify: `crates/chachka-core/src/ecology.rs`
- Modify: `crates/chachka-core/src/life.rs`
- Test: `crates/chachka-core/src/physics.rs` (`#[cfg(test)] mod tests`)

- [ ] **Step 1: Write the failing test**

Append inside the existing `#[cfg(test)] mod tests` in `crates/chachka-core/src/physics.rs`:

```rust
    #[test]
    fn add_substrate_rejects_invalid_amounts_and_coordinates() {
        let mut env = Environment::new(4, 4);
        assert!(env.add_substrate(Substrate::Glucose, 1, 1, f32::NAN).is_err());
        assert!(env.add_substrate(Substrate::Glucose, 1, 1, f32::INFINITY).is_err());
        assert!(env.add_substrate(Substrate::Glucose, 4, 1, 1.0).is_err());
        assert!(env.add_substrate(Substrate::Glucose, 1, 4, 1.0).is_err());
        assert!(env.add_substrate(Substrate::Glucose, 1, 1, 1.0).is_ok());
    }
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core add_substrate_rejects_invalid_amounts_and_coordinates`

Expected: FAIL — `add_substrate` currently returns `()`, so `.is_err()` / `.is_ok()` do not compile.

- [ ] **Step 3: Implement `Result`-returning `add_substrate`**

Replace the current `add_substrate` implementation in `crates/chachka-core/src/physics.rs` with:

```rust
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
```

- [ ] **Step 4: Update all callers**

In `crates/chachka-core/src/engine.rs`, replace:

```rust
        world.env.add_substrate(Substrate::Glucose, x, y, -consumed);
        world.env.add_substrate(Substrate::AminoAcids, x, y, consumed * 0.2);
```

with:

```rust
        world.env.add_substrate(Substrate::Glucose, x, y, -consumed)?;
        world.env.add_substrate(Substrate::AminoAcids, x, y, consumed * 0.2)?;
```

In `crates/chachka-core/src/ecology.rs`, make the whole file:

```rust
use crate::types::{ChachkaError, Substrate};
use crate::world::World;

/// Competition is implicit: organisms deplete the shared glucose field in the engine.
/// Here we add cross-feeding: a fraction of consumed substrate becomes amino acids.
pub fn interact(world: &mut World) -> Result<(), ChachkaError> {
    let width = world.config.grid_width;
    let height = world.config.grid_height;
    for o in &world.organisms {
        let x = (o.x.clamp(0.0, width as f32 - 1.0)) as usize;
        let y = (o.y.clamp(0.0, height as f32 - 1.0)) as usize;
        let waste = 0.001 * o.mass;
        world.env.add_substrate(Substrate::AminoAcids, x, y, waste)?;
    }
    Ok(())
}
```

In `crates/chachka-core/src/engine.rs`, replace `crate::ecology::interact(world);` with `crate::ecology::interact(world)?;`.

In `crates/chachka-core/src/life.rs`, change the imports to include `ChachkaError`:

```rust
use crate::types::{ChachkaError, LifeLevel, OrganismId, Substrate, VisualStyle};
```

Change the signature of `sync` to:

```rust
pub fn sync(world: &mut World, dt: f32) -> Result<(), ChachkaError> {
```

Inside the multicellular branch, replace `world.env.add_substrate(Substrate::AminoAcids, x, y, bonus);` with `world.env.add_substrate(Substrate::AminoAcids, x, y, bonus)?;`.

At the very end of `sync`, before its closing brace, add:

```rust
    Ok(())
```

In the existing life.rs test, replace `super::sync(&mut world, 0.05);` with `super::sync(&mut world, 0.05).unwrap();`.

In `crates/chachka-core/src/engine.rs`, replace `life::sync(world, dt);` with `life::sync(world, dt)?;`.

- [ ] **Step 5: Verify**

Run:

```bash
cd /home/deb/Projects/chachka_petri
cargo test -p chachka-core
cargo clippy -p chachka-core --all-targets -- -D warnings
cargo check --workspace --all-targets
```

Expected: all core tests pass, clippy clean, workspace check clean.

- [ ] **Step 6: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/
git -c user.name=OpenCode -c user.email=opencode@local commit -m "fix(core): validate substrate writes"
```

---

### Task 2: Sanitize mutation strength

**Files:**
- Modify: `crates/chachka-core/src/genetics.rs`
- Test: `crates/chachka-core/src/genetics.rs` (`#[cfg(test)] mod tests`)

- [ ] **Step 1: Write the failing test**

Append inside the existing `#[cfg(test)] mod tests` in `crates/chachka-core/src/genetics.rs`:

```rust
    #[test]
    fn mutation_ignores_invalid_strength() {
        let g = Genome::from_traits([0.5; 5]);
        let mut zero = rand::rngs::StdRng::seed_from_u64(42);
        let expected = g.mutate(&mut zero, 0.0);

        let mut negative = rand::rngs::StdRng::seed_from_u64(42);
        let with_negative = g.mutate(&mut negative, -0.1);
        assert_eq!(with_negative.traits, expected.traits);

        let mut nan = rand::rngs::StdRng::seed_from_u64(42);
        let with_nan = g.mutate(&mut nan, f32::NAN);
        assert_eq!(with_nan.traits, expected.traits);
    }
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core mutation_ignores_invalid_strength`

Expected: FAIL — negative strength makes `gen_range(-strength..=strength)` panic (`low > high`).

- [ ] **Step 3: Sanitize strength in `mutate`**

In `crates/chachka-core/src/genetics.rs`, replace the body of `mutate` with:

```rust
    pub fn mutate<R: Rng>(&self, rng: &mut R, strength: f32) -> Self {
        let strength = if strength.is_finite() && strength >= 0.0 {
            strength
        } else {
            0.0
        };
        let mut traits = self.traits;
        for t in traits.iter_mut() {
            *t = (*t + rng.gen_range(-strength..=strength)).clamp(0.0, 1.0);
        }
        Self::from_traits(traits)
    }
```

- [ ] **Step 4: Verify**

Run:

```bash
cd /home/deb/Projects/chachka_petri
cargo test -p chachka-core
cargo clippy -p chachka-core --all-targets -- -D warnings
```

Expected: all core tests pass, clippy clean.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/genetics.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "fix(core): sanitize mutation strength"
```

---

### Task 3: Reject invalid mutagen commands

**Files:**
- Modify: `crates/chachka-core/src/world.rs`
- Test: `crates/chachka-core/src/world.rs` (`#[cfg(test)] mod tests`)

- [ ] **Step 1: Write the failing test**

Append inside the existing `#[cfg(test)] mod tests` in `crates/chachka-core/src/world.rs`:

```rust
    #[test]
    fn inject_mutagen_rejects_invalid_strength_without_journaling() {
        let mut w = base_world(1);
        let before = w.journal.len();
        assert!(w.apply(Command::InjectMutagen { strength: -0.1, region: None }).is_err());
        assert_eq!(w.journal.len(), before);
        assert!(w.apply(Command::InjectMutagen { strength: f32::NAN, region: None }).is_err());
        assert_eq!(w.journal.len(), before);
    }
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core inject_mutagen_rejects_invalid_strength_without_journaling`

Expected: FAIL — invalid strength currently mutates genomes and is journaled.

- [ ] **Step 3: Validate strength in `apply`**

In `crates/chachka-core/src/world.rs`, replace the `InjectMutagen` arm with:

```rust
            Command::InjectMutagen { strength, region } => {
                if !strength.is_finite() || *strength < 0.0 {
                    return Err(ChachkaError::InvalidParam(
                        "mutagen strength",
                        0.0,
                        f32::MAX,
                        *strength,
                    ));
                }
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
```

- [ ] **Step 4: Verify**

Run:

```bash
cd /home/deb/Projects/chachka_petri
cargo test -p chachka-core
cargo clippy -p chachka-core --all-targets -- -D warnings
```

Expected: all core tests pass, clippy clean.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/world.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "fix(core): validate mutagen strength"
```

---

### Task 4: Prevent division of dead organisms

**Files:**
- Modify: `crates/chachka-core/src/organism.rs`
- Test: `crates/chachka-core/src/organism.rs` (`#[cfg(test)] mod tests`)

- [ ] **Step 1: Write the failing test**

Append inside the existing `#[cfg(test)] mod tests` in `crates/chachka-core/src/organism.rs`:

```rust
    #[test]
    fn dead_organisms_do_not_divide() {
        let mut o = Organism::new(1, 1, Genome::from_traits([0.5; 5]), 4.0, 4.0);
        o.mass = 2.0;
        o.energy = 1.0;
        o.alive = false;
        assert!(o.try_divide(2).is_none());
    }
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core dead_organisms_do_not_divide`

Expected: FAIL — current code divides despite `alive == false`.

- [ ] **Step 3: Add the alive guard**

In `crates/chachka-core/src/organism.rs`, replace the first line of `try_divide`:

```rust
        if self.mass < 1.0 || self.energy < 0.2 {
```

with:

```rust
        if !self.alive || self.mass < 1.0 || self.energy < 0.2 {
```

- [ ] **Step 4: Verify**

Run:

```bash
cd /home/deb/Projects/chachka_petri
cargo test -p chachka-core
cargo clippy -p chachka-core --all-targets -- -D warnings
```

Expected: all core tests pass, clippy clean.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/organism.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "fix(core): refuse division of dead organisms"
```

---

### Task 5: Give `Command::StepOnce` exact semantics

**Files:**
- Modify: `crates/chachka-core/src/world.rs`
- Test: `crates/chachka-core/src/world.rs` (`#[cfg(test)] mod tests`)

- [ ] **Step 1: Write the failing test**

Append inside the existing `#[cfg(test)] mod tests` in `crates/chachka-core/src/world.rs`:

```rust
    #[test]
    fn step_once_advances_exactly_one_step_and_pauses() {
        let mut w = base_world(1);
        let before = w.time;
        w.apply(Command::StepOnce).unwrap();
        assert!((w.time - before - 0.05).abs() < 1e-6);
        assert!(w.paused);
    }
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core step_once_advances_exactly_one_step_and_pauses`

Expected: FAIL — current `Command::StepOnce` only sets `paused = false`.

- [ ] **Step 3: Implement exact one-step behavior**

Add this constant near the top of `crates/chachka-core/src/world.rs`, after the `use` statements:

```rust
const STEP_ONCE_DT: f32 = 0.05;
```

Replace the current arm:

```rust
            Command::StepOnce => self.paused = false,
```

with:

```rust
            Command::StepOnce => {
                self.paused = false;
                let result = self.step(STEP_ONCE_DT);
                self.paused = true;
                result?;
            }
```

- [ ] **Step 4: Verify**

Run:

```bash
cd /home/deb/Projects/chachka_petri
cargo test -p chachka-core
cargo clippy -p chachka-core --all-targets -- -D warnings
cargo test -p chachka-desktop
```

Expected: all core and desktop tests pass (desktop remains 9), clippy clean.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/src/world.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "fix(core): make StepOnce perform one timed step"
```

---

### Task 6: Lock in hardening invariants with regression tests

**Files:**
- Create: `crates/chachka-core/tests/residuals.rs`

- [ ] **Step 1: Write the regression test**

Create `crates/chachka-core/tests/residuals.rs` with:

```rust
use chachka_core::{
    Command, Fidelity, LifeLevel, Param, SpeciesSeed, VisualStyle, World, WorldConfig,
};

fn make() -> World {
    World::new(WorldConfig {
        seed: 17,
        grid_width: 16,
        grid_height: 16,
        fidelity: Fidelity::Fast,
        initial_species: vec![SpeciesSeed {
            name: "E. coli".into(),
            color: [90, 200, 120],
            traits: [0.5; 5],
            count: 50,
        }],
    })
}

#[test]
fn hardening_invariants_still_hold() {
    let mut w = make();
    w.apply(Command::SetFidelity(Fidelity::Full)).unwrap();
    w.apply(Command::SetLevel(LifeLevel::Unicellular)).unwrap();
    w.apply(Command::SetVisualStyle(VisualStyle::B)).unwrap();
    for _ in 0..20 {
        w.step(0.05).unwrap();
    }

    let snapshot = w.snapshot();
    assert!(snapshot.state.is_some());
    let mut restored = make();
    restored.apply(Command::LoadSnapshot(snapshot)).unwrap();
    assert_eq!(restored.view().time, w.view().time);
    assert_eq!(restored.view().level, w.view().level);
    assert_eq!(restored.view().visual_style, w.view().visual_style);
    assert_eq!(restored.config.fidelity, Fidelity::Full);

    w.apply(Command::Reset(7)).unwrap();
    assert_eq!(w.snapshot().commands.len(), 1);

    assert!(w.apply(Command::SetParam(Param::Temperature, f32::NAN)).is_err());
    assert!(w.step(2.0).is_err());

    let events = w.step(0.05).unwrap();
    assert_eq!(w.view().events.len(), events.len());
}
```

- [ ] **Step 2: Run the test**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core --test residuals`

Expected: PASS. This is a regression test, not a TDD red phase; every asserted behavior was implemented in the hardening cycle.

- [ ] **Step 3: Verify the whole core suite**

Run:

```bash
cd /home/deb/Projects/chachka_petri
cargo test -p chachka-core
cargo clippy -p chachka-core --all-targets -- -D warnings
```

Expected: all tests pass, clippy clean.

- [ ] **Step 4: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-core/tests/residuals.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "test(core): lock in hardening invariants"
```

---

### Task 7: Clear desktop command errors after success

**Files:**
- Modify: `crates/chachka-desktop/src/app.rs`
- Test: `crates/chachka-desktop/src/app.rs` (`#[cfg(test)] mod tests`)

- [ ] **Step 1: Write the failing test**

Append inside the existing `#[cfg(test)] mod tests` in `crates/chachka-desktop/src/app.rs`:

```rust
    #[test]
    fn command_error_is_none_only_after_success() {
        assert!(command_error(Ok(())).is_none());
        assert!(command_error(Err(chachka_core::ChachkaError::Instability(1))).is_some());
    }
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-desktop command_error_is_none_only_after_success`

Expected: FAIL — helper `command_error` does not exist.

- [ ] **Step 3: Add the helper and use it in `flush_commands`**

Add this function immediately before `impl eframe::App for App` in `crates/chachka-desktop/src/app.rs`:

```rust
fn command_error(result: Result<(), chachka_core::ChachkaError>) -> Option<String> {
    match result {
        Ok(()) => None,
        Err(e) => Some(e.to_string()),
    }
}
```

Replace the body of `flush_commands` with:

```rust
    fn flush_commands(&mut self) {
        let commands = std::mem::take(&mut self.commands);
        for cmd in commands {
            if let Some(message) = command_error(self.world.apply(cmd)) {
                self.world
                    .events
                    .push(chachka_core::StepEvent::Error(message.clone()));
                self.last_error = Some(message);
            } else {
                self.last_error = None;
            }
        }
    }
```

- [ ] **Step 4: Verify**

Run:

```bash
cd /home/deb/Projects/chachka_petri
cargo test -p chachka-desktop
cargo clippy -p chachka-desktop --all-targets -- -D warnings
cargo check --workspace --all-targets
```

Expected: all desktop tests pass (now 10), clippy clean, workspace check clean.

- [ ] **Step 5: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-desktop/src/app.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "fix(desktop): clear command errors after success"
```

---

### Task 8: Persist terminal level and style changes

**Files:**
- Modify: `crates/chachka-term/src/app.rs`
- Test: `crates/chachka-term/src/app.rs` (`#[cfg(test)] mod tests`)

- [ ] **Step 1: Write the failing test**

Append inside the existing `#[cfg(test)] mod tests` in `crates/chachka-term/src/app.rs`:

```rust
    #[test]
    fn style_tokens_round_trip() {
        for style in [VisualStyle::A, VisualStyle::B, VisualStyle::C] {
            assert_eq!(style_from_token(style_to_token(style)), style);
        }
    }
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-term style_tokens_round_trip`

Expected: FAIL — `style_to_token` does not exist.

- [ ] **Step 3: Add persistence helpers**

In the terminal `use chachka_core::{...};` line, add `VisualStyle` so it includes it.

Remove `#[cfg(test)]` from `level_to_token`.

Add after `style_from_token`:

```rust
fn style_to_token(style: VisualStyle) -> &'static str {
    match style {
        VisualStyle::A => "A",
        VisualStyle::B => "B",
        VisualStyle::C => "C",
    }
}

fn persist_view(level: LifeLevel, style: VisualStyle) {
    let _ = std::fs::write(setting_path(".chachka_petri_level"), level_to_token(level));
    let _ = std::fs::write(setting_path(".chachka_petri_style"), style_to_token(style));
}
```

- [ ] **Step 4: Call persistence from key handlers**

In the `1` / `2` / `3` arms, after `let _ = world.apply(Command::SetLevel(level));`, add:

```rust
            persist_view(level, world.view().visual_style);
```

In the `s` arm, after `let _ = world.apply(Command::SetVisualStyle(next));`, add:

```rust
            persist_view(world.view().level, next);
```

Use the local variable names already present in `app.rs`; if the style variable is named differently, adapt only that identifier and report the adaptation.

- [ ] **Step 5: Verify**

Run:

```bash
cd /home/deb/Projects/chachka_petri
cargo test -p chachka-term
cargo clippy -p chachka-term --all-targets -- -D warnings
cargo check --workspace --all-targets
```

Expected: both terminal tests pass (2 total), clippy clean, workspace check clean.

- [ ] **Step 6: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add crates/chachka-term/src/app.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "fix(terminal): persist level and style key changes"
```

---

### Task 9: Format the workspace in a dedicated commit

**Files:**
- Modify: all Rust source files touched by `cargo fmt --all`

- [ ] **Step 1: Format**

Run: `cd /home/deb/Projects/chachka_petri && cargo fmt --all`

Expected: command succeeds and reports no error. A large diff is expected because the project previously followed a compact, non-rustfmt style.

- [ ] **Step 2: Verify behavior did not change**

Run:

```bash
cd /home/deb/Projects/chachka_petri
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo check --workspace --all-targets
```

Expected: all tests pass (core 41 after Tasks 1–8, desktop 10, terminal 2), clippy clean, workspace check clean.

- [ ] **Step 3: Confirm no non-source churn**

Run: `cd /home/deb/Projects/chachka_petri && git diff --name-only -- Cargo.lock Cargo.toml '**/Cargo.toml'`

Expected: no output.

- [ ] **Step 4: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add .
git -c user.name=OpenCode -c user.email=opencode@local commit -m "style: format workspace sources"
```

---

### Task 10: Document the missing git remote

**Files:**
- Modify: `README.md`

- [ ] **Step 1: Add the documentation section**

Append after the existing `## Тесты` section in `README.md`:

```markdown
## Git

В этом репозитории не настроен удалённый сервер (remote). Если нужно опубликовать изменения, добавь origin командой `git remote add origin <URL>`; URL может быть указан только владельцем репозитория.
```


- [ ] **Step 2: Verify**

Run: `cd /home/deb/Projects/chachka_petri && git diff --check README.md`

Expected: no whitespace errors.

- [ ] **Step 3: Commit**

```bash
cd /home/deb/Projects/chachka_petri
git add README.md
git -c user.name=OpenCode -c user.email=opencode@local commit -m "docs: note missing git remote"
```

---

### Task 11: Final verification and merge

**Files:**
- No code changes in this task.

- [ ] **Step 1: Run the full verification suite**

```bash
cd /home/deb/Projects/chachka_petri
cargo test --workspace
cargo bench -p chachka-core --no-run
cargo clippy --workspace --all-targets -- -D warnings
cargo check --workspace --all-targets
cargo build --workspace --release
timeout 8s cargo run -p chachka-desktop
script -qec "timeout 5s cargo run -p chachka-term" /dev/null
```

Expected: core 41, desktop 10, terminal 2 tests pass; benchmark compiles; clippy/check clean; release build succeeds; both smoke runs exit 124 on timeout (pseudo-TTY is required for the terminal).

- [ ] **Step 2: Scope check**

```bash
cd /home/deb/Projects/chachka_petri
git status --short --branch
git diff --stat a5bde13 HEAD
git diff --name-only a5bde13 HEAD -- Cargo.lock Cargo.toml '**/Cargo.toml'
git diff --check a5bde13 HEAD
```

Expected: clean tree on `feat/residuals`; only intended source/test/docs files changed; no Cargo manifest/lock changes; no whitespace errors.

- [ ] **Step 3: Final review and merge**

Dispatch a final whole-implementation reviewer for the entire residuals cycle (spec `docs/superpowers/specs/2026-11-25-residuals-design.md`, plan this file, base `a5bde13`, HEAD final residuals commit). After it reports READY, run:

```bash
cd /home/deb/Projects/chachka_petri
git checkout master
git merge --ff-only feat/residuals
git branch -d feat/residuals
git status --short --branch
git log --oneline -3
```

Expected: fast-forward merge, branch deleted, clean tree on `master`.

---

## Self-review notes

- Spec coverage: Task 1 covers `add_substrate`; Task 2 covers `mutate`; Task 3 covers `InjectMutagen`; Task 4 covers `try_divide`; Task 5 covers `StepOnce`; Task 6 locks hardening invariants; Task 7 covers `last_error`; Task 8 covers terminal persistence; Task 9 covers formatting; Task 10 covers git remote docs; Task 11 covers verification and merge. No spec requirement lacks a task.
- Placeholder scan: no TBD/TODO placeholders; every code step contains actual code and the final text is fully Russian.
- Type consistency: `ChachkaError::InvalidParam` is reused; `add_substrate` becomes `Result<(), ChachkaError>` and all five call sites are updated; `sync` / `interact` become `Result<(), ChachkaError>` and engine propagates with `?`; `Command::SelectFor` is untouched and remains `r#trait`.
- Determinism: no new randomness; all mutation paths still use seeded `world.rng`; no HashMap iteration is introduced for simulation state.
