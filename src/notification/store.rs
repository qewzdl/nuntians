use super::Notification;

#[derive(Debug, PartialEq, Eq)]
pub enum StoreError {
    NotificationNotFound { id: u64 },
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StoreError::NotificationNotFound { id } => {
                write!(f, "Notification with ID {id} not found")
            }
        }
    }
}

impl std::error::Error for StoreError {}

#[derive(Debug, Default)]
pub struct Store {
    notifications: Vec<Notification>,
}

impl Store {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, notification: Notification) -> u64 {
        let notification_id = notification.id();

        self.notifications.push(notification);

        notification_id
    }

    pub fn remove(&mut self, notification_id: u64) -> Result<(), StoreError> {
        let previous_len = self.notifications.len();

        self.notifications
            .retain(|notification| notification.id() != notification_id);

        if previous_len == self.notifications.len() {
            return Err(StoreError::NotificationNotFound {
                id: notification_id,
            });
        }

        Ok(())
    }

    pub fn get(&self, notification_id: u64) -> Result<&Notification, StoreError> {
        self.notifications
            .iter()
            .find(|notification| notification.id() == notification_id)
            .ok_or(StoreError::NotificationNotFound {
                id: notification_id,
            })
    }

    pub fn get_mut(&mut self, notification_id: u64) -> Result<&mut Notification, StoreError> {
        self.notifications
            .iter_mut()
            .find(|notification| notification.id() == notification_id)
            .ok_or(StoreError::NotificationNotFound {
                id: notification_id,
            })
    }

    pub fn len(&self) -> usize {
        self.notifications.len()
    }

    pub fn is_empty(&self) -> bool {
        self.notifications.is_empty()
    }

    pub fn clear(&mut self) {
        self.notifications.clear();
    }

    pub fn iter(&self) -> impl Iterator<Item = &Notification> {
        self.notifications.iter()
    }

    pub fn contains(&self, notification_id: u64) -> bool {
        self.iter()
            .any(|notification| notification.id() == notification_id)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::config::Config;
    use crate::notification::{Behavior, Content, Kind, Resources};
    use crate::{
        config::{BehaviorSettings, SizeSettings},
        constraints::ValueBounds,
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

    fn create_default_test_notification() -> Notification {
        create_test_notification(&create_default_test_config())
    }

    #[test]
    fn store_is_created_empty() {
        let store = Store::new();

        assert!(store.is_empty());
    }

    #[test]
    fn notification_can_be_added() {
        let mut store = Store::new();

        assert_eq!(store.len(), 0);

        store.add(create_default_test_notification());

        assert_eq!(store.len(), 1);
    }

    #[test]
    fn notification_id_matches_returned_id() {
        let mut store = Store::new();

        let notification = create_default_test_notification();

        let expected_id = notification.id();
        let returned_id = store.add(notification);

        assert_eq!(expected_id, returned_id);
        assert_eq!(store.get(returned_id).unwrap().id(), expected_id);
    }

    #[test]
    fn notification_can_be_retrieved_by_id() {
        let mut store = Store::new();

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

        let id_1 = store.add(notification1);
        let id_2 = store.add(notification2);
        let id_3 = store.add(notification3);

        assert_eq!(store.get(id_1).unwrap().content.title(), "Title 1");
        assert_eq!(store.get(id_2).unwrap().content.title(), "Title 2");
        assert_eq!(store.get(id_3).unwrap().content.title(), "Title 3");
    }

    #[test]
    fn notification_can_be_modified() {
        let mut store = Store::new();

        let n_id = store.add(create_default_test_notification());

        store
            .get_mut(n_id)
            .unwrap()
            .content
            .set_body("Information.");

        assert_eq!(
            store.get(n_id).unwrap().content.body().unwrap(),
            "Information."
        )
    }

    #[test]
    fn notification_can_be_removed() {
        let mut store = Store::new();

        let notification1 = create_default_test_notification();
        let notification2 = create_default_test_notification();
        let notification3 = create_default_test_notification();

        let id_1 = store.add(notification1);
        let id_2 = store.add(notification2);
        let id_3 = store.add(notification3);

        assert!(store.get(id_2).is_ok());
        assert!(store.remove(id_2).is_ok());
        assert_eq!(
            store.get(id_2).unwrap_err(),
            StoreError::NotificationNotFound { id: id_2 }
        );
        assert!(store.get(id_1).is_ok());
        assert!(store.get(id_3).is_ok());
    }

    #[test]
    fn unknown_notification_id_returns_error() {
        let mut store = Store::new();

        store.add(create_default_test_notification());
        let unknown_id = 0;

        assert_eq!(
            store.get(unknown_id).unwrap_err(),
            StoreError::NotificationNotFound { id: unknown_id }
        );
        assert_eq!(
            store.get_mut(unknown_id).unwrap_err(),
            StoreError::NotificationNotFound { id: unknown_id }
        );
    }

    #[test]
    fn removing_unknown_notification_returns_error() {
        let mut store = Store::new();

        let id = store.add(create_default_test_notification());
        let unknown_id = 0;
        let length = store.len();

        assert_eq!(
            store.remove(unknown_id).unwrap_err(),
            StoreError::NotificationNotFound { id: unknown_id }
        );
        assert_eq!(store.len(), length);
        assert!(store.get(id).is_ok());
    }

    #[test]
    fn notification_not_found_error_is_formatted_correctly() {
        let unknown_id = 0;

        let message = StoreError::NotificationNotFound { id: unknown_id }.to_string();

        assert_eq!(
            message,
            format!("Notification with ID {unknown_id} not found")
        );
    }

    #[test]
    fn store_error_has_no_source() {
        let unknown_id = 0;

        let error = StoreError::NotificationNotFound { id: unknown_id };

        assert!(error.source().is_none());
    }

    #[test]
    fn store_length_is_updated_after_addition() {
        let mut store = Store::new();

        let before = store.len();
        store.add(create_default_test_notification());

        assert_eq!(store.len() - 1, before);
    }

    #[test]
    fn store_length_is_updated_after_removal() {
        let mut store = Store::new();

        let id = store.add(create_default_test_notification());
        store.add(create_default_test_notification());

        let before = store.len();

        store.remove(id).unwrap();

        assert_eq!(store.len() + 1, before);
    }

    #[test]
    fn store_is_not_empty_after_addition() {
        let mut store = Store::new();

        assert!(store.is_empty());

        store.add(create_default_test_notification());

        assert!(!store.is_empty());
    }

    #[test]
    fn store_is_empty_after_removing_last_notification() {
        let mut store = Store::new();

        let id = store.add(create_default_test_notification());

        store.remove(id).unwrap();

        assert!(store.is_empty());
    }

    #[test]
    fn store_contains_existing_notification() {
        let mut store = Store::new();

        let id_1 = store.add(create_default_test_notification());
        let id_2 = store.add(create_default_test_notification());
        let id_3 = store.add(create_default_test_notification());

        assert!(store.contains(id_1));
        assert!(store.contains(id_2));
        assert!(store.contains(id_3));
    }

    #[test]
    fn store_does_not_contain_unknown_notification() {
        let mut store = Store::new();

        assert!(!store.contains(0));

        let id_1 = store.add(create_default_test_notification());
        let id_2 = store.add(create_default_test_notification());

        assert!(store.contains(id_1));
        assert!(store.contains(id_2));

        store.remove(id_2).unwrap();

        let id_3 = store.add(create_default_test_notification());

        assert!(!store.contains(id_2));
        assert!(store.contains(id_3));
    }

    #[test]
    fn store_can_be_cleared() {
        let mut store = Store::new();

        store.add(create_default_test_notification());

        assert!(!store.is_empty());

        store.clear();

        assert!(store.is_empty());
    }

    #[test]
    fn clearing_empty_store_is_safe() {
        let mut store = Store::new();

        assert!(store.is_empty());

        store.clear();

        assert!(store.is_empty());
    }

    #[test]
    fn iterator_returns_all_notifications() {
        let mut store = Store::new();

        store.add(create_default_test_notification());
        store.add(create_default_test_notification());

        assert_eq!(store.iter().count(), store.len());
    }

    #[test]
    fn iterator_preserves_insertion_order() {
        let mut store = Store::new();

        let expected_ids = [
            store.add(create_default_test_notification()),
            store.add(create_default_test_notification()),
            store.add(create_default_test_notification()),
        ];

        assert!(
            store
                .iter()
                .map(|notification| notification.id())
                .eq(expected_ids)
        );
    }

    #[test]
    fn empty_store_iterator_returns_no_notifications() {
        let store = Store::new();

        assert!(store.iter().next().is_none());
    }
}
