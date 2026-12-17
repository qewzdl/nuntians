#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size2D {
    pub width: u32,
    pub height: u32,
}

impl Size2D {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn size_is_created_with_correct_dimensions() {
        let width: u32 = 10;
        let height: u32 = 5;

        let size = Size2D::new(width, height);

        assert_eq!(size.width, width);
        assert_eq!(size.height, height);
    }
}
