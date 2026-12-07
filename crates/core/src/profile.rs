//! Activity profiles: per tag set and direction, whether travel is allowed and at what
//! cost factor (cost = length × factor, ADR-0004).
//!
//! M1.2 keeps profiles as a plain table indexed by [`TagSetId`]. Mapping OSM tags to tag
//! sets, and the profile file format, arrive in M1.3.

use std::fmt;

use crate::graph::{Dir, TagSetId};

/// Cost factors for one tag set: `[forward, backward]`, `None` = not allowed.
pub type Rule = [Option<f64>; 2];

#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    rules: Vec<Rule>,
    min_factor: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProfileError {
    /// Factors must be finite and > 0.
    InvalidFactor { tag_set: usize, factor: f64 },
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProfileError::InvalidFactor { tag_set, factor } => {
                write!(
                    f,
                    "tag set {tag_set}: cost factor {factor} must be finite and > 0"
                )
            }
        }
    }
}

impl std::error::Error for ProfileError {}

impl Profile {
    pub fn new(rules: Vec<Rule>) -> Result<Self, ProfileError> {
        let mut min_factor = f64::INFINITY;
        for (tag_set, rule) in rules.iter().enumerate() {
            for factor in rule.iter().flatten().copied() {
                if !(factor.is_finite() && factor > 0.0) {
                    return Err(ProfileError::InvalidFactor { tag_set, factor });
                }
                min_factor = min_factor.min(factor);
            }
        }
        if min_factor.is_infinite() {
            min_factor = 1.0; // nothing is traversable; the value is never used
        }
        Ok(Self { rules, min_factor })
    }

    /// Cost factor for travelling a segment of `tag_set` in `dir`; `None` if forbidden.
    /// Unknown tag sets are forbidden (conservative).
    pub fn factor(&self, tag_set: TagSetId, dir: Dir) -> Option<f64> {
        let rule = self.rules.get(tag_set as usize)?;
        match dir {
            Dir::Forward => rule[0],
            Dir::Backward => rule[1],
        }
    }

    /// True if the tag set can be travelled in at least one direction.
    pub fn allows(&self, tag_set: TagSetId) -> bool {
        self.factor(tag_set, Dir::Forward).is_some()
            || self.factor(tag_set, Dir::Backward).is_some()
    }

    /// Smallest allowed factor: makes `distance × min_factor` an admissible A* heuristic.
    pub fn min_factor(&self) -> f64 {
        self.min_factor
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_factors() {
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(Profile::new(vec![[Some(1.0), Some(bad)]]).is_err(), "{bad}");
        }
    }

    #[test]
    fn lookups_and_min_factor() {
        let p = Profile::new(vec![[Some(2.0), None], [Some(1.5), Some(3.0)]]).unwrap();
        assert_eq!(p.factor(0, Dir::Forward), Some(2.0));
        assert_eq!(p.factor(0, Dir::Backward), None);
        assert_eq!(p.factor(9, Dir::Forward), None);
        assert!(p.allows(0) && !p.allows(9));
        assert_eq!(p.min_factor(), 1.5);
    }
}
