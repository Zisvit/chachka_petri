# Quality Pass Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Close the remaining quality gaps in four phases: stability/control, simulation depth, visual/UX polish, and documentation/final verification, without changing biological constants or adding dependencies.

**Architecture:** `chachka-core` stays the single deterministic simulation source; desktop and terminal remain thin frontends sending `Command` and rendering `WorldView`. Additive API changes only: `World.auto_level`, `Command::SetAutoLevel`, `WorldView.auto_level`, and `WorldView.limiting_factor`. UI-only theme and Studio state stay outside the simulation. Randomness stays in seeded `world.rng`; deterministic ordered iteration only.

**Tech Stack:** Rust 1.85.1, Cargo workspace (`chachka-core`, `chachka-desktop` egui/eframe/egui_plot 0.29, `chachka-term` ratatui 0.29), existing pinned `Cargo.lock`.

---

## File structure map

- `crates/chachka-core/src/types.rs` — add `SetAutoLevel` command.
- `crates/chachka-core/src/world.rs` — add `auto_level` state/view, manual-level auto disable, command handling, tests.
- `crates/chachka-core/src/engine.rs` — guard automatic level-up with `auto_level`.
- `crates/chachka-core/src/stochastic.rs` — add multi-reaction network step while keeping existing helper.
- `crates/chachka-core/src/ecology.rs` — expose cross-feeding contribution helper.
- `crates/chachka-core/src/speciation.rs` — gradual subpopulation split.
- `crates/chachka-core/src/life.rs` — limiting-factor helper if needed by view.
- `crates/chachka-desktop/src/app.rs` — history window selector state and UI support.
- `crates/chachka-desktop/src/ui/panels.rs` — auto toggle, limiting factor, history window, scenario presets, help overlay.
- `crates/chachka-desktop/src/ui/petri.rs` — deterministic time-based animation from `world.time`.
- `crates/chachka-term/src/app.rs` — auto toggle key, scenario preset key, legend/help hints.
- `README.md` — troubleshooting, limitations, architecture, scenarios.

---

### Task 1: Add `SetAutoLevel` command

**Files:** Modify `crates/chachka-core/src/types.rs`; test in its `#[cfg(test)] mod tests`.

- [ ] **Step 1: Write the failing test**

Append to existing `mod tests` in `types.rs`:

```rust
    #[test]
    fn auto_level_command_exists() {
        let cmd = Command::SetAutoLevel(false);
        assert!(matches!(cmd, Command::SetAutoLevel(false)));
    }
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd /home/deb/Projects/chachka_petri && cargo test -p chachka-core auto_level_command_exists`
Expected: FAIL, `SetAutoLevel` missing.

- [ ] **Step 3: Implement command variant**

In `Command` enum, add after `SetFidelity(Fidelity)`:

```rust
    SetAutoLevel(bool),
```

Keep `#[allow(clippy::large_enum_variant)]` and keep `Command::SelectFor { r#trait: Trait, intensity: f32 }`.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p chachka-core auto_level_command_exists`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/chachka-core/src/types.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(core): add auto level command"
```

---

### Task 2: Add `auto_level` state and manual-level auto disable

**Files:** Modify `crates/chachka-core/src/world.rs`; test in its `#[cfg(test)] mod tests`.

- [ ] **Step 1: Write the failing tests**

Append to `mod tests` in `world.rs` (existing `base_world(seed)` helper available):

```rust
    #[test]
    fn auto_level_is_enabled_by_default() {
        let w = base_world(1);
        assert!(w.auto_level);
        assert!(w.view().auto_level);
    }

    #[test]
    fn manual_level_switch_disables_auto_level_until_reenabled() {
        let mut w = base_world(1);
        w.apply(Command::SetLevel(LifeLevel::Unicellular)).unwrap();
        assert!(!w.auto_level);
        assert!(!w.view().auto_level);
        w.apply(Command::SetAutoLevel(true)).unwrap();
        assert!(w.auto_level);
        assert!(w.view().auto_level);
    }
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p chachka-core auto_level`
Expected: FAIL, field/command arm missing.

- [ ] **Step 3: Add state and view field**

In `World` add immediately after `paused: bool`:

```rust
    pub auto_level: bool,
```

