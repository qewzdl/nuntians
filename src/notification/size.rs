use std::fmt;
use std::sync::Arc;

use crate::geometry::Size2D;

use super::config::SizeSettings;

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
    pub fn new(size: Size2D, settings: Arc<SizeSettings>) -> Result<Self, String> {
        let instance = Self {
            width: size.width,
            height: size.height,
            settings,
        };

        instance.validate_size(size)?;

        Ok(instance)
    }

    pub fn set(&mut self, size: Size2D) -> Result<(), String> {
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
    pub fn validate_size(&self, size: Size2D) -> Result<(), String> {
        let error_base = String::from("[Notification/Size] Invalid size value");

        if !self.settings.width_bounds.contains(&size.width) {
            let error = format!("{}: width", error_base);

            return Err(error);
        }

        if !self.settings.height_bounds.contains(&size.height) {
            let error = format!("{}: height", error_base);

            return Err(error);
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use std::sync::Arc;

    use crate::{
        config::SizeSettings, constraints::ValueBounds, geometry::Size2D, notification::Size,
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
    fn invalid_width_is_rejected() {
        let config = create_default_test_config();

        assert!(Size::new(Size2D::new(0, 500), Arc::clone(&config)).is_err());
        assert!(Size::new(Size2D::new(1500, 500), Arc::clone(&config)).is_err());
    }

    #[test]
    fn invalid_height_is_rejected() {
        let config = create_default_test_config();

        assert!(Size::new(Size2D::new(100, 0), Arc::clone(&config)).is_err());
        assert!(Size::new(Size2D::new(100, 1500), Arc::clone(&config)).is_err());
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
        assert!(size.set(Size2D::new(900, 20)).is_err());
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
}
