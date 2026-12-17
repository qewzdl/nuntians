use std::fmt;
use std::sync::Arc;

use crate::config::BehaviorSettings;
use crate::constraints::BoundsViolation;

#[derive(Debug, PartialEq, Eq)]
pub enum BehaviorError {
    InvalidDuration { bounds_violation: BoundsViolation },
}

impl fmt::Display for BehaviorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BehaviorError::InvalidDuration { bounds_violation } => {
                write!(f, "Invalid notification duration: {bounds_violation}")
            }
        }
    }
}

impl std::error::Error for BehaviorError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            BehaviorError::InvalidDuration { bounds_violation } => Some(bounds_violation),
        }
    }
}

pub struct Behavior {
    duration: u32,
    dismissible: bool,
    settings: Arc<BehaviorSettings>,
}

impl fmt::Debug for Behavior {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Behavior")
            .field("duration", &self.duration)
            .field("dismissible", &self.dismissible)
            .finish()
    }
}

impl Behavior {
    pub fn new(
        duration: Option<u32>,
        dismissible: bool,
        settings: Arc<BehaviorSettings>,
    ) -> Result<Self, BehaviorError> {
        let instance = Self {
            duration: duration.unwrap_or(settings.duration_bounds.default()),
            dismissible,
            settings,
        };

        instance.validate_duration(instance.duration)?;

        Ok(instance)
    }

    pub fn duration(&self) -> u32 {
        self.duration
    }

    pub fn set_duration(&mut self, duration: u32) -> Result<(), BehaviorError> {
        self.validate_duration(duration)?;

        self.duration = duration;

        Ok(())
    }

    pub fn reset_duration(&mut self) {
        self.duration = self.settings.duration_bounds.default();
    }

    pub fn is_dismissible(&self) -> bool {
        self.dismissible
    }
}

impl Behavior {
    fn validate_duration(&self, duration: u32) -> Result<(), BehaviorError> {
        self.settings
            .duration_bounds
            .validate(duration)
            .map_err(|error| BehaviorError::InvalidDuration {
                bounds_violation: error,
            })
    }
}

#[cfg(test)]
mod test {
    use crate::{config::BehaviorSettings, constraints::ValueBounds};
    use std::error::Error;

    use super::*;

    fn create_test_config(duration_bounds: ValueBounds) -> Arc<BehaviorSettings> {
        Arc::new(BehaviorSettings::new(duration_bounds))
    }

    #[test]
    fn valid_behavior_is_created() {
        let config = create_test_config(ValueBounds::new(20, 10, 30).unwrap());
        let behavior = Behavior::new(Some(25), true, Arc::clone(&config)).unwrap();

        assert_eq!(behavior.duration(), 25);
        assert!(behavior.is_dismissible());
    }

    #[test]
    fn duration_below_min_is_rejected() {
        let min = 10;
        let duration = 5;

        let config = create_test_config(ValueBounds::new(20, min, 30).unwrap());

        let behavior = Behavior::new(Some(duration), true, Arc::clone(&config));
        assert_eq!(
            behavior.unwrap_err(),
            BehaviorError::InvalidDuration {
                bounds_violation: BoundsViolation::BelowMin {
                    value: duration,
                    min
                }
            }
        );
    }

    #[test]
    fn duration_above_max_is_rejected() {
        let max = 30;
        let duration = 40;

        let config = create_test_config(ValueBounds::new(20, 10, max).unwrap());

        let behavior = Behavior::new(Some(duration), true, Arc::clone(&config));
        assert_eq!(
            behavior.unwrap_err(),
            BehaviorError::InvalidDuration {
                bounds_violation: BoundsViolation::AboveMax {
                    value: duration,
                    max
                }
            }
        );
    }

    #[test]
    fn duration_at_min_is_accepted() {
        let config = create_test_config(ValueBounds::new(20, 10, 30).unwrap());

        let behavior = Behavior::new(Some(10), true, Arc::clone(&config));
        assert!(behavior.is_ok());
    }

