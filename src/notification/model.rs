use std::sync::Arc;

use crate::geometry::Size2D;
use crate::identity::IdGenerator;

use super::config::Config;
use super::{Behavior, Content, Kind, Resources, Size};

static NOTIFICATION_IDS: IdGenerator = IdGenerator::new();

#[derive(Debug)]
pub struct Notification {
    id: u64,
    pub content: Content,
    pub behavior: Behavior,
    pub size: Size,
    kind: Kind,
    source: Option<String>,
    pub resources: Resources,
}

impl Notification {
    pub fn new(
        content: Content,
        behavior: Behavior,
        size: Option<Size>,
        kind: Kind,
        source: Option<String>,
        resources: Resources,
        config: &Config,
    ) -> Result<Self, String> {
        let size = size.map_or_else(
            || {
                Size::new(
                    Size2D::new(
                        config.size_settings.width_bounds.default(),
                        config.size_settings.height_bounds.default(),
                    ),
                    Arc::clone(&config.size_settings),
                )
            },
            Ok,
        )?;

        let instance = Self {
            id: NOTIFICATION_IDS.generate_id(),
            content,
            behavior,
            size,
            kind,
            source,
            resources,
        };

        Ok(instance)
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn print(&self) {
        println!();
        println!("===================================");
        println!("ID: {}", self.id());
        println!("-----------------------------------");
        println!("Title: {}", self.content.title());
        println!("Body: {}", self.content.body().unwrap_or("None"));
        println!("-----------------------------------");
        println!("Duration: {}", self.behavior.duration());
        println!("Dismissible: {}", self.behavior.is_dismissible());
        println!("-----------------------------------");
        println!("Width: {}", self.size.width());
        println!("Height: {}", self.size.height());
        println!("Area: {}", self.size.area());
        println!("-----------------------------------");
        println!("Kind: {}", self.kind.name());
        println!("-----------------------------------");
        println!("Source: {}", self.source.as_deref().unwrap_or("None"));
        println!("Icon: {}", self.resources.icon().unwrap_or("None"));
        println!("Sound: {}", self.resources.sound().unwrap_or("None"));
        println!("===================================");
    }

    pub fn kind(&self) -> &Kind {
        &self.kind
    }

    pub fn set_kind(&mut self, kind: Kind) {
        self.kind = kind;
    }

    pub fn source(&self) -> Option<&str> {
        self.source.as_deref()
    }

    pub fn set_source(&mut self, source: impl Into<String>) {
        self.source = Some(source.into());
    }

    pub fn clear_source(&mut self) {
        self.source = None;
    }
}

#[cfg(test)]
mod test {
    use crate::{
        constraints::ValueBounds,
        notification::config::{BehaviorSettings, SizeSettings},
    };

    use super::*;

    fn create_default_test_config() -> Config {
        Config::new(
            BehaviorSettings::new(ValueBounds::new(3000, 0, 60000).unwrap()),
            SizeSettings::new(
                ValueBounds::new(480, 100, 2480).unwrap(),
                ValueBounds::new(180, 100, 2480).unwrap(),
            ),
        )
    }

    fn create_test_notification(config: &Config) -> Notification {
        let content = Content::new(String::from("Title"), None);
        let behavior = Behavior::new(None, true, Arc::clone(&config.behavior_settings)).unwrap();
        let resources = Resources::new(None, None);

        Notification::new(
            content,
            behavior,
            None,
            Kind::Success,
            None,
            resources,
            config,
        )
        .unwrap()
    }

    #[test]
    fn notification_is_created_correctly() {
        let config = create_default_test_config();
        let notification = create_test_notification(&config);

        assert_eq!(notification.content.title(), "Title");
        assert!(notification.content.body().is_none());
        assert_eq!(
            notification.behavior.duration(),
            config.behavior_settings.duration_bounds.default()
        );
        assert!(notification.behavior.is_dismissible());
        assert_eq!(notification.size.width(), 480);
        assert_eq!(notification.size.height(), 180);
        assert_eq!(notification.kind(), &Kind::Success);
        assert!(notification.source().is_none());
        assert!(notification.resources.icon().is_none());
        assert!(notification.resources.sound().is_none());
    }

    #[test]
    fn default_size_is_used_when_none() {
        let config = create_default_test_config();
        let notification = create_test_notification(&config);

        assert_eq!(notification.size.width(), 480);
        assert_eq!(notification.size.height(), 180);
    }

    #[test]
    fn notifications_have_unique_ids() {
        let config = create_default_test_config();
        let notification1 = create_test_notification(&config);
        let notification2 = create_test_notification(&config);

        assert_ne!(notification1.id(), notification2.id());
    }

