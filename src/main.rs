use crate::geometry::Size2D;

pub mod identity {
    use std::sync::atomic::{AtomicU64, Ordering};

    pub struct IdGenerator(AtomicU64);

    impl Default for IdGenerator {
        fn default() -> Self {
            Self::new()
        }
    }

    impl IdGenerator {
        pub const fn new() -> Self {
            Self(AtomicU64::new(1))
        }

        pub fn generate_id(&self) -> u64 {
            self.0.fetch_add(1, Ordering::Relaxed)
        }
    }
}

pub mod constraints {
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

        pub fn min(&self) -> u32 {
            self.min
        }

        pub fn max(&self) -> u32 {
            self.max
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
}

pub mod geometry {
    #[derive(Clone, Copy)]
    pub struct Size2D {
        pub width: u32,
        pub height: u32,
    }

    impl Size2D {
        pub fn new(width: u32, height: u32) -> Self {
            Self { width, height }
        }
    }
}

pub mod notification {
    use crate::geometry::Size2D;
    use crate::identity::IdGenerator;

    static NOTIFICATION_IDS: IdGenerator = IdGenerator::new();

    // ===========================
    // Notification Config
    // ===========================

    pub mod config {
        pub struct Config {
            pub behavior: behavior::Settings,
            pub size: size::Settings,
        }

        impl Config {
            pub fn new(behavior: behavior::Settings, size: size::Settings) -> Self {
                Self { behavior, size }
            }

            pub fn behavior(&self) -> &behavior::Settings {
                &self.behavior
            }

            pub fn size(&self) -> &size::Settings {
                &self.size
            }
        }

        pub mod behavior {
            pub struct Settings {
                pub duration: duration::Settings,
            }

            impl Settings {
                pub fn new(duration: duration::Settings) -> Self {
                    Self { duration }
                }
            }

            pub mod duration {
                pub struct Settings {
                    pub value_bounds: crate::constraints::ValueBounds,
                }

                impl Settings {
                    pub fn new(value_bounds: crate::constraints::ValueBounds) -> Self {
                        Self { value_bounds }
                    }
                }
            }
        }

        pub mod size {
            pub struct Settings {
                pub width: width::Settings,
                pub height: height::Settings,
            }

            impl Settings {
                pub fn new(width: width::Settings, height: height::Settings) -> Self {
                    Self { width, height }
                }
            }

            pub mod width {
                pub struct Settings {
                    pub value_bounds: crate::constraints::ValueBounds,
                }

                impl Settings {
                    pub fn new(value_bounds: crate::constraints::ValueBounds) -> Self {
                        Self { value_bounds }
                    }
                }
            }

            pub mod height {
                pub struct Settings {
                    pub value_bounds: crate::constraints::ValueBounds,
                }

                impl Settings {
                    pub fn new(value_bounds: crate::constraints::ValueBounds) -> Self {
                        Self { value_bounds }
                    }
                }
            }
        }
    }

    // ===========================
    // Notification Content
    // ===========================

    pub struct Content {
        title: String,
        body: Option<String>,
    }

    impl Content {
        pub fn new(title: String, body: Option<String>) -> Self {
            Self { title, body }
        }
    }

    // ===========================
    // Notification Behavior
    // ===========================

    #[derive(Clone)]
    pub struct Behavior {
        duration: u32,
        dismissible: bool,
    }

    impl Behavior {
        pub fn new(
            duration: u32,
            dismissible: bool,
            settings: &config::Config,
        ) -> Result<Self, String> {
            Self::validate_duration(duration, settings)?;

            Ok(Self {
                duration,
                dismissible,
            })
        }

        pub fn set_duration(
            &mut self,
            duration: u32,
            settings: &config::Config,
        ) -> Result<(), String> {
            Self::validate_duration(duration, settings)?;

            self.duration = duration;

            Ok(())
        }

        pub fn reset_duration(&mut self, settings: &config::Config) {
            self.duration = settings.behavior().duration.value_bounds.default();
        }

        pub fn is_dismissible(&self) -> bool {
            self.dismissible
        }
    }

