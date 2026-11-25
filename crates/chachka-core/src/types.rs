pub type OrganismId = u64;
pub type SpeciesId = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Param {
    Temperature,
    Ph,
    Oxygen,
    Moisture,
    Salinity,
    Uv,
    Light,
    Viscosity,
    Agar,
    Toxin,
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
    Glucose,
    Lactose,
    AminoAcids,
    Phosphate,
    Sulfate,
    TraceElements,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trait {
    GrowthRate,
    StressResistance,
    Motility,
    SubstrateAffinity,
    ToxinResistance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fidelity {
    Fast,
    Full,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum UiTheme {
    #[default]
    DarkMicroscope,
    LabConsole,
    BioNeon,
}

impl UiTheme {
    pub fn as_str(self) -> &'static str {
        match self {
            UiTheme::DarkMicroscope => "dark",
            UiTheme::LabConsole => "lab",
            UiTheme::BioNeon => "neon",
        }
    }

    #[allow(clippy::should_implement_trait)] // keep inherent helper API; see should_implement_trait
    pub fn from_str(value: &str) -> Self {
        match value.trim() {
            "lab" => UiTheme::LabConsole,
            "neon" => UiTheme::BioNeon,
            _ => UiTheme::DarkMicroscope,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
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
    LevelChanged(LifeLevel),
    Warning(String),
    Error(String),
}

#[allow(clippy::large_enum_variant)] // full snapshot state is stored inline by design
#[derive(Debug, Clone)]
pub enum Command {
    SetParam(Param, f32),
    SetSubstrate(Substrate, f32),
    AddSpecies(SpeciesSeed),
    InjectMutagen { strength: f32, region: Option<Rect> },
    Cross { a: OrganismId, b: OrganismId },
    SelectFor { r#trait: Trait, intensity: f32 },
    NameSpecies { id: SpeciesId, name: String },
    SetSpeed(f32),
    Pause,
    Resume,
    StepOnce,
    SetFidelity(Fidelity),
    SetAutoLevel(bool),
    SetLevel(LifeLevel),
    SetVisualStyle(VisualStyle),
    Reset(u64),
    LoadSnapshot(WorldSnapshot),
}

#[derive(Debug, Clone)]
pub struct WorldSnapshot {
    pub seed: u64,
    pub time: f64,
    pub commands: Vec<Command>,
    pub state: Option<crate::world::SnapshotState>,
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
        ];
        for p in params {
            let (lo, hi) = p.range();
            let value = p.default_value();
            assert!(value >= lo && value <= hi, "default out of range: {:?}", p);
        }
    }

    #[test]
    fn life_levels_chain_and_have_labels() {
        assert_eq!(LifeLevel::default(), LifeLevel::Molecular);
        assert_eq!(LifeLevel::Molecular.as_str(), "МОЛЕКУЛЯРНЫЙ");
        assert_eq!(LifeLevel::Unicellular.as_str(), "ОДНОКЛЕТОЧНЫЙ");
        assert_eq!(LifeLevel::Multicellular.as_str(), "МНОГОКЛЕТОЧНЫЙ");
        assert_eq!(LifeLevel::Molecular.next(), Some(LifeLevel::Unicellular));
        assert_eq!(
            LifeLevel::Unicellular.next(),
            Some(LifeLevel::Multicellular)
        );
        assert_eq!(LifeLevel::Multicellular.next(), None);
    }

    #[test]
    fn visual_styles_have_stable_labels() {
        assert_eq!(VisualStyle::default(), VisualStyle::A);
        assert_eq!(VisualStyle::A.as_str(), "A");
        assert_eq!(VisualStyle::B.as_str(), "B");
        assert_eq!(VisualStyle::C.as_str(), "C");
    }

    #[test]
    fn ui_themes_round_trip_through_strings() {
        let themes = [
            UiTheme::DarkMicroscope,
            UiTheme::LabConsole,
            UiTheme::BioNeon,
        ];
        for theme in themes {
            assert_eq!(UiTheme::from_str(theme.as_str()), theme);
        }
        assert_eq!(UiTheme::default(), UiTheme::DarkMicroscope);
    }

    #[test]
    fn auto_level_command_exists() {
        let cmd = Command::SetAutoLevel(false);
        assert!(matches!(cmd, Command::SetAutoLevel(false)));
    }
}
