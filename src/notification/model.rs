use crate::geometry::Size2D;
use crate::identity::IdGenerator;

use super::Config;
use super::{Behavior, Content, Kind, Resources, Size};

static NOTIFICATION_IDS: IdGenerator = IdGenerator::new();

pub struct Notification {
    id: u64,
    pub content: Content,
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
        settings: &Config,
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
        println!("Title: {}", self.content.title());
        println!("Body: {}", self.content.body().as_deref().unwrap_or("None"));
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
        println!(
            "Icon: {}",
            self.resources.icon().as_deref().unwrap_or("None")
        );
        println!(
            "Sound: {}",
            self.resources.sound().as_deref().unwrap_or("None")
        );
        println!("===================================");
    }

    pub fn kind(&self) -> &Kind {
        &self.kind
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
