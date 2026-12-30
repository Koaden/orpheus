use std::cell::RefCell;
use std::rc::Rc;

use orpheus_domain::{LyricsCandidate, LyricsError, LyricsSource, PlainLyrics, Track};

/// Knows the same words of every track, or nothing, and counts what it was asked.
#[derive(Clone, Default)]
pub struct FixedLyrics {
    pub words: Option<&'static str>,
    pub down: bool,
    pub asked: Rc<RefCell<usize>>,
}

impl FixedLyrics {
    pub fn singing(words: &'static str) -> Self {
        Self {
            words: Some(words),
            ..Self::default()
        }
    }
}

impl LyricsSource for FixedLyrics {
    fn candidates(&self, _track: &Track) -> Result<Vec<LyricsCandidate>, LyricsError> {
        *self.asked.borrow_mut() += 1;
        if self.down {
            return Err(LyricsError("no answer".into()));
        }
        let candidate = |words| LyricsCandidate {
            plain: PlainLyrics::new(words),
            ..LyricsCandidate::default()
        };
        Ok(self.words.map(candidate).into_iter().collect())
    }
}