    #[test]
    fn custom_size_overrides_default() {
        let config = create_default_test_config();
        let notification = Notification::new(
            Content::new("Title", None),
            Behavior::new(None, true, Arc::clone(&config.behavior_settings)).unwrap(),
            Some(Size::new(Size2D::new(100, 2480), Arc::clone(&config.size_settings)).unwrap()),
            Kind::Success,
            Some(String::from("System")),
            Resources::new(None, None),
            &config,
        )
        .unwrap();

        assert_eq!(notification.size.width(), 100);
        assert_eq!(notification.size.height(), 2480);
    }

    #[test]
    fn optional_properties_are_preserved() {
        let config = create_default_test_config();

        let notification = Notification::new(
            Content::new("Title", Some(String::from("Notification info."))),
            Behavior::new(None, true, Arc::clone(&config.behavior_settings)).unwrap(),
            None,
            Kind::Success,
            Some(String::from("System")),
            Resources::new(
                Some(String::from("/icons/icon.png")),
                Some(String::from("/sounds/sound.mp3")),
            ),
            &config,
        )
        .unwrap();

        assert_eq!(notification.content.body(), Some("Notification info."));
        assert_eq!(notification.source(), Some("System"));
        assert_eq!(notification.resources.icon(), Some("/icons/icon.png"));
        assert_eq!(notification.resources.sound(), Some("/sounds/sound.mp3"));
    }

    #[test]
    fn kind_can_be_updated() {
        let config = create_default_test_config();
        let mut notification = create_test_notification(&config);

        assert_ne!(notification.kind(), &Kind::Error);
        notification.set_kind(Kind::Error);
        assert_eq!(notification.kind(), &Kind::Error);
    }

    #[test]
    fn source_can_be_replaced() {
        let config = create_default_test_config();

        let mut notification = Notification::new(
            Content::new("Title", None),
            Behavior::new(None, true, Arc::clone(&config.behavior_settings)).unwrap(),
            None,
            Kind::Success,
            Some(String::from("System")),
            Resources::new(None, None),
            &config,
        )
        .unwrap();

        notification.set_source("VS Code");
        assert_eq!(notification.source(), Some("VS Code"));
    }

    #[test]
    fn source_can_be_cleared() {
        let config = create_default_test_config();
        let mut notification = Notification::new(
            Content::new("Title", None),
            Behavior::new(None, true, Arc::clone(&config.behavior_settings)).unwrap(),
            None,
            Kind::Success,
            Some(String::from("System")),
            Resources::new(None, None),
            &config,
        )
        .unwrap();

        notification.clear_source();
        assert_eq!(notification.source(), None);
    }

    #[test]
    fn notification_id_preserved_after_updates() {
        let config = create_default_test_config();
        let mut notification = create_test_notification(&config);

        let notification_id = notification.id();

        notification.set_kind(Kind::Info);
        notification.set_source("Browser");
        notification.resources.set_icon("icon.png");
        notification.resources.set_sound("sound.mp3");
        assert!(notification.behavior.set_duration(200).is_ok());
        assert!(notification.size.set(Size2D::new(200, 200)).is_ok());

        assert_eq!(notification.id(), notification_id);
    }

    #[test]
    fn notifications_have_independent_state() {
        let config = create_default_test_config();
        let mut notification1 = create_test_notification(&config);
        let notification2 = create_test_notification(&config);

        let n2_duration = notification2.behavior.duration();
        let n2_width = notification2.size.width();
        let n2_height = notification2.size.height();

        assert!(notification1.behavior.set_duration(200).is_ok());
        assert!(notification1.size.set(Size2D::new(200, 200)).is_ok());

        assert_eq!(notification2.behavior.duration(), n2_duration);
        assert_eq!(notification2.size.width(), n2_width);
        assert_eq!(notification2.size.height(), n2_height);
    }

    #[test]
    fn notification_outlives_config() {
        let mut notification = {
            let config = create_default_test_config();

            create_test_notification(&config)
        };

        assert_eq!(notification.behavior.duration(), 3000);
        assert!(notification.behavior.set_duration(5000).is_ok());
        notification.behavior.reset_duration();
        assert_eq!(notification.behavior.duration(), 3000);
    }

    #[test]
    fn clearing_absent_source_is_safe() {
        let config = create_default_test_config();
        let mut notification = create_test_notification(&config);

        assert_eq!(notification.source(), None);
        notification.clear_source();
        assert_eq!(notification.source(), None);
    }
}
