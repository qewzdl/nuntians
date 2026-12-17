use std::sync::Arc;

use crate::constraints::ValueBounds;

pub struct Config {
    pub behavior_settings: Arc<BehaviorSettings>,
    pub size_settings: Arc<SizeSettings>,
}

impl Config {
    pub fn new(behavior_settings: BehaviorSettings, size_settings: SizeSettings) -> Self {
        Self {
            behavior_settings: Arc::new(behavior_settings),
            size_settings: Arc::new(size_settings),
        }
    }
}

pub struct BehaviorSettings {
    pub duration_bounds: ValueBounds,
}

impl BehaviorSettings {
    pub fn new(duration_bounds: ValueBounds) -> Self {
        Self { duration_bounds }
    }
}

pub struct SizeSettings {
    pub width_bounds: ValueBounds,
    pub height_bounds: ValueBounds,
}

impl SizeSettings {
    pub fn new(width_bounds: ValueBounds, height_bounds: ValueBounds) -> Self {
        Self {
            width_bounds,
            height_bounds,
        }
    }
}
