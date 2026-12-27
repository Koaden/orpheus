use orpheus_domain::Track;

pub fn print_tracks<'a>(tracks: impl Iterator<Item = &'a Track>, current: Option<usize>) {
    for (index, track) in tracks.enumerate() {
        let marker = if current == Some(index) { '>' } else { ' ' };
        println!("{marker}{:>3}. {}", index + 1, describe(track));
    }
}

pub fn describe(track: &Track) -> String {
    let duration = track.duration.map_or_else(String::new, |duration| {
        let seconds = duration.as_secs();
        format!("  ({}:{:02})", seconds / 60, seconds % 60)
    });
    format!("{} - {}{duration}", track.artist, track.title)
}
