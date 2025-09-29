use crate::text_chunk::TextChunk;

/// Parse a PDF page source into text objects.
#[derive(Debug, Clone)]
pub struct MyParser<'src> {
    pub ops: std::slice::Iter<'src, pdf::content::Op>,
}

/// Parse a PDF page source into text objects.
impl<'src> Iterator for MyParser<'src> {
    type Item = TextChunk<'src>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut point: Option<(f32, f32)> = None;
        let mut text: String = "".into();

        while let Some(op ) = self.ops.next() {
            match op {
                pdf::content::Op::BeginText => {
                    point = None;
                    text = "".into();
                },
                pdf::content::Op::TextDraw { text: my_text } => {
                    text.push_str(&my_text.to_string_lossy());
                },
                pdf::content::Op::TextDrawAdjusted { array: my_array } => {
                    my_array.iter().for_each(|text_draw_adjusted| {
                        match text_draw_adjusted {
                            pdf::content::TextDrawAdjusted::Text(pdf_string) => {
                                text.push_str(&pdf_string.to_string_lossy())
                            },
                            pdf::content::TextDrawAdjusted::Spacing(f) => {
                                //noop
                            }
                        }
                    })
                }
                pdf::content::Op::MoveTo { p: my_p} => {
                    point = Some((my_p.x, my_p.y));
                },
                pdf::content::Op::EndText => {
                    return Some(TextChunk { 
                        point: point.take(), 
                        text: text.into() 
                    });
                }
                _ => continue,
            }
        }
        None
    }
}
