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

#[cfg(test)]
mod tests {
    use super::*;

    // Both operands are consts, so clippy flags this const assertion; the
    // ordering check is still the intended invariant here.
    #[test]
    #[allow(clippy::assertions_on_constants)]
    fn thresholds_are_ordered() {
        assert!(LEVEL_UP_UNICELLULAR < LEVEL_UP_MULTICELLULAR);
    }
}
