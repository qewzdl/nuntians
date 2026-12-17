use std::fmt;
use std::sync::Arc;

use crate::constraints::BoundsViolation;
use crate::geometry::Size2D;

use super::config::SizeSettings;

#[derive(Debug, PartialEq, Eq)]
pub enum SizeDimension {
    Width,
    Height,
}

impl fmt::Display for SizeDimension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SizeDimension::Width => f.write_str("width"),
            SizeDimension::Height => f.write_str("height"),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum SizeError {
    InvalidSize {
        dimension: SizeDimension,
        bounds_violation: BoundsViolation,
    },
}

impl fmt::Display for SizeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SizeError::InvalidSize {
                dimension,
                bounds_violation,
            } => {
                write!(f, "Invalid notification {dimension}: {bounds_violation}")
            }
        }
    }
}

impl std::error::Error for SizeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            SizeError::InvalidSize {
                bounds_violation, ..
            } => Some(bounds_violation),
        }
    }
}

pub struct Size {
    width: u32,
    height: u32,
    settings: Arc<SizeSettings>,
}

impl PartialEq for Size {
    fn eq(&self, other: &Self) -> bool {
        self.width == other.width && self.height == other.height
    }
}

impl Eq for Size {}

impl fmt::Debug for Size {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Size")
            .field("width", &self.width)
            .field("height", &self.height)
            .finish()
    }
}

impl Size {
    pub fn new(size: Size2D, settings: Arc<SizeSettings>) -> Result<Self, SizeError> {
        let instance = Self {
            width: size.width,
            height: size.height,
            settings,
        };

        instance.validate_size(size)?;

        Ok(instance)
    }

