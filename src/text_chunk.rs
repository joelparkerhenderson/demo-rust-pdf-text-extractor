#[derive(Debug, Clone, PartialEq)]
pub struct TextChunk<'src> {
    pub point: Option<(f32, f32)>,
    pub text: std::borrow::Cow<'src, str>,
}