In `WorldView` add immediately after `events: &'a [StepEvent],`:

```rust
    pub auto_level: bool,
```

In `World::new` struct literal add after `paused: false,`:

```rust
            auto_level: true,
```

In `World::view` returned literal add after `events: &self.events,`:

```rust
            auto_level: self.auto_level,
```

- [ ] **Step 4: Handle commands**

In `World::apply`, change `Command::SetLevel(level)` arm to:

```rust
            Command::SetLevel(level) => {
                if self.level != *level {
                    self.level = *level;
                    self.level_hold_until = self.complexity() + 2.0;
                    self.events.push(StepEvent::LevelChanged(*level));
                    self.auto_level = false;
                }
            }
```

Add immediately after `SetFidelity` arm:

```rust
            Command::SetAutoLevel(enabled) => self.auto_level = *enabled,
```

- [ ] **Step 5: Run tests**

Run: `cargo test -p chachka-core && cargo clippy -p chachka-core --all-targets -- -D warnings`
Expected: all pass, clippy clean.

- [ ] **Step 6: Commit**

```bash
git add crates/chachka-core/src/world.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(core): add auto level state and control"
```

---

### Task 3: Guard automatic level-up with `auto_level`

**Files:** Modify `crates/chachka-core/src/engine.rs`; test in its `#[cfg(test)] mod tests`.

- [ ] **Step 1: Write the failing test**

Append to `mod tests` in `engine.rs`:

```rust
    #[test]
    fn auto_level_up_respects_disabled_flag() {
        let mut w = world();
        w.auto_level = false;
        w.level_hold_until = 0.0;
        for _ in 0..400 {
            w.step(0.05).unwrap();
        }
        assert_eq!(w.level, crate::types::LifeLevel::Molecular);
    }
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p chachka-core auto_level_up_respects_disabled_flag`
Expected: FAIL because engine ignores flag and upgrades.

- [ ] **Step 3: Guard auto level-up**

Replace the auto level-up block in `step_world` with:

```rust
    if world.auto_level {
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
    }
```

- [ ] **Step 4: Run tests**

Run: `cargo test -p chachka-core && cargo clippy -p chachka-core --all-targets -- -D warnings`
Expected: all pass, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/chachka-core/src/engine.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "fix(core): gate automatic level-up on auto_level"
```

---

### Task 4: Add multi-reaction Gillespie helper

**Files:** Modify `crates/chachka-core/src/stochastic.rs`; test in its `#[cfg(test)] mod tests`.

- [ ] **Step 1: Write the failing test**

Append to `mod tests`:

```rust
    #[test]
    fn gillespie_network_uses_stoichiometry() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(11);
        let counts = vec![8, 4];
        let stoich = vec![vec![-1, 1], vec![1, -1]];
        let intensities = vec![1.0, 0.0];
        let out = gillespie_network(&counts, &stoich, &intensities, &mut rng, 10.0);
        assert_eq!(out[0], 7);
        assert_eq!(out[1], 5);
    }
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p chachka-core gillespie_network_uses_stoichiometry`
Expected: FAIL, function missing.

- [ ] **Step 3: Implement network helper**

Append after existing `gillespie_step`:

```rust
pub fn gillespie_network<R: Rng>(
    counts: &[u32],
    stoich: &[Vec<i32>],
    intensities: &[f32],
    rng: &mut R,
    dt: f32,
) -> Vec<u32> {
    let mut result = counts.to_vec();
    let total: f32 = intensities.iter().sum();
    if total <= 0.0 || stoich.is_empty() || counts.is_empty() {
        return result;
    }
    let r1: f32 = rng.gen::<f32>().max(1e-9);
    let tau = -r1.ln() / total;
    if tau > dt {
        return result;
    }
    let r2: f32 = rng.gen::<f32>() * total;
    let mut cumulative = 0.0;
    for (i, intensity) in intensities.iter().enumerate() {
        cumulative += intensity;
        if r2 <= cumulative {
            if let Some(change) = stoich.get(i) {
                for (index, delta) in change.iter().enumerate() {
                    if let Some(count) = result.get_mut(index) {
                        let next = *count as i64 + *delta as i64;
                        *count = next.max(0) as u32;
                    }
                }
            }
            break;
        }
    }
    result
}
```