    pub fn set(&mut self, size: Size2D) -> Result<(), SizeError> {
        self.validate_size(size)?;

        self.width = size.width;
        self.height = size.height;

        Ok(())
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn area(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}

impl Size {
    pub fn validate_size(&self, size: Size2D) -> Result<(), SizeError> {
        self.settings
            .width_bounds
            .validate(size.width)
            .map_err(|error| SizeError::InvalidSize {
                dimension: SizeDimension::Width,
                bounds_violation: error,
            })?;

        self.settings
            .height_bounds
            .validate(size.height)
            .map_err(|error| SizeError::InvalidSize {
                dimension: SizeDimension::Height,
                bounds_violation: error,
            })?;

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use std::{error::Error, sync::Arc};

    use crate::{
        config::SizeSettings,
        constraints::{BoundsViolation, ValueBounds},
        geometry::Size2D,
        notification::{
            Size,
            size::{SizeDimension, SizeError},
        },
    };

    fn create_test_config(
        width_bounds: ValueBounds,
        height_bounds: ValueBounds,
    ) -> Arc<SizeSettings> {
        Arc::new(SizeSettings::new(width_bounds, height_bounds))
    }

    fn create_default_test_config() -> Arc<SizeSettings> {
        create_test_config(
            ValueBounds::new(100, 50, 1000).unwrap(),
            ValueBounds::new(100, 50, 1000).unwrap(),
        )
    }

    #[test]
    fn valid_size_is_created() {
        let config = create_default_test_config();

        let size_result = Size::new(Size2D::new(75, 500), Arc::clone(&config));

        assert!(size_result.is_ok());

        let size = size_result.unwrap();

        assert_eq!(size.width(), 75);
        assert_eq!(size.height(), 500);
    }

    #[test]
    fn width_below_min_is_rejected() {
        let config = create_default_test_config();

        let min = config.width_bounds.min();
        let value = 0;

        assert_eq!(
            Size::new(Size2D::new(value, 500), Arc::clone(&config)).unwrap_err(),
            SizeError::InvalidSize {
                dimension: SizeDimension::Width,
                bounds_violation: BoundsViolation::BelowMin { value, min }
            }
        );
    }

    #[test]
    fn width_above_max_is_rejected() {
        let config = create_default_test_config();

        let max = config.width_bounds.max();
        let value = 1500;

        assert_eq!(
            Size::new(Size2D::new(value, 500), Arc::clone(&config)).unwrap_err(),
            SizeError::InvalidSize {
                dimension: SizeDimension::Width,
                bounds_violation: BoundsViolation::AboveMax { value, max }
            }
        );
    }

    #[test]
    fn height_below_min_is_rejected() {
        let config = create_default_test_config();

        let min = config.height_bounds.min();
        let value = 0;

        assert_eq!(
            Size::new(Size2D::new(100, value), Arc::clone(&config)).unwrap_err(),
            SizeError::InvalidSize {
                dimension: SizeDimension::Height,
                bounds_violation: BoundsViolation::BelowMin { value, min }
            }
        );
    }

    #[test]
    fn height_above_max_is_rejected() {
        let config = create_default_test_config();

        let max = config.height_bounds.max();
        let value = 1500;

        assert_eq!(
            Size::new(Size2D::new(100, value), Arc::clone(&config)).unwrap_err(),
            SizeError::InvalidSize {
                dimension: SizeDimension::Height,
                bounds_violation: BoundsViolation::AboveMax { value, max }
            }
        );
    }

    #[test]
    fn boundary_dimensions_are_accepted() {
        let width_bounds = ValueBounds::new(50, 10, 100).unwrap();
        let height_bounds = ValueBounds::new(25, 5, 50).unwrap();

        let config = Arc::new(SizeSettings::new(width_bounds, height_bounds));

        assert!(Size::new(Size2D::new(10, 5), Arc::clone(&config)).is_ok());
        assert!(Size::new(Size2D::new(100, 50), Arc::clone(&config)).is_ok());
    }

    #[test]
    fn size_can_be_updated() {
        let config = create_default_test_config();

        let mut size = Size::new(Size2D::new(75, 500), Arc::clone(&config)).unwrap();

        assert!(size.set(Size2D::new(120, 800)).is_ok());
        assert_eq!(size.width(), 120);
        assert_eq!(size.height(), 800);
    }

    #[test]
    fn invalid_update_preserves_size() {
        let config = create_default_test_config();

        let mut size = Size::new(Size2D::new(75, 500), Arc::clone(&config)).unwrap();

        assert!(size.set(Size2D::new(20, 900)).is_err());

        assert_eq!(size.width(), 75);
        assert_eq!(size.height(), 500);

        assert!(size.set(Size2D::new(900, 20)).is_err());

        assert_eq!(size.width(), 75);
        assert_eq!(size.height(), 500);

        assert!(size.set(Size2D::new(20, 20)).is_err());

        assert_eq!(size.width(), 75);
        assert_eq!(size.height(), 500);
    }

    #[test]
    fn area_is_calculated_correctly() {
        let config = create_default_test_config();

        let size = Size::new(Size2D::new(50, 100), Arc::clone(&config)).unwrap();

        assert_eq!(size.area(), 50 * 100);
    }

    #[test]
    fn area_does_not_overflow() {
        let config = create_test_config(
            ValueBounds::new(0, 0, u32::MAX).unwrap(),
            ValueBounds::new(0, 0, u32::MAX).unwrap(),
        );

        let size = Size::new(Size2D::new(100_000, 100_000), Arc::clone(&config)).unwrap();

        assert!(size.area() > u64::from(u32::MAX));
        assert_eq!(size.area(), 10_000_000_000);
    }

    #[test]
    fn width_error_is_formatted_correctly() {
        let min = 100;
        let max = 500;

        let mut value = 50;

        let message1 = SizeError::InvalidSize {
            dimension: SizeDimension::Width,
            bounds_violation: BoundsViolation::BelowMin { value, min },
        }
        .to_string();

        assert_eq!(
            message1,
            format!("Invalid notification width: Value ({value}) is below the minimum ({min})")
        );

        value = 600;

        let message2 = SizeError::InvalidSize {
            dimension: SizeDimension::Width,
            bounds_violation: BoundsViolation::AboveMax { value, max },
        }
        .to_string();

        assert_eq!(
            message2,
            format!("Invalid notification width: Value ({value}) is above the maximum ({max})")
        );
    }

    #[test]
    fn height_error_is_formatted_correctly() {
        let min = 100;
        let max = 500;

        let mut value = 50;

        let message1 = SizeError::InvalidSize {
            dimension: SizeDimension::Height,
            bounds_violation: BoundsViolation::BelowMin { value, min },
        }
        .to_string();

        assert_eq!(
            message1,
            format!("Invalid notification height: Value ({value}) is below the minimum ({min})")
        );

        value = 600;

        let message2 = SizeError::InvalidSize {
            dimension: SizeDimension::Height,
            bounds_violation: BoundsViolation::AboveMax { value, max },
        }
        .to_string();

        assert_eq!(
            message2,
            format!("Invalid notification height: Value ({value}) is above the maximum ({max})")
        );
    }

    #[test]
    fn size_error_preserves_source() {
        let min = 100;
        let value = 50;

        let error = SizeError::InvalidSize {
            dimension: SizeDimension::Height,
            bounds_violation: BoundsViolation::BelowMin { value, min },
        };

        let source = error.source().unwrap();
        let bounds_violation_error = source.downcast_ref::<BoundsViolation>();

        assert_eq!(
            bounds_violation_error,
            Some(&BoundsViolation::BelowMin { value, min })
        );
    }
}
