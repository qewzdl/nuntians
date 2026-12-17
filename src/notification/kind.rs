#[derive(Debug, PartialEq, Eq)]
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
