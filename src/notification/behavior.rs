use super::Config;

#[derive(Clone)]
pub struct Behavior {
    duration: u32,
    dismissible: bool,
}

impl Behavior {
    pub fn new(duration: u32, dismissible: bool, settings: &Config) -> Result<Self, String> {
        Self::validate_duration(duration, settings)?;

        Ok(Self {
            duration,
            dismissible,
        })
    }

    pub fn duration(&self) -> u32 {
        self.duration
    }

    pub fn set_duration(&mut self, duration: u32, settings: &Config) -> Result<(), String> {
        Self::validate_duration(duration, settings)?;

        self.duration = duration;

        Ok(())
    }

    pub fn reset_duration(&mut self, settings: &Config) {
        self.duration = settings.behavior().duration.value_bounds.default();
    }

    pub fn is_dismissible(&self) -> bool {
        self.dismissible
    }
}

impl Behavior {
    pub fn validate_duration(duration: u32, settings: &Config) -> Result<(), String> {
        if !settings
            .behavior()
            .duration
            .value_bounds
            .contains(&duration)
        {
            let error = String::from("[Notification/Behavior] Invalid duration value");

            return Err(error);
        }

        Ok(())
    }
}
