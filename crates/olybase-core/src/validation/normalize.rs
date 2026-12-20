use unicode_segmentation::UnicodeSegmentation;

pub trait StrUtils: AsRef<str> + Sized {
    #[must_use]
    fn collapse_whitespace_with(&self, char: char) -> String;
    #[must_use]
    fn collapse_whitespace(&self) -> String;
    #[must_use]
    fn truncate_graphemes(&self, max: usize) -> &str;
}

impl<S: AsRef<str>> StrUtils for S {
    fn collapse_whitespace_with(&self, char: char) -> String {
        let mut out = String::with_capacity(self.as_ref().len());

        for word in self.as_ref().split_whitespace() {
            if !out.is_empty() {
                out.push(char);
            }
            out.push_str(word);
        }
        out
    }

    fn collapse_whitespace(&self) -> String {
        self.collapse_whitespace_with(' ')
    }

    fn truncate_graphemes(&self, max: usize) -> &str {
        let s = self.as_ref();
        match s.grapheme_indices(true).nth(max) {
            Some((i, _)) => &s[..i],
            None => s,
        }
    }
}