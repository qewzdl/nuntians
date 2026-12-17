#[derive(Debug, PartialEq, Eq)]
pub enum BoundsViolation {
    BelowMin { value: u32, min: u32 },
    AboveMax { value: u32, max: u32 },
}

impl std::fmt::Display for BoundsViolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BoundsViolation::BelowMin { value, min } => {
                write!(f, "Value ({value}) is below the minimum ({min})")
            }
            BoundsViolation::AboveMax { value, max } => {
                write!(f, "Value ({value}) is above the maximum ({max})")
            }
        }
    }
}

impl std::error::Error for BoundsViolation {}

#[derive(Debug, PartialEq, Eq)]
pub enum ValueBoundsError {
    DefaultBelowMin { default: u32, min: u32 },
    DefaultAboveMax { default: u32, max: u32 },
    InvertedBounds { min: u32, max: u32 },
}

impl std::fmt::Display for ValueBoundsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ValueBoundsError::DefaultBelowMin { default, min } => {
                write!(
                    f,
                    "The default value ({default}) is less than the minimum value ({min})"
                )
            }
            ValueBoundsError::DefaultAboveMax { default, max } => {
                write!(
                    f,
                    "The default value ({default}) is greater than the maximum value ({max})"
                )
            }
            ValueBoundsError::InvertedBounds { min, max } => {
                write!(
                    f,
                    "The minimum value ({min}) is greater than the maximum value ({max})"
                )
            }
        }
    }
}

impl std::error::Error for ValueBoundsError {}

#[derive(Debug, PartialEq, Eq)]
pub struct ValueBounds {
    default: u32,
    min: u32,
    max: u32,
}

impl ValueBounds {
    pub fn new(default: u32, min: u32, max: u32) -> Result<Self, ValueBoundsError> {
        Self::validate_bounds(default, min, max)?;

        Ok(Self { default, min, max })
    }

    pub fn default(&self) -> u32 {
        self.default
    }

    pub fn min(&self) -> u32 {
        self.min
    }

    pub fn max(&self) -> u32 {
        self.max
    }

    pub const fn fixed(value: u32) -> Self {
        Self {
            default: value,
            min: value,
            max: value,
        }
    }

    pub const fn zero() -> Self {
        Self::fixed(0)
    }

    pub fn contains(&self, value: u32) -> bool {
        self.validate(value).is_ok()
    }
}

impl ValueBounds {
    fn validate_bounds(default: u32, min: u32, max: u32) -> Result<(), ValueBoundsError> {
        if min > max {
            return Err(ValueBoundsError::InvertedBounds { min, max });
        }
        if default < min {
            return Err(ValueBoundsError::DefaultBelowMin { default, min });
        }
        if default > max {
            return Err(ValueBoundsError::DefaultAboveMax { default, max });
        }

        Ok(())
    }