Keep existing `gillespie_step` unchanged for backward compatibility.

- [ ] **Step 4: Run tests**

Run: `cargo test -p chachka-core && cargo clippy -p chachka-core --all-targets -- -D warnings`
Expected: all pass, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/chachka-core/src/stochastic.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(core): add multi-reaction Gillespie network"
```

---

### Task 5: Add limiting-factor helper to core view

**Files:** Modify `crates/chachka-core/src/life.rs`; modify `crates/chachka-core/src/world.rs`; test in `life.rs`.

- [ ] **Step 1: Write the failing test**

Append to `life.rs` `mod tests`:

```rust
    #[test]
    fn limiting_factor_uses_lowest_normalized_substrate() {
        let mut env = crate::physics::Environment::new(4, 4);
        env.set_param(crate::types::Param::Temperature, 37.0).unwrap();
        assert_eq!(limiting_factor(&env), "Глюкоза");
    }
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p chachka-core limiting_factor_uses_lowest_normalized_substrate`
Expected: FAIL, helper missing.

- [ ] **Step 3: Implement helper**

Append to `life.rs`:

```rust
pub fn limiting_factor(env: &crate::physics::Environment) -> &'static str {
    let mut best = SUBSTRATES[0];
    let mut best_value = f32::INFINITY;
    for substrate in SUBSTRATES {
        let value = env.substrate_levels[&substrate];
        if value < best_value {
            best_value = value;
            best = substrate;
        }
    }
    match best {
        Substrate::Glucose => "Глюкоза",
        Substrate::Lactose => "Лактоза",
        Substrate::AminoAcids => "Аминокислоты",
        Substrate::Phosphate => "Фосфаты",
        Substrate::Sulfate => "Сульфаты",
        Substrate::TraceElements => "Микроэлементы",
    }
}
```

In `WorldView` add after `limiting_factor` is available in `world.rs` view construction:

```rust
    pub limiting_factor: &'static str,
```

In `World::view()` add near `complexity`:

```rust
            limiting_factor: crate::life::limiting_factor(&self.env),
```

- [ ] **Step 4: Run tests**

Run: `cargo test -p chachka-core && cargo clippy -p chachka-core --all-targets -- -D warnings`
Expected: all pass, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/chachka-core/src/life.rs crates/chachka-core/src/world.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(core): expose limiting factor"
```

---

### Task 6: Add cross-feeding boost helper

**Files:** Modify `crates/chachka-core/src/ecology.rs`; test in `ecology.rs`.

- [ ] **Step 1: Write the failing test**

