use crate::geometry::Size2D;

use super::Config;

pub struct Size {
    width: u32,
    height: u32,
}

impl Size {
    pub fn new(size: Size2D, settings: &Config) -> Result<Self, String> {
        Self::validate_size(size, settings)?;

        Ok(Self {
            width: size.width,
            height: size.height,
        })
    }

    pub fn set(&mut self, size: Size2D, settings: &Config) -> Result<(), String> {
        Self::validate_size(size, settings)?;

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

    pub fn area(&self) -> u32 {
        self.width * self.height
    }
}

impl Size {
    pub fn validate_size(size: Size2D, settings: &Config) -> Result<(), String> {
        let error_base = String::from("[Notification/Size] Invalid size value");

        if !settings.size().width.value_bounds.contains(&size.width) {
            let error = format!("{}: width", error_base);

            return Err(error);
        }

        if !settings.size().height.value_bounds.contains(&size.height) {
            let error = format!("{}: height", error_base);

            return Err(error);
        }

        Ok(())
    }
}
