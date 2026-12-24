//! What this library writes down about a source file.
//!
//! The form is little-endian words of 32 bits, because a file can have
//! 100,000 nodes: the counts of texts and of words, the length of each text,
//! the words, and then the texts themselves, one after the other. A text is
//! written once and named by its number. An option is 0, or one more than its
//! value.

use std::collections::HashMap;

#[derive(Default)]
pub(crate) struct Encoder<'a> {
    words: Vec<u32>,
    texts: Vec<&'a str>,
    ids: HashMap<&'a str, u32>,
}

impl<'a> Encoder<'a> {
    pub(crate) fn finish(self) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 + 4 * (self.texts.len() + self.words.len()));
        let counts = [self.texts.len() as u32, self.words.len() as u32];
        let lengths = self.texts.iter().map(|text| text.len() as u32);
        for word in counts.into_iter().chain(lengths).chain(self.words) {
            out.extend_from_slice(&word.to_le_bytes());
        }
        for text in self.texts {
            out.extend_from_slice(text.as_bytes());
        }
        out
    }

    pub(crate) fn word(&mut self, word: u32) {
        self.words.push(word);
    }

    pub(crate) fn count(&mut self, count: usize) {
        self.word(count as u32);
    }

    pub(crate) fn option(&mut self, value: Option<u32>) {
        self.word(value.map_or(0, |value| value + 1));
    }

    pub(crate) fn text_id(&mut self, text: &'a str) -> u32 {
        *self.ids.entry(text).or_insert_with(|| {
            self.texts.push(text);
            self.texts.len() as u32 - 1
        })
    }

    pub(crate) fn text(&mut self, text: &'a str) {
        let id = self.text_id(text);
        self.word(id);
    }

    pub(crate) fn option_text(&mut self, text: Option<&'a str>) {
        let id = text.map(|text| self.text_id(text));
        self.option(id);
    }
}
