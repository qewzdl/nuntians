#[derive(Debug, PartialEq, Eq)]
pub struct Resources {
    icon: Option<String>,
    sound: Option<String>,
}

impl Resources {
    pub fn new(icon: Option<String>, sound: Option<String>) -> Self {
        Self { icon, sound }
    }

    pub fn icon(&self) -> Option<&str> {
        self.icon.as_deref()
    }

    pub fn sound(&self) -> Option<&str> {
        self.sound.as_deref()
    }

    pub fn set_icon(&mut self, icon: impl Into<String>) {
        self.icon = Some(icon.into());
    }

    pub fn set_sound(&mut self, sound: impl Into<String>) {
        self.sound = Some(sound.into());
    }

    pub fn clear_icon(&mut self) {
        self.icon = None;
    }

    pub fn clear_sound(&mut self) {
        self.sound = None;
    }
}
