use std::fmt;
use std::sync::Arc;

use crate::config::BehaviorSettings;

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
    ) -> Result<Self, String> {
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

    pub fn set_duration(&mut self, duration: u32) -> Result<(), String> {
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
    fn validate_duration(&self, duration: u32) -> Result<(), String> {
        if !self.settings.duration_bounds.contains(&duration) {
            let error = String::from("[Notification/Behavior] Invalid duration value");

            return Err(error);
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::{config::BehaviorSettings, constraints::ValueBounds};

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
    fn invalid_duration_is_rejected() {
        let config = create_test_config(ValueBounds::new(20, 10, 30).unwrap());

        let behavior1 = Behavior::new(Some(40), true, Arc::clone(&config));
        assert!(behavior1.is_err());

        let behavior2 = Behavior::new(Some(5), true, Arc::clone(&config));
        assert!(behavior2.is_err());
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
}
