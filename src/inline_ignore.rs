pub enum Directive {
    Next,
    Start,
    End,
}

pub fn directive(comment: &str) -> Option<Directive> {
    let text = comment.trim();
    let (marker, reason) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    if !reason.is_empty() && !reason.trim_start().starts_with('-') {
        return None;
    }
    match marker {
        "razorforge-ignore" | "csharpier-ignore" => Some(Directive::Next),
        "razorforge-ignore-start" | "csharpier-ignore-start" => Some(Directive::Start),
        "razorforge-ignore-end" | "csharpier-ignore-end" => Some(Directive::End),
        _ => None,
    }
}

// Each sibling list has its own pending marker. A range cannot escape its parent.
#[derive(Default)]
pub struct InlineIgnore {
    next: bool,
}

impl InlineIgnore {
    pub fn end<T: Copy>(
        &mut self,
        node: T,
        siblings: &mut impl Iterator<Item = T>,
        marker: impl Fn(T) -> Option<Directive>,
        eligible: impl FnOnce() -> bool,
    ) -> Result<Option<T>, String> {
        match marker(node) {
            Some(Directive::Next) => self.next = true,
            Some(Directive::End) => return Err("unmatched ignore-end comment".into()),
            Some(Directive::Start) => {
                self.next = false;
                let mut depth = 1;
                for sibling in siblings {
                    match marker(sibling) {
                        Some(Directive::Start) => depth += 1,
                        Some(Directive::End) => {
                            depth -= 1;
                            if depth == 0 {
                                return Ok(Some(sibling));
                            }
                        }
                        _ => {}
                    }
                }
                return Err("missing matching ignore-end comment".into());
            }
            None if self.next && eligible() => {
                self.next = false;
                return Ok(Some(node));
            }
            None => {}
        }
        Ok(None)
    }
}