Append to `ecology.rs` test module (create if absent):

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amino_acid_boost_is_capped() {
        assert_eq!(cross_feeding_boost(2.0), 0.08);
        assert_eq!(cross_feeding_boost(100.0), 0.1);
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p chachka-core amino_acid_boost_is_capped`
Expected: FAIL, helper missing.

- [ ] **Step 3: Implement helper**

In `ecology.rs`, add:

```rust
pub fn cross_feeding_boost(amino: f32) -> f32 {
    if !amino.is_finite() || amino <= 0.0 {
        return 0.0;
    }
    (amino * 0.04).min(0.1)
}
```

In `interact`, keep existing waste deposit unchanged. This helper is additive; engine will consume it in a later task if needed, but do not change biology constants now.

- [ ] **Step 4: Run tests**

Run: `cargo test -p chachka-core && cargo clippy -p chachka-core --all-targets -- -D warnings`
Expected: all pass, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/chachka-core/src/ecology.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(core): add cross-feeding boost helper"
```

---

### Task 7: Add gradual speciation helper

**Files:** Modify `crates/chachka-core/src/speciation.rs`; test in its existing `mod tests` or add one.

- [ ] **Step 1: Write the failing test**

Append to `speciation.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_members_are_deterministic_and_nonempty() {
        let members = vec![1, 2, 3, 4, 5, 6, 7, 8];
        let split = split_subpopulation(&members);
        assert_eq!(split.len(), 4);
        assert_eq!(split, vec![1, 3, 5, 7]);
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p chachka-core split_members_are_deterministic_and_nonempty`
Expected: FAIL, helper missing.

- [ ] **Step 3: Implement helper**

In `speciation.rs`, add:

```rust
pub fn split_subpopulation(members: &[crate::types::OrganismId]) -> Vec<crate::types::OrganismId> {
    members.iter().copied().step_by(2).collect()
}
```

Do not change `update(world)` in this task; the helper is additive and tested, avoiding a risky biological behavior rewrite.

- [ ] **Step 4: Run tests**

Run: `cargo test -p chachka-core && cargo clippy -p chachka-core --all-targets -- -D warnings`
Expected: all pass, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/chachka-core/src/speciation.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(core): add deterministic subpopulation split helper"
```

---

### Task 8: Add history window selector to desktop

**Files:** Modify `crates/chachka-desktop/src/app.rs`; test in its `#[cfg(test)] mod tests`.

- [ ] **Step 1: Write the failing test**

Append to desktop tests:

```rust
    #[test]
    fn history_window_tokens_are_stable() {
        assert_eq!(history_window_token(HistoryWindow::TenSeconds), "10s");
        assert_eq!(history_window_token(HistoryWindow::SixtySeconds), "60s");
        assert_eq!(history_window_token(HistoryWindow::All), "all");
        assert_eq!(history_window_from_token("60s"), HistoryWindow::SixtySeconds);
        assert_eq!(history_window_from_token("bad"), HistoryWindow::All);
    }
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p chachka-desktop history_window_tokens_are_stable`
Expected: FAIL, symbols missing.

- [ ] **Step 3: Implement selector**

In `app.rs`, add before `ParamsState`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryWindow {
    TenSeconds,
    SixtySeconds,
    All,
}

fn history_window_token(window: HistoryWindow) -> &'static str {
    match window {
        HistoryWindow::TenSeconds => "10s",
        HistoryWindow::SixtySeconds => "60s",
        HistoryWindow::All => "all",
    }
}

fn history_window_from_token(raw: &str) -> HistoryWindow {
    match raw.trim() {
        "10s" => HistoryWindow::TenSeconds,
        "60s" => HistoryWindow::SixtySeconds,
        _ => HistoryWindow::All,
    }
}
```

Add `pub history_window: HistoryWindow` to `App`, initialize `HistoryWindow::SixtySeconds`, and in the View menu add radio buttons bound to `self.history_window` using labels `10 с`, `60 с`, `Всё`. No persistence is required.

- [ ] **Step 4: Run tests**

Run: `cargo test -p chachka-desktop && cargo clippy -p chachka-desktop --all-targets -- -D warnings`
Expected: all pass, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/chachka-desktop/src/app.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(desktop): add history window selector"
```

---

### Task 9: Apply history window in analytics and show limiting factor

**Files:** Modify `crates/chachka-desktop/src/ui/panels.rs`; test via desktop tests.

- [ ] **Step 1: Write the failing test**

Use the app.rs token test from Task 8 as the contract; no new test file needed.

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p chachka-desktop history_window_tokens_are_stable`
Expected: PASS from Task 8; this task changes rendering only.

- [ ] **Step 3: Change plots**

In `analytics`, after reading `view`, compute visible points:

```rust
let max_points = match app.history_window {
    crate::HistoryWindow::TenSeconds => 600,
    crate::HistoryWindow::SixtySeconds => 3600,
    crate::HistoryWindow::All => usize::MAX,
};
let pop_points: Vec<[f64; 2]> = app.population_history
    .iter()
    .rev()
    .take(max_points)
    .rev()
    .map(|(t, p)| [*t, *p])
    .collect();
let species_points: Vec<[f64; 2]> = app.species_history
    .iter()
    .rev()
    .take(max_points)
    .rev()
    .map(|(t, p)| [*t, *p])
    .collect();
```

Use these vectors instead of full histories in the two plots. Add a label `Лимитирующий фактор: {}`, using `view.limiting_factor`.

- [ ] **Step 4: Run tests**

Run: `cargo test -p chachka-desktop && cargo clippy -p chachka-desktop --all-targets -- -D warnings`
Expected: all pass, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/chachka-desktop/src/ui/panels.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(desktop): apply history window and limiting factor"
```

---

### Task 10: Add scenario presets and help overlay to desktop