    impl Behavior {
        pub fn validate_duration(duration: u32, settings: &config::Config) -> Result<(), String> {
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

    // ===========================
    // Notification Size
    // ===========================

    pub struct Size {
        width: u32,
        height: u32,
    }

    impl Size {
        pub fn new(size: Size2D, settings: &config::Config) -> Result<Self, String> {
            Self::validate_size(size, settings)?;

            Ok(Self {
                width: size.width,
                height: size.height,
            })
        }

        pub fn set(&mut self, size: Size2D, settings: &config::Config) -> Result<(), String> {
            Self::validate_size(size, settings)?;

            self.width = size.width;
            self.height = size.height;

            Ok(())
        }

        pub fn area(&self) -> u32 {
            self.width * self.height
        }
    }

    impl Size {
        pub fn validate_size(size: Size2D, settings: &config::Config) -> Result<(), String> {
            let error_base = String::from("[Notification/Size] Invalid size value");

            if !settings.size().width.value_bounds.contains(&size.width) {
                let error = format!("{}: width", error_base);

                return Err(error);
            }

            if !settings.size().height.value_bounds.contains(&size.height) {
                let error = format!("{}: height", error_base);

                return Err(error);
            }

            Ok(())
        }
    }

    // ===========================
    // Notification Kind
    // ===========================

    pub enum Kind {
        Success,
        Error,
        Warning,
        Info,
    }

    impl Kind {
        pub fn name(&self) -> &'static str {
            match self {
                Kind::Success => "Success",
                Kind::Error => "Error",
                Kind::Warning => "Warning",
                Kind::Info => "Info",
            }
        }
    }

    // ===========================
    // Notification Resources
    // ===========================

    pub struct Resources {
        icon: Option<String>,
        sound: Option<String>,
    }

    impl Resources {
        pub fn new(icon: Option<String>, sound: Option<String>) -> Self {
            Self { icon, sound }
        }

        pub fn set_icon(&mut self, icon: &str) {
            self.icon = Some(String::from(icon));
        }

        pub fn clear_icon(&mut self) {
            self.icon = None;
        }

        pub fn set_sound(&mut self, sound: &str) {
            self.sound = Some(String::from(sound));
        }

        pub fn clear_sound(&mut self) {
            self.sound = None;
        }
    }

    // ===========================
    // Notification Manager
    // ===========================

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

        pub fn notification_mut(
            &mut self,
            notification_id: u64,
        ) -> Result<&mut Notification, String> {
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
                    notification.kind.name(),
                    notification.id(),
                    notification.content.title
                );
            }
            println!("===================================");
        }
    }

    // ===========================
    // Notification
    // ===========================

    pub struct Notification {
        id: u64,
        content: Content,
        pub behavior: Behavior,
        pub size: Size,
        kind: Kind,
        pub source: Option<String>,
        pub resources: Resources,
    }

    impl Notification {
        pub fn new(
            content: Content,
            behavior: Behavior,
            kind: Kind,
            source: Option<String>,
            resources: Resources,
            settings: &config::Config,
        ) -> Result<Self, String> {
            let size = Size::new(
                Size2D::new(
                    settings.size.width.value_bounds.default(),
                    settings.size.height.value_bounds.default(),
                ),
                settings,
            )?;

            Ok(Self::with_size(
                content, behavior, kind, size, source, resources,
            ))
        }

        pub fn with_size(
            content: Content,
            behavior: Behavior,
            kind: Kind,
            size: Size,
            source: Option<String>,
            resources: Resources,
        ) -> Self {
            Self {
                id: NOTIFICATION_IDS.generate_id(),
                content,
                behavior,
                size,
                kind,
                source,
                resources,
            }
        }

        pub fn id(&self) -> u64 {
            self.id
        }

        pub fn print(&self) {
            println!();
            println!("===================================");
            println!("ID: {}", self.id());
            println!("-----------------------------------");
            println!("Title: {}", self.content.title);
            println!("Body: {}", self.content.body.as_deref().unwrap_or("None"));
            println!("-----------------------------------");
            println!("Duration: {}", self.behavior.duration);
            println!("Dismissible: {}", self.behavior.is_dismissible());
            println!("-----------------------------------");
            println!("Width: {}", self.size.width);
            println!("Height: {}", self.size.height);
            println!("Area: {}", self.size.area());
            println!("-----------------------------------");
            println!("Kind: {}", self.kind.name());
            println!("-----------------------------------");
            println!("Source: {}", self.source.as_deref().unwrap_or("None"));
            println!("Icon: {}", self.resources.icon.as_deref().unwrap_or("None"));
            println!(
                "Sound: {}",
                self.resources.sound.as_deref().unwrap_or("None")
            );
            println!("===================================");
        }

        pub fn set_kind(&mut self, kind: Kind) {
            self.kind = kind;
        }

        pub fn set_source(&mut self, source: &str) {
            self.source = Some(String::from(source));
        }

        pub fn clear_source(&mut self) {
            self.source = None;
        }
    }
}

// ===========================
// Start
// ===========================