    #[test]
    fn duration_at_max_is_accepted() {
        let config = create_test_config(ValueBounds::new(20, 10, 30).unwrap());

        let behavior = Behavior::new(Some(30), true, Arc::clone(&config));
        assert!(behavior.is_ok());
    }

    #[test]
    fn duration_can_be_updated() {
        let config = create_test_config(ValueBounds::new(20, 10, 30).unwrap());
        let mut behavior = Behavior::new(Some(15), true, Arc::clone(&config)).unwrap();

        let new = 24;

        assert!(behavior.set_duration(new).is_ok());
        assert_eq!(behavior.duration(), new);
    }

    #[test]
    fn invalid_update_preserves_duration() {
        let minimum = 10;

        let config = create_test_config(ValueBounds::new(20, minimum, 30).unwrap());
        let mut behavior = Behavior::new(Some(minimum), true, Arc::clone(&config)).unwrap();

        assert!(behavior.set_duration(minimum - 1).is_err());
        assert_eq!(behavior.duration(), minimum);
    }

    #[test]
    fn duration_can_be_reset() {
        let config = create_test_config(ValueBounds::new(20, 10, 30).unwrap());
        let mut behavior = Behavior::new(Some(20), true, Arc::clone(&config)).unwrap();

        assert!(behavior.set_duration(15).is_ok());

        assert_ne!(
            behavior.duration(),
            behavior.settings.duration_bounds.default()
        );

        behavior.reset_duration();

        assert_eq!(
            behavior.duration(),
            behavior.settings.duration_bounds.default()
        );
    }

    #[test]
    fn default_duration_is_used_when_none() {
        let config = create_test_config(ValueBounds::new(50, 10, 100).unwrap());
        let behavior = Behavior::new(None, true, Arc::clone(&config)).unwrap();

        assert_eq!(
            behavior.duration(),
            behavior.settings.duration_bounds.default()
        );
    }

    #[test]
    fn explicit_duration_overrides_default() {
        let config = create_test_config(ValueBounds::new(50, 10, 100).unwrap());
        let behavior = Behavior::new(Some(25), true, Arc::clone(&config)).unwrap();

        assert_ne!(
            behavior.duration(),
            behavior.settings.duration_bounds.default()
        );

        assert_eq!(behavior.duration(), 25);
    }

    #[test]
    fn non_dismissible_behavior_is_created() {
        let config = create_test_config(ValueBounds::new(50, 10, 100).unwrap());
        let behavior = Behavior::new(Some(25), false, Arc::clone(&config)).unwrap();

        assert!(!behavior.is_dismissible());
    }

    #[test]
    fn duration_below_min_error_is_formatted_correctly() {
        let duration = 10;
        let min = 15;

        let message = BehaviorError::InvalidDuration {
            bounds_violation: BoundsViolation::BelowMin {
                value: duration,
                min,
            },
        }
        .to_string();

        assert_eq!(
            message,
            format!(
                "Invalid notification duration: Value ({duration}) is below the minimum ({min})"
            )
        );
    }

    #[test]
    fn duration_above_max_error_is_formatted_correctly() {
        let duration = 25;
        let max = 20;

        let message = BehaviorError::InvalidDuration {
            bounds_violation: BoundsViolation::AboveMax {
                value: duration,
                max,
            },
        }
        .to_string();

        assert_eq!(
            message,
            format!(
                "Invalid notification duration: Value ({duration}) is above the maximum ({max})"
            )
        );
    }

    #[test]
    fn behavior_error_preserves_source() {
        let max = 50;
        let duration = 30;

        let error = BehaviorError::InvalidDuration {
            bounds_violation: BoundsViolation::AboveMax {
                value: duration,
                max,
            },
        };

        let source = error.source().unwrap();
        let bounds_violation_error = source.downcast_ref::<BoundsViolation>();

        assert_eq!(
            bounds_violation_error,
            Some(&BoundsViolation::AboveMax {
                value: duration,
                max
            })
        );
    }
}