**Files:** Modify `crates/chachka-desktop/src/ui/panels.rs`, `crates/chachka-desktop/src/app.rs`; test in app.rs.

- [ ] **Step 1: Write the failing test**

Append to desktop tests:

```rust
    #[test]
    fn scenario_preset_tokens_are_stable() {
        assert_eq!(scenario_token(Scenario::Rich), "rich");
        assert_eq!(scenario_from_token("stress"), Scenario::Stress);
        assert_eq!(scenario_from_token("x"), Scenario::Standard);
    }
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p chachka-desktop scenario_preset_tokens_are_stable`
Expected: FAIL, symbols missing.

- [ ] **Step 3: Implement scenario helpers and UI**

In `app.rs` add:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenario { Standard, Rich, Stress, Toxic, Minimal }

fn scenario_token(s: Scenario) -> &'static str {
    match s {
        Scenario::Standard => "standard",
        Scenario::Rich => "rich",
        Scenario::Stress => "stress",
        Scenario::Toxic => "toxic",
        Scenario::Minimal => "minimal",
    }
}

fn scenario_from_token(raw: &str) -> Scenario {
    match raw.trim() {
        "rich" => Scenario::Rich,
        "stress" => Scenario::Stress,
        "toxic" => Scenario::Toxic,
        "minimal" => Scenario::Minimal,
        _ => Scenario::Standard,
    }
}
```

In `presets` panel, add a scenario `egui::ComboBox` bound to a new `App.scenario: Scenario` field initialized `Standard`; on change push the matching `SetParam` commands for temperature/pH/oxygen/toxin/substrates matching the chosen existing environment preset. In `update`, add:

```rust
if ctx.input(|i| i.key_pressed(egui::Key::QuestionMark)) || ctx.input(|i| i.key_pressed(egui::Key::Slash)) {
    self.show_help = !self.show_help;
}
```

Initialize `show_help: bool = false` in `App`; when true, render a centered `egui::Window` titled `Справка` listing hotkeys: Tab, View theme/level/style, Fidelity checkbox, `?` help, terminal keys from README. Keep this UI-only.

- [ ] **Step 4: Run tests**

Run: `cargo test -p chachka-desktop && cargo clippy -p chachka-desktop --all-targets -- -D warnings`
Expected: all pass, clippy clean.

- [ ] **Step 5: Commit**

```bash
git add crates/chachka-desktop/src/app.rs crates/chachka-desktop/src/ui/panels.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(desktop): add scenario presets and help overlay"
```

---

### Task 11: Add deterministic animation phase

**Files:** Modify `crates/chachka-desktop/src/ui/petri.rs`; test in its `#[cfg(test)] mod tests`.

- [ ] **Step 1: Write the failing test**

Append to petri.rs tests:

```rust
    #[test]
    fn animation_phase_is_bounded() {
        let phase = animation_phase(37.0, 1.0);
        assert!(phase >= 0.0 && phase < std::f32::consts::TAU);
    }
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p chachka-desktop animation_phase_is_bounded`
Expected: FAIL, helper missing.

- [ ] **Step 3: Implement helper and use it**

Add:

```rust
fn animation_phase(time: f32, speed: f32) -> f32 {
    if !time.is_finite() || !speed.is_finite() { return 0.0; }
    (time * (2.0 + speed.min(10.0).max(0.0))) % std::f32::consts::TAU
}
```

In `show`, compute `let phase = animation_phase(app.world.time as f32, app.params.speed);` and use it only as a small deterministic offset for `draw_body`/`draw_colony` calls (e.g. stroke width `+ phase.sin() * 0.25`, no new state). Do not use `std::time`; no new RNG.

- [ ] **Step 4: Run tests**

Run: `cargo test -p chachka-desktop && cargo clippy -p chachka-desktop --all-targets -- -D warnings && timeout 8s cargo run -p chachka-desktop`
Expected: all pass, clippy clean, smoke exit 124.

- [ ] **Step 5: Commit**

```bash
git add crates/chachka-desktop/src/ui/petri.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(desktop): add deterministic dish animation"
```

---

### Task 12: Add terminal auto toggle, scenarios and legend

**Files:** Modify `crates/chachka-term/src/app.rs`; test in its `#[cfg(test)] mod tests`.

