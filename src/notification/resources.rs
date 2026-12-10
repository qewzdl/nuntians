pub struct Resources {
    icon: Option<String>,
    sound: Option<String>,
}

impl Resources {
    pub fn new(icon: Option<String>, sound: Option<String>) -> Self {
        Self { icon, sound }
    }

    pub fn icon(&self) -> &Option<String> {
        &self.icon
    }

    pub fn sound(&self) -> &Option<String> {
        &self.sound
    }

    pub fn set_icon(&mut self, icon: &str) {
        self.icon = Some(String::from(icon));
    }

    pub fn set_sound(&mut self, sound: &str) {
        self.sound = Some(String::from(sound));
    }

    pub fn clear_icon(&mut self) {
        self.icon = None;
    }

    pub fn clear_sound(&mut self) {
        self.sound = None;
    }
}
