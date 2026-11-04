//! Finite, explicitly chosen sound inventory for the non-authoritative preview.
//! IPA/spelling are projections; syllable construction uses typed segments.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Place {
    Labial,
    Alveolar,
    Velar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Manner {
    Stop,
    Nasal,
    Fricative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Height {
    High,
    Low,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Backness {
    Front,
    Central,
    Back,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Features {
    Consonant {
        place: Place,
        manner: Manner,
        voiced: bool,
    },
    Vowel {
        height: Height,
        backness: Backness,
        rounded: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Segment {
    P,
    T,
    K,
    M,
    N,
    S,
    A,
    I,
    U,
    B,
    D,
    G,
}

impl Segment {
    /// Complete v1 typed vocabulary, including sounds introduced by history.
    /// This does not change the nine-segment ancestral generation inventory.
    pub const ALL: [Self; 12] = [
        Self::P,
        Self::T,
        Self::K,
        Self::M,
        Self::N,
        Self::S,
        Self::A,
        Self::I,
        Self::U,
        Self::B,
        Self::D,
        Self::G,
    ];

    pub const INVENTORY: [Self; 9] = [
        Self::P,
        Self::T,
        Self::K,
        Self::M,
        Self::N,
        Self::S,
        Self::A,
        Self::I,
        Self::U,
    ];

    pub fn features(self) -> Features {
        use Backness::*;
        use Height::*;
        use Manner::*;
        use Place::*;
        match self {
            Self::P => Features::Consonant {
                place: Labial,
                manner: Stop,
                voiced: false,
            },
            Self::T => Features::Consonant {
                place: Alveolar,
                manner: Stop,
                voiced: false,
            },
            Self::K => Features::Consonant {
                place: Velar,
                manner: Stop,
                voiced: false,
            },
            Self::B => Features::Consonant {
                place: Labial,
                manner: Stop,
                voiced: true,
            },
            Self::D => Features::Consonant {
                place: Alveolar,
                manner: Stop,
                voiced: true,
            },
            Self::G => Features::Consonant {
                place: Velar,
                manner: Stop,
                voiced: true,
            },
            Self::M => Features::Consonant {
                place: Labial,
                manner: Nasal,
                voiced: true,
            },
            Self::N => Features::Consonant {
                place: Alveolar,
                manner: Nasal,
                voiced: true,
            },
            Self::S => Features::Consonant {
                place: Alveolar,
                manner: Fricative,
                voiced: false,
            },
            Self::A => Features::Vowel {
                height: Low,
                backness: Central,
                rounded: false,
            },
            Self::I => Features::Vowel {
                height: High,
                backness: Front,
                rounded: false,
            },
            Self::U => Features::Vowel {
                height: High,
                backness: Back,
                rounded: true,
            },
        }
    }

    /// This profile deliberately uses a single ASCII transliteration for spelling
    /// and broad phonemic display. No sound or grammar matching uses this text.
    pub fn symbol(self) -> &'static str {
        match self {
            Self::P => "p",
            Self::T => "t",
            Self::K => "k",
            Self::M => "m",
            Self::N => "n",
            Self::S => "s",
            Self::A => "a",
            Self::I => "i",
            Self::U => "u",
            Self::B => "b",
            Self::D => "d",
            Self::G => "g",
        }
    }
}

pub(crate) fn spell(segments: &[Segment]) -> String {
    segments.iter().map(|segment| segment.symbol()).collect()
}

/// Ordered CV syllables. The inventory is selected by typed feature classes.
pub(crate) fn root_space() -> Vec<Vec<Segment>> {
    let syllables: Vec<_> = Segment::INVENTORY
        .into_iter()
        .filter(|s| matches!(s.features(), Features::Consonant { .. }))
        .flat_map(|c| {
            Segment::INVENTORY
                .into_iter()
                .filter(|s| matches!(s.features(), Features::Vowel { .. }))
                .map(move |v| [c, v])
        })
        .collect();
    syllables
        .iter()
        .flat_map(|a| syllables.iter().map(move |b| vec![a[0], a[1], b[0], b[1]]))
        .collect()
}
