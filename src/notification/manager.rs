use super::Store;

#[derive(Debug, Default)]
pub struct Manager {
    notification_list: Store,
}

impl Manager {
    pub fn new() -> Self {
        Self::default()
    }
}