fn main() -> Result<(), String> {
    // ===========================
    // Config
    // ===========================

    let success_icon_path = "assets/success.png";
    let error_icon_path = "assets/error.png";
    let warning_icon_path = "assets/warning.png";
    let info_icon_path = "assets/info.png";

    let duration_settings_bounds = constraints::ValueBounds::new(5000, 0, 60000)?;
    let duration_settings =
        notification::config::behavior::duration::Settings::new(duration_settings_bounds);

    let size_settings_width_bounds = constraints::ValueBounds::new(480, 100, 800)?;
    let size_settings_width =
        notification::config::size::width::Settings::new(size_settings_width_bounds);

    let size_settings_height_bounds = constraints::ValueBounds::new(480, 100, 800)?;
    let size_settings_height =
        notification::config::size::height::Settings::new(size_settings_height_bounds);

    let behavior_settings = notification::config::behavior::Settings::new(duration_settings);

    let size_settings =
        notification::config::size::Settings::new(size_settings_width, size_settings_height);

    let config = &notification::config::Config::new(behavior_settings, size_settings);

    // ===========================
    // Notification initalizations
    // ===========================

    let mut notification_manager = notification::Manager::new();

    let notification_content1 = notification::Content::new(
        String::from("Lorem ipsum dolor sit amet, consectetur adipiscing elit."),
        Some(String::from(
            "Interdum et malesuada fames ac ante ipsum primis in faucibus. Sed a arcu ex.",
        )),
    );
    let notification_content2 = notification::Content::new(
        String::from("Lorem ipsum dolor sit amet, consectetur adipiscing elit."),
        Some(String::from(
            "Interdum et malesuada fames ac ante ipsum primis in faucibus. Sed a arcu ex.",
        )),
    );
    let notification_content3 = notification::Content::new(
        String::from("Lorem ipsum dolor sit amet, consectetur adipiscing elit."),
        Some(String::from(
            "Interdum et malesuada fames ac ante ipsum primis in faucibus. Sed a arcu ex.",
        )),
    );
    let notification_content4 = notification::Content::new(
        String::from("Lorem ipsum dolor sit amet, consectetur adipiscing elit."),
        Some(String::from(
            "Interdum et malesuada fames ac ante ipsum primis in faucibus. Sed a arcu ex.",
        )),
    );

    let notification_behavior = notification::Behavior::new(1000, true, config)?;

    let notification_resources1 =
        notification::Resources::new(Some(String::from(success_icon_path)), None);
    let notification_resources2 = notification::Resources::new(
        Some(String::from(success_icon_path)),
        Some(String::from("Assets/hello.mp3")),
    );
    let notification_resources3 =
        notification::Resources::new(Some(String::from(warning_icon_path)), None);
    let notification_resources4 =
        notification::Resources::new(Some(String::from(info_icon_path)), None);

    let notification1 = notification::Notification::new(
        notification_content1,
        notification_behavior.clone(),
        notification::Kind::Success,
        Some(String::from("AllterNative")),
        notification_resources1,
        config,
    )?;

    let notification2 = notification::Notification::new(
        notification_content2,
        notification_behavior.clone(),
        notification::Kind::Success,
        Some(String::from("AllterNative")),
        notification_resources2,
        config,
    )?;

    let notification3 = notification::Notification::new(
        notification_content3,
        notification_behavior.clone(),
        notification::Kind::Warning,
        Some(String::from("AllterNative")),
        notification_resources3,
        config,
    )?;

    let notification4 = notification::Notification::new(
        notification_content4,
        notification_behavior.clone(),
        notification::Kind::Info,
        Some(String::from("AllterNative")),
        notification_resources4,
        config,
    )?;

    // ===========================
    // Notification usage
    // ===========================

    let n_id1 = notification_manager.add(notification1);
    let n_id2 = notification_manager.add(notification2);
    let n_id3 = notification_manager.add(notification3);
    let n_id4 = notification_manager.add(notification4);

    notification_manager.display_notifications();

    notification_manager
        .notification_mut(n_id1)?
        .behavior
        .set_duration(500, config)?;
    notification_manager
        .notification_mut(n_id1)?
        .set_kind(notification::Kind::Error);
    notification_manager
        .notification_mut(n_id1)?
        .resources
        .set_icon(error_icon_path);
    notification_manager
        .notification_mut(n_id1)?
        .behavior
        .reset_duration(config);
    notification_manager.remove(n_id3)?;

    notification_manager.display_notifications();

    notification_manager.notification(n_id1)?.print();
    notification_manager.notification(n_id2)?.print();

    notification_manager
        .notification_mut(n_id1)?
        .set_source("VS Code");
    notification_manager
        .notification_mut(n_id2)?
        .resources
        .clear_icon();
    notification_manager
        .notification_mut(n_id2)?
        .resources
        .set_sound("assets/sound/message.mp3");

    notification_manager.notification(n_id1)?.print();
    notification_manager.notification(n_id2)?.print();

    notification_manager
        .notification_mut(n_id2)?
        .resources
        .set_icon(success_icon_path);

    notification_manager
        .notification_mut(n_id2)?
        .size
        .set(Size2D::new(200, 300), config)?;
    notification_manager.notification_mut(n_id2)?.clear_source();
    notification_manager
        .notification_mut(n_id2)?
        .resources
        .clear_sound();

    notification_manager.notification(n_id2)?.print();
    notification_manager.notification(n_id4)?.print();

    Ok(())
}
