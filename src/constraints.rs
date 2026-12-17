#[derive(Debug, PartialEq, Eq)]
pub struct ValueBounds {
    default: u32,
    min: u32,
    max: u32,
}

impl ValueBounds {
    pub fn new(default: u32, min: u32, max: u32) -> Result<Self, String> {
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

    pub fn contains(&self, value: &u32) -> bool {
        (self.min..=self.max).contains(value)
    }
}

impl ValueBounds {
    fn validate_bounds(default: u32, min: u32, max: u32) -> Result<(), String> {
        if !(min..=max).contains(&default) {
            return Err(String::from("[ValueBounds] Invalid value bounds"));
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
        assert!(ValueBounds::new(10, 20, 30).is_err());
    }

    #[test]
    fn default_above_max_is_rejected() {
        assert!(ValueBounds::new(40, 20, 30).is_err());
    }

    #[test]
    fn inverted_bounds_are_rejected() {
        assert!(ValueBounds::new(25, 40, 30).is_err());
        assert!(ValueBounds::new(40, 40, 30).is_err());
        assert!(ValueBounds::new(30, 40, 30).is_err());
    }

    #[test]
    fn contains_accepts_valid_values() {
        let bounds = ValueBounds::new(20, 10, 30).unwrap();

        assert!(bounds.contains(&15));
        assert!(bounds.contains(&10));
        assert!(bounds.contains(&30));
    }

    #[test]
    fn contains_rejects_invalid_values() {
        let bounds = ValueBounds::new(20, 10, 30).unwrap();

        assert!(!bounds.contains(&5));
        assert!(!bounds.contains(&35));
    }

    #[test]
    fn zero_bounds_accept_only_zero() {
        let bounds = ValueBounds::zero();

        assert!(bounds.contains(&0));
        assert!(!bounds.contains(&1));
        assert!(!bounds.contains(&100));
        assert!(!bounds.contains(&u32::MAX));
    }

    #[test]
    fn fixed_bounds_accept_only_fixed_value() {
        let bounds = ValueBounds::fixed(50);

        assert!(!bounds.contains(&0));
        assert!(!bounds.contains(&49));
        assert!(bounds.contains(&50));
        assert!(!bounds.contains(&51));
        assert!(!bounds.contains(&u32::MAX));
    }
}
