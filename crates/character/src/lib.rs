//! Renderer-independent appearance values for the editor.
#![forbid(unsafe_code)]

/// A finite NPC weight in Skyrim's inclusive NAM7 range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyWeight(f32);

impl BodyWeight {
    pub fn new(value: f32) -> Option<Self> {
        (0.0..=100.0).contains(&value).then_some(Self(value))
    }

    pub fn value(self) -> f32 {
        self.0
    }

    /// The composed body uses the heavy mesh as its base.
    pub fn thin_morph(self) -> f32 {
        1.0 - self.0 / 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_weight_to_composed_body_morph() {
        for (weight, expected) in [(0.0, 1.0), (25.0, 0.75), (100.0, 0.0)] {
            let body = BodyWeight::new(weight).unwrap();
            assert_eq!(body.value(), weight);
            assert_eq!(body.thin_morph(), expected);
        }
    }

    #[test]
    fn rejects_invalid_editor_input() {
        for weight in [-0.1, 100.1, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(BodyWeight::new(weight).is_none());
        }
    }
}

pub mod morph;
pub use mudcrab_tri as tri;
