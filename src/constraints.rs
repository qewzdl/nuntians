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
}

impl ValueBounds {
    fn validate_bounds(default: u32, min: u32, max: u32) -> Result<(), String> {
        if !(min..=max).contains(&default) {
            return Err(String::from("[ValueBounds] Invalid value bounds"));
        }

        Ok(())
    }

    pub fn contains(&self, value: &u32) -> bool {
        (self.min..=self.max).contains(value)
    }
}
