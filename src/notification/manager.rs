use super::Notification;

#[derive(Debug, PartialEq, Eq)]
pub enum ManagerError {
    NotificationNotFound { id: u64 },
}

impl std::fmt::Display for ManagerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ManagerError::NotificationNotFound { id } => {
                write!(f, "Notification with ID {id} not found")
            }
        }
    }
}

impl std::error::Error for ManagerError {}

#[derive(Debug, Default)]
pub struct Manager {
    notification_list: Vec<Notification>,
}

impl Manager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, notification: Notification) -> u64 {
        let notification_id = notification.id();

        self.notification_list.push(notification);

        notification_id
    }

    pub fn remove(&mut self, notification_id: u64) -> Result<(), ManagerError> {
        let previous_len = self.notification_list.len();

        self.notification_list
            .retain(|notification| notification.id() != notification_id);

        if previous_len == self.notification_list.len() {
            return Err(ManagerError::NotificationNotFound {
                id: notification_id,
            });
        }

        Ok(())
    }

    pub fn notification(&self, notification_id: u64) -> Result<&Notification, ManagerError> {
        self.notification_list
            .iter()
            .find(|notification| notification.id() == notification_id)
            .ok_or(ManagerError::NotificationNotFound {
                id: notification_id,
            })
    }

    pub fn notification_mut(
        &mut self,
        notification_id: u64,
    ) -> Result<&mut Notification, ManagerError> {
        self.notification_list
            .iter_mut()
            .find(|notification| notification.id() == notification_id)
            .ok_or(ManagerError::NotificationNotFound {
                id: notification_id,
            })
    }

    pub fn display_notifications(&self) {
        println!();
        println!("===================================");
        for notification in &self.notification_list {
            println!(
                "[{}] {}: {}",
                notification.kind().name(),
                notification.id(),
                notification.content.title()
            );
        }
        println!("===================================");
    }
}

#[cfg(test)]
mod test {
    use crate::config::Config;
    use crate::notification::manager::ManagerError;
    use crate::notification::{Behavior, Content, Kind, Manager, Notification, Resources};
    use crate::{
        constraints::ValueBounds,
        notification::config::{BehaviorSettings, SizeSettings},
    };
    use std::error::Error;
    use std::sync::Arc;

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
    fn manager_is_created_empty() {
        let manager = Manager::new();

        assert!(manager.notification_list.is_empty());
    }

    #[test]
    fn notification_can_be_added() {
        let mut manager = Manager::new();

        let config = create_default_test_config();
        let notification = create_test_notification(&config);

        assert_eq!(manager.notification_list.len(), 0);

        manager.add(notification);

        assert_eq!(manager.notification_list.len(), 1);
    }

    #[test]
    fn notification_id_matches_returned_id() {
        let mut manager = Manager::new();

        let config = create_default_test_config();
        let notification = create_test_notification(&config);

        let expected_id = notification.id();
        let returned_id = manager.add(notification);

        assert_eq!(expected_id, returned_id);
        assert_eq!(manager.notification(returned_id).unwrap().id(), expected_id);
    }

    #[test]
    fn notification_can_be_retrieved_by_id() {
        let mut manager = Manager::new();

        let config = create_default_test_config();
        let notification1 = Notification::new(
            Content::new("Title 1", None),
            Behavior::new(None, true, Arc::clone(&config.behavior_settings)).unwrap(),
            None,
            Kind::Success,
            None,
            Resources::new(None, None),
            &config,
        )
        .unwrap();
        let notification2 = Notification::new(
            Content::new("Title 2", None),
            Behavior::new(None, true, Arc::clone(&config.behavior_settings)).unwrap(),
            None,
            Kind::Success,
            None,
            Resources::new(None, None),
            &config,
        )
        .unwrap();
        let notification3 = Notification::new(
            Content::new("Title 3", None),
            Behavior::new(None, true, Arc::clone(&config.behavior_settings)).unwrap(),
            None,
            Kind::Success,
            None,
            Resources::new(None, None),
            &config,
        )
        .unwrap();

        let n1_id = manager.add(notification1);
        let n2_id = manager.add(notification2);
        let n3_id = manager.add(notification3);

        assert_eq!(
            manager.notification(n1_id).unwrap().content.title(),
            "Title 1"
        );
        assert_eq!(
            manager.notification(n2_id).unwrap().content.title(),
            "Title 2"
        );
        assert_eq!(
            manager.notification(n3_id).unwrap().content.title(),
            "Title 3"
        );
    }

    #[test]
    fn notification_can_be_modified() {
        let mut manager = Manager::new();

        let config = create_default_test_config();
        let notification = create_test_notification(&config);

        let n_id = manager.add(notification);

        manager
            .notification_mut(n_id)
            .unwrap()
            .content
            .set_body("Information.");

        assert_eq!(
            manager.notification(n_id).unwrap().content.body().unwrap(),
            "Information."
        )
    }

    #[test]
    fn notification_can_be_removed() {
        let mut manager = Manager::new();

        let config = create_default_test_config();
        let notification1 = create_test_notification(&config);
        let notification2 = create_test_notification(&config);
        let notification3 = create_test_notification(&config);

        let n1_id = manager.add(notification1);
        let n2_id = manager.add(notification2);
        let n3_id = manager.add(notification3);

        assert!(manager.notification(n2_id).is_ok());
        assert!(manager.remove(n2_id).is_ok());
        assert_eq!(
            manager.notification(n2_id).unwrap_err(),
            ManagerError::NotificationNotFound { id: n2_id }
        );
        assert!(manager.notification(n1_id).is_ok());
        assert!(manager.notification(n3_id).is_ok());
    }

    #[test]
    fn unknown_notification_id_returns_error() {
        let mut manager = Manager::new();

        let config = create_default_test_config();
        let notification = create_test_notification(&config);

        manager.add(notification);
        let unknown_id = 0;

        assert_eq!(
            manager.notification(unknown_id).unwrap_err(),
            ManagerError::NotificationNotFound { id: unknown_id }
        );
        assert_eq!(
            manager.notification_mut(unknown_id).unwrap_err(),
            ManagerError::NotificationNotFound { id: unknown_id }
        );
    }

    #[test]
    fn removing_unknown_notification_returns_error() {
        let mut manager = Manager::new();

        let config = create_default_test_config();
        let notification = create_test_notification(&config);

        let n_id = manager.add(notification);
        let unknown_id = 0;
        let length = manager.notification_list.len();

        assert_eq!(
            manager.remove(unknown_id).unwrap_err(),
            ManagerError::NotificationNotFound { id: unknown_id }
        );
        assert_eq!(manager.notification_list.len(), length);
        assert!(manager.notification(n_id).is_ok());
    }

    #[test]
    fn notification_not_found_error_is_formatted_correctly() {
        let unknown_id = 0;

        let message = ManagerError::NotificationNotFound { id: unknown_id }.to_string();

        assert_eq!(
            message,
            format!("Notification with ID {unknown_id} not found")
        );
    }

    #[test]
    fn manager_error_has_no_source() {
        let unknown_id = 0;

        let error = ManagerError::NotificationNotFound { id: unknown_id };

        assert!(error.source().is_none());
    }
}