    pub fn validate(&self, value: u32) -> Result<(), BoundsViolation> {
        if value < self.min() {
            return Err(BoundsViolation::BelowMin {
                value,
                min: self.min(),
            });
        }

        if value > self.max() {
            return Err(BoundsViolation::AboveMax {
                value,
                max: self.max(),
            });
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_bounds_are_created() {
        let default: u32 = 20;
        let min: u32 = 10;
        let max: u32 = 30;

        let bounds = ValueBounds::new(default, min, max).unwrap();

        assert_eq!(bounds.default(), default);
        assert_eq!(bounds.min(), min);
        assert_eq!(bounds.max(), max);
    }

    #[test]
    fn zero_bounds_are_created() {
        let bounds = ValueBounds::zero();

        assert_eq!(bounds.default(), 0);
        assert_eq!(bounds.min(), 0);
        assert_eq!(bounds.max(), 0);
    }

    #[test]
    fn fixed_bounds_are_created() {
        let bounds = ValueBounds::fixed(50);

        assert_eq!(bounds.default(), 50);
        assert_eq!(bounds.min(), 50);
        assert_eq!(bounds.max(), 50);
    }

    #[test]
    fn equal_bounds_are_accepted() {
        assert!(ValueBounds::new(20, 20, 20).is_ok());
    }

    #[test]
    fn default_below_min_is_rejected() {
        let default = 10;
        let min = 20;
        let max = 30;

        assert_eq!(
            ValueBounds::new(default, min, max).unwrap_err(),
            ValueBoundsError::DefaultBelowMin { default, min }
        );
    }

    #[test]
    fn default_above_max_is_rejected() {
        let default = 40;
        let min = 20;
        let max = 30;

        assert_eq!(
            ValueBounds::new(default, min, max).unwrap_err(),
            ValueBoundsError::DefaultAboveMax { default, max }
        );
    }

    #[test]
    fn inverted_bounds_are_rejected() {
        let defaults = [25, 40, 30];

        let min = 40;
        let max = 30;

        for default in defaults {
            assert_eq!(
                ValueBounds::new(default, min, max).unwrap_err(),
                ValueBoundsError::InvertedBounds { min, max }
            );
        }
    }

    #[test]
    fn contains_accepts_valid_values() {
        let bounds = ValueBounds::new(20, 10, 30).unwrap();

        assert!(bounds.contains(15));
        assert!(bounds.contains(10));
        assert!(bounds.contains(30));
    }

    #[test]
    fn contains_rejects_invalid_values() {
        let bounds = ValueBounds::new(20, 10, 30).unwrap();

        assert!(!bounds.contains(5));
        assert!(!bounds.contains(35));
    }

    #[test]
    fn zero_bounds_accept_only_zero() {
        let bounds = ValueBounds::zero();

        assert!(bounds.contains(0));
        assert!(!bounds.contains(1));
        assert!(!bounds.contains(100));
        assert!(!bounds.contains(u32::MAX));
    }

    #[test]
    fn fixed_bounds_accept_only_fixed_value() {
        let bounds = ValueBounds::fixed(50);

        assert!(!bounds.contains(0));
        assert!(!bounds.contains(49));
        assert!(bounds.contains(50));
        assert!(!bounds.contains(51));
        assert!(!bounds.contains(u32::MAX));
    }

    #[test]
    fn default_below_min_error_is_formatted_correctly() {
        let default = 10;
        let min = 20;

        let message = ValueBoundsError::DefaultBelowMin { default, min }.to_string();

        assert_eq!(
            message,
            format!("The default value ({default}) is less than the minimum value ({min})")
        );
    }

    #[test]
    fn default_above_max_error_is_formatted_correctly() {
        let default = 40;
        let max = 30;

        let message = ValueBoundsError::DefaultAboveMax { default, max }.to_string();

        assert_eq!(
            message,
            format!("The default value ({default}) is greater than the maximum value ({max})")
        );
    }

    #[test]
    fn inverted_bounds_error_is_formatted_correctly() {
        let min = 40;
        let max = 30;

        let message = ValueBoundsError::InvertedBounds { min, max }.to_string();

        assert_eq!(
            message,
            format!("The minimum value ({min}) is greater than the maximum value ({max})")
        );
    }

    #[test]
    fn validate_accepts_value_within_bounds() {
        let min = 10;
        let max = 100;
        let bounds = ValueBounds::new((min + max) / 2, min, max).unwrap();

        assert!(bounds.validate(70).is_ok());
    }

    #[test]
    fn validate_accepts_boundary_values() {
        let min = 10;
        let max = 100;
        let bounds = ValueBounds::new((min + max) / 2, min, max).unwrap();

        assert!(bounds.validate(min).is_ok());
        assert!(bounds.validate(max).is_ok());
    }

    #[test]
    fn validate_rejects_value_below_min() {
        let min = 10;
        let max = 100;
        let bounds = ValueBounds::new((min + max) / 2, min, max).unwrap();

        let default = 5;
        assert_eq!(
            bounds.validate(default).unwrap_err(),
            BoundsViolation::BelowMin {
                value: default,
                min
            }
        );
    }

    #[test]
    fn validate_rejects_value_above_max() {
        let min = 10;
        let max = 100;
        let bounds = ValueBounds::new((min + max) / 2, min, max).unwrap();

        let default = 150;
        assert_eq!(
            bounds.validate(default).unwrap_err(),
            BoundsViolation::AboveMax {
                value: default,
                max
            }
        );
    }

    #[test]
    fn below_min_violation_is_formatted_correctly() {
        let min = 10;
        let default = 5;

        let message = BoundsViolation::BelowMin {
            value: default,
            min,
        }
        .to_string();

        assert_eq!(
            message,
            format!("Value ({default}) is below the minimum ({min})")
        );
    }

    #[test]
    fn above_max_violation_is_formatted_correctly() {
        let max = 10;
        let default = 15;

        let message = BoundsViolation::AboveMax {
            value: default,
            max,
        }
        .to_string();

        assert_eq!(
            message,
            format!("Value ({default}) is above the maximum ({max})")
        );
    }
}
