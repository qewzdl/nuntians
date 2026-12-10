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
