use super::Notification;

pub struct Manager {
    notification_list: Vec<Notification>,
}

impl Default for Manager {
    fn default() -> Self {
        Self::new()
    }
}

impl Manager {
    pub fn new() -> Self {
        Self {
            notification_list: Vec::new(),
        }
    }

    pub fn add(&mut self, notification: Notification) -> u64 {
        let notification_id = notification.id();

        self.notification_list.push(notification);

        notification_id
    }

    pub fn remove(&mut self, notification_id: u64) -> Result<(), String> {
        let previous_len = self.notification_list.len();

        self.notification_list
            .retain(|notification| notification.id() != notification_id);

        if previous_len == self.notification_list.len() {
            return Err(format!(
                "[Notification/Manager] Notification with ID {} not found",
                notification_id
            ));
        }

        Ok(())
    }

    pub fn notification(&self, notification_id: u64) -> Result<&Notification, String> {
        let result = self
            .notification_list
            .iter()
            .find(|notification| notification.id() == notification_id);

        result.ok_or_else(|| format!("Notification with ID {} not found", notification_id))
    }

    pub fn notification_mut(&mut self, notification_id: u64) -> Result<&mut Notification, String> {
        let result = self
            .notification_list
            .iter_mut()
            .find(|notification| notification.id() == notification_id);

        result.ok_or_else(|| format!("Notification with ID {} not found", notification_id))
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
