use orpheus_domain::{Randomness, Source, Track};

/// A track titled after its video id.
pub fn track(video_id: &str) -> Track {
    let source = Source::YouTube {
        video_id: video_id.into(),
    };
    Track::new(video_id, "Artist", None, source)
        .with_cover(format!("https://i.ytimg.com/vi/{video_id}/mqdefault.jpg"))
}

pub struct AlwaysFirst;

impl Randomness for AlwaysFirst {
    fn below(&mut self, _bound: usize) -> usize {
        0
    }
}