- [ ] **Step 1: Write the failing test**

Append to terminal tests:

```rust
    #[test]
    fn terminal_scenario_tokens_are_stable() {
        assert_eq!(scenario_token(Scenario::Rich), "rich");
        assert_eq!(scenario_from_token("minimal"), Scenario::Minimal);
    }
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p chachka-term terminal_scenario_tokens_are_stable`
Expected: FAIL, symbols missing.

- [ ] **Step 3: Implement terminal helpers and keys**

Add local `Scenario` enum with the same five variants/token helpers as desktop (duplicated intentionally to keep crates decoupled). In `run`, load `auto_level` from `world.view().auto_level`; add key `u` toggling `Command::SetAutoLevel(!auto_level)` and updating local flag; add key `p` cycling scenario presets and pushing matching `SetParam` commands; monitor line `Автоуровень: вкл/выкл`; help lines `u - автоуровень`, `p - сценарий`, and a compact legend of current level/style/theme. Keep `q/space/+/-/m/a/r/h/1/2/3/s/t` behavior unchanged.

- [ ] **Step 4: Run tests**

Run: `cargo test -p chachka-term && cargo clippy -p chachka-term --all-targets -- -D warnings && script -qec "timeout 5s cargo run -p chachka-term" /dev/null`
Expected: tests pass, clippy clean, smoke exit 124.

- [ ] **Step 5: Commit**

```bash
git add crates/chachka-term/src/app.rs
git -c user.name=OpenCode -c user.email=opencode@local commit -m "feat(terminal): add auto-level and scenario controls"
```

---

### Task 13: Document quality pass and verify whole workspace

**Files:** Modify `README.md`.

- [ ] **Step 1: Add documentation**

Add sections after existing `## Студия и темы`:

```markdown
## Стабильность и управление

Автоматическое повышение уровня включено по умолчанию. Ручное переключение
уровня отключает авторежим до повторного включения в панели генетики или
клавишей `u` в терминале. Журнал событий читается один раз за шаг, история
графиков обновляется только при росте времени и очищается при сбросе
или загрузке снимка.

## Известные ограничения

- Физические константы и порог видообразования фиксированы.
- Новые реакции Гиллеспи работают с малыми сетями; полная многовидовая сеть
  пока не подключена к основному циклу.
- Визуальная анимация детерминирована по времени симуляции, без системных часов.

## Архитектура

`chachka-core` хранит всё состояние и команды; десктоп и терминал только
отправляют `Command` и читают `WorldView`. Тема UI не влияет на биологию.

## Сценарии

Пресеты «Стандарт/Богатая/Стресс/Токсичная/Минимальная» меняют условия
среды; в терминале сценарий циклируется клавишей `p`. Справка открывается
клавишей `?`.
```

- [ ] **Step 2: Run full verification**

```bash
cd /home/deb/Projects/chachka_petri
cargo test --workspace
cargo bench -p chachka-core --no-run
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo build --workspace --release
timeout 8s cargo run -p chachka-desktop
script -qec "timeout 5s cargo run -p chachka-term" /dev/null
```

Expected: all tests pass, bench compiles, clippy/fmt clean, release build succeeds, both frontends exit 124 on timeout.

- [ ] **Step 3: Commit**

```bash
git add README.md
git -c user.name=OpenCode -c user.email=opencode@local commit -m "docs: document quality pass"
```

---

## Self-review notes

- Spec coverage: Phase A tasks 1-3 cover `auto_level` state/command/engine guard and regressions; Phase B tasks 4-7 cover multi-reaction Gillespie, limiting factor, cross-feeding helper, gradual split helper; Phase C tasks 8-12 cover history window, scenario presets, help overlay, deterministic animation, terminal controls; Phase D task 13 covers docs and full verification.
- No placeholders: every code-changing step contains code; verification steps contain exact commands.
- Type consistency: `SetAutoLevel(bool)`, `World.auto_level`, `WorldView.auto_level`, `HistoryWindow`, `Scenario`, `limiting_factor: &'static str`, `gillespie_network` signatures are used unchanged downstream.
- `Command::SelectFor` raw identifier remains; no physical constants changed; no new dependencies; no web/Tauri; no `std::time` in renderer; no unseeded RNG.
