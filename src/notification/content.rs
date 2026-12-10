pub struct Content {
    title: String,
    body: Option<String>,
}

impl Content {
    pub fn new(title: String, body: Option<String>) -> Self {
        Self { title, body }
    }

    pub fn title(&self) -> &String {
        &self.title
    }

    pub fn body(&self) -> &Option<String> {
        &self.body
    }
}
