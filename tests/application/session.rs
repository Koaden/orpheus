use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::Duration;

use orpheus_application::{Origin, PlayQueueError, RecentCollection, SessionError};
use orpheus_domain::{
    Album, AlbumPage, Artist, DownloadLibrary, Playback, PlaylistId, PlaylistLibrary,
    QueueSnapshot, ResolveError, ResumePoint, SearchPick, StreamNeed, StreamResolver, StreamUrl,
    Track, Volume, VolumeControl,
};
use orpheus_tests::{album_id, artist_id, track, track_id};

use crate::fakes::{
    FixedCatalog, Listener, MemoryLibrary, RecordingPlayer, UrlFromId, open_session, searched,
    with_radio,
};

fn both() -> Vec<Track> {
    vec![track("a"), track("b")]
}

fn queued(session: &Listener) -> Vec<&Track> {
    session.queue().tracks().collect()
}

#[test]
fn plays_the_picked_result_alone() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = searched(both(), &player)?;

    session.play(1)?;

    assert_eq!(vec![&track("b")], queued(&session));
    assert_eq!(vec!["youtube:b"], *player.played.borrow());
    Ok(())
}

#[test]
fn plays_the_results_as_a_playlist_from_the_picked_one() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = searched(both(), &player)?;

    session.play_from(1)?;

    assert_eq!(vec![&track("a"), &track("b")], queued(&session));
    assert_eq!(vec!["youtube:b"], *player.played.borrow());
    Ok(())
}

#[test]
fn remembers_the_search_the_queue_was_started_from() -> Result<(), SessionError> {
    let mut session = searched(both(), &RecordingPlayer::default())?;
    assert_eq!(None, session.source());

    session.play(0)?;
    session
        .search("another query")
        .map_err(PlayQueueError::from)?;
    session.add(1)?;

    assert_eq!(Some(&Origin::Search("query".to_owned())), session.source());
    Ok(())
}

#[test]
fn refuses_a_result_that_is_not_there() -> Result<(), SessionError> {
    let mut session = searched(both(), &RecordingPlayer::default())?;

    assert!(matches!(
        session.play_from(2),
        Err(SessionError::UnknownResult)
    ));
    assert!(matches!(session.add(2), Err(SessionError::UnknownResult)));
    Ok(())
}

#[test]
fn starts_an_added_result_when_nothing_was_queued() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = searched(both(), &player)?;

    assert!(session.add(1)?);

    assert_eq!(vec!["youtube:b"], *player.played.borrow());
    Ok(())
}

#[test]
fn only_queues_an_added_result_behind_the_current_one() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = searched(both(), &player)?;
    session.play(0)?;

    assert!(!session.add(1)?);

    assert_eq!(vec![&track("a"), &track("b")], queued(&session));
    assert_eq!(vec!["youtube:a"], *player.played.borrow());
    Ok(())
}

#[test]
fn loads_the_radio_as_soon_as_the_last_track_starts() -> Result<(), SessionError> {
    let mut session = with_radio(both(), both(), &RecordingPlayer::default())?;

    session.play(0)?;

    for _ in 0..200 {
        session.advance_if_finished()?;
        if queued(&session).len() > 1 {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(vec![&track("a"), &track("b")], queued(&session));
    Ok(())
}

#[test]
fn plays_nothing_once_stopped() -> Result<(), SessionError> {
    let mut session = searched(both(), &RecordingPlayer::default())?;
    session.play(0)?;
    assert_eq!(Some(&track("a")), session.play_track().current());

    session.play_track_mut().stop();

    assert_eq!(None, session.play_track().current());
    Ok(())
}

#[test]
fn plays_nothing_once_the_queue_is_over() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = searched(both(), &player)?;
    session.play(0)?;

    *player.finished.borrow_mut() = true;
    session.advance_if_finished()?;

    assert_eq!(None, session.play_track().current());
    Ok(())
}

#[test]
fn replays_a_track_from_the_history() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = searched(both(), &player)?;
    session.play(0)?;
    *player.position.borrow_mut() = Some(Duration::from_secs(3));
    session.log_listen()?;
    session.play(1)?;
    assert!(session.log_listen()?);

    session.play_recent(&track_id("a"))?;

    assert_eq!(Some(&track("a")), session.play_track().current());
    assert_eq!(None, session.source());
    assert!(matches!(
        session.play_recent(&track_id("never")),
        Err(SessionError::UnknownTrack)
    ));
    Ok(())
}

#[test]
fn records_what_was_being_heard_when_closed() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = searched(both(), &player)?;
    session.play(0)?;
    *player.position.borrow_mut() = Some(Duration::from_secs(3));

    session.close()?;

    assert_eq!(vec![track("a")], session.recent_tracks()?);
    assert_eq!(None, session.play_track().current());
    Ok(())
}

fn session_with(player: &RecordingPlayer, library: MemoryLibrary) -> Listener {
    let catalog = FixedCatalog::default();
    open_session(catalog, UrlFromId, player, library)
}

#[test]
fn starts_again_at_the_volume_chosen_before() -> Result<(), SessionError> {
    let library = MemoryLibrary::default();
    let mut before = session_with(&RecordingPlayer::default(), library.clone());
    before.set_volume(Volume::new(30))?;

    let player = RecordingPlayer::default();
    let mut after = session_with(&player, library);
    after.restore_volume()?;

    assert_eq!(Volume::new(30), player.volume());
    Ok(())
}

#[test]
fn plays_a_playlist_from_the_chosen_track() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = searched(both(), &player)?;
    let id = session.create_playlist("Evening")?;
    session.add_to_playlist(&id, &track_id("a"))?;
    session.add_to_playlist(&id, &track_id("b"))?;

    session.play_playlist(&id, Some(1))?;

    assert_eq!(1, session.queue().position());
    assert!(matches!(
        session.source(),
        Some(Origin::Playlist { name: Some(name), .. }) if name.as_str() == "Evening"
    ));
    Ok(())
}

#[test]
fn keeps_a_playlist_on_the_device_when_a_sync_adds_to_it() -> Result<(), Box<dyn std::error::Error>>
{
    let player = RecordingPlayer::default();
    let mut library = MemoryLibrary::default();
    library.keep_download(&track("a"), "a.webm".as_ref())?;
    library.add_to_playlist(&PlaylistId::liked(), &track("a"))?;
    let catalog = FixedCatalog::default();
    let mut session = open_session(catalog, UrlFromId, &player, library.clone());
    let kept = session.playlists_on_device()?;

    library.add_to_playlist(&PlaylistId::liked(), &track("b"))?;

    assert_eq!(vec![track("b")], session.downloads_due(&kept)?);
    assert!(session.downloads_due(&kept)?.is_empty());
    Ok(())
}

#[test]
fn plays_the_downloads_from_the_picked_one() -> Result<(), Box<dyn std::error::Error>> {
    let player = RecordingPlayer::default();
    let mut library = MemoryLibrary::default();
    library.keep_download(&track("b"), "b.webm".as_ref())?;
    library.keep_download(&track("a"), "a.webm".as_ref())?;
    let catalog = FixedCatalog::default();
    let mut session = open_session(catalog, UrlFromId, &player, library);

    session.play_downloads(1)?;

    assert_eq!(vec![&track("a"), &track("b")], queued(&session));
    assert_eq!(Some(&Origin::Downloads), session.source());
    Ok(())
}

#[test]
fn finds_a_download_that_no_playlist_holds() -> Result<(), Box<dyn std::error::Error>> {
    let player = RecordingPlayer::default();
    let mut library = MemoryLibrary::default();
    library.keep_download(&track("a"), "a.webm".as_ref())?;
    let mut session = open_session(FixedCatalog::default(), UrlFromId, &player, library);

    assert_eq!(vec![track("a")], session.library_songs()?);

    session.play_song(&track_id("a"))?;

    assert_eq!(vec![&track("a")], queued(&session));
    Ok(())
}

#[test]
fn shuffles_only_the_playlist_that_asks_for_it() -> Result<(), SessionError> {
    let mut session = searched(both(), &RecordingPlayer::default())?;
    let shuffled = session.create_playlist("Shuffled")?;
    let ordered = session.create_playlist("Ordered")?;
    for id in [&shuffled, &ordered] {
        session.add_to_playlist(id, &track_id("a"))?;
    }
    session.set_playlist_shuffle(&shuffled, true)?;

    session.play_playlist(&shuffled, None)?;
    assert!(session.queue().is_shuffled());

    session.play_playlist(&ordered, None)?;
    assert!(!session.queue().is_shuffled());

    session.play_playlist(&shuffled, None)?;
    session.play(0)?;
    assert!(!session.queue().is_shuffled());
    Ok(())
}

#[test]
fn goes_on_here_with_what_another_device_had() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = session_with(&player, MemoryLibrary::default());
    let elsewhere = Playback {
        queue: QueueSnapshot::of(track("b")),
        position: Duration::from_secs(70),
        playing: false,
    };

    session.pick_up(&elsewhere)?;

    assert_eq!(Some(&track("b")), session.play_track().current());
    assert_eq!(1, player.played.borrow().len());
    assert_eq!(Some(Duration::from_secs(70)), *player.position.borrow());
    Ok(())
}

#[test]
fn pauses_when_handing_over_to_another_device() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = searched(both(), &player)?;
    session.play(0)?;
    *player.position.borrow_mut() = Some(Duration::from_secs(3));

    let handed = session.hand_over()?;

    assert_eq!(Some(true), session.play_track().paused());
    assert!(handed.is_some_and(|told| !told.playing && told.position == Duration::from_secs(3)));
    Ok(())
}

#[test]
fn resumes_what_was_last_heard_where_it_was_left() -> Result<(), SessionError> {
    let library = MemoryLibrary::default();
    let player = RecordingPlayer::default();
    let mut before = open_session(
        FixedCatalog {
            found: both(),
            ..FixedCatalog::default()
        },
        UrlFromId,
        &player,
        library.clone(),
    );
    before.search("query").map_err(PlayQueueError::from)?;
    before.play(1)?;
    *player.position.borrow_mut() = Some(Duration::from_secs(40));
    before.close()?;

    let player = RecordingPlayer::default();
    let mut session = session_with(&player, library);
    session.restore_resume_point()?;

    assert_eq!(Some(&track("b")), session.play_track().current());
    assert_eq!(Some(true), session.play_track().paused());
    assert_eq!(
        Some(Duration::from_secs(40)),
        session.play_track_mut().position()
    );
    assert!(player.played.borrow().is_empty());

    session.toggle_pause()?;

    assert_eq!(vec!["youtube:b"], *player.played.borrow());
    assert_eq!(Some(Duration::from_secs(40)), *player.position.borrow());
    Ok(())
}

#[test]
fn finds_the_queue_again_at_the_next_launch() -> Result<(), SessionError> {
    let library = MemoryLibrary::default();
    let catalog = FixedCatalog {
        found: both(),
        ..FixedCatalog::default()
    };
    let mut before = open_session(
        catalog,
        UrlFromId,
        &RecordingPlayer::default(),
        library.clone(),
    );
    before.search("query").map_err(PlayQueueError::from)?;
    before.play_from(0)?;
    before.add(0)?;
    before.close()?;

    let mut session = session_with(&RecordingPlayer::default(), library);
    session.restore_resume_point()?;

    let queued: Vec<&Track> = session.queue().tracks().collect();
    assert_eq!(vec![&track("a"), &track("a"), &track("b")], queued);
    assert_eq!(1, session.queue().added_count());
    Ok(())
}

#[test]
fn does_not_count_a_track_waiting_to_be_resumed_as_heard() -> Result<(), SessionError> {
    let library = MemoryLibrary::default();
    let point = ResumePoint::new(track("a"), Duration::from_secs(40));
    library.resume.replace(Some(point));
    let mut session = session_with(&RecordingPlayer::default(), library.clone());

    session.restore_resume_point()?;
    session.log_listen()?;
    session.close()?;

    assert_eq!(library.recorded(), [] as [(std::string::String, u64); 0]);
    Ok(())
}

/// Says which tracks it was asked about, from whatever thread.
struct Asked(Sender<String>);

impl StreamResolver for Asked {
    fn resolve(&self, track: &Track, _need: StreamNeed) -> Result<StreamUrl, ResolveError> {
        // The test may be over before a lane is done.
        self.0.send(track.title.clone()).ok();
        Ok(StreamUrl(track.id().to_string()))
    }
}

#[test]
fn gets_the_first_tracks_of_an_opened_playlist_ready() -> Result<(), SessionError> {
    let library = MemoryLibrary::default();
    for id in ["a", "b", "c", "d"] {
        library
            .saved
            .borrow_mut()
            .push((PlaylistId::liked(), track(id)));
    }
    let (asked, resolved) = channel();
    let catalog = FixedCatalog::default();
    let player = RecordingPlayer::default();
    let mut session = open_session(catalog, Asked(asked), &player, library);

    session.open_playlist(&PlaylistId::liked())?;

    let mut ready: Vec<String> = (0..3)
        .filter_map(|_| resolved.recv_timeout(Duration::from_secs(5)).ok())
        .collect();
    ready.sort();
    assert_eq!(vec!["a", "b", "c"], ready);
    assert!(resolved.recv_timeout(Duration::from_millis(100)).is_err());
    Ok(())
}

#[test]
fn downloads_what_is_added_to_a_playlist_on_the_device() -> Result<(), Box<dyn std::error::Error>> {
    let mut library = MemoryLibrary::default();
    library.keep_download(&track("a"), "a.webm".as_ref())?;
    let catalog = FixedCatalog {
        found: vec![track("a"), track("b"), track("c"), track("d")],
        ..FixedCatalog::default()
    };
    let player = RecordingPlayer::default();
    let mut session = open_session(catalog, UrlFromId, &player, library);
    session.search("query")?;
    let kept = session.create_playlist("Kept")?;
    let streamed = session.create_playlist("Streamed")?;

    assert_eq!(None, session.add_to_playlist(&kept, &track_id("a"))?);
    assert_eq!(
        Some(track("b")),
        session.add_to_playlist(&kept, &track_id("b"))?
    );
    // While the previous one is still on its way.
    assert_eq!(
        Some(track("c")),
        session.add_to_playlist(&kept, &track_id("c"))?
    );
    assert_eq!(None, session.add_to_playlist(&streamed, &track_id("d"))?);
    assert_eq!(None, session.add_to_playlist(&streamed, &track_id("b"))?);
    Ok(())
}

/// Offline, with these tracks on the device, among three found.
fn offline(
    kept: &[&str],
    player: &RecordingPlayer,
) -> Result<Listener, Box<dyn std::error::Error>> {
    let mut library = MemoryLibrary::default();
    for name in kept {
        library.keep_download(&track(name), "kept.webm".as_ref())?;
    }
    let catalog = FixedCatalog {
        found: vec![track("a"), track("b"), track("c")],
        ..FixedCatalog::default()
    };
    let mut session = open_session(catalog, UrlFromId, player, library);
    session.search("query")?;
    session.set_online(false)?;
    Ok(session)
}

#[test]
fn skips_offline_what_is_not_on_the_device() -> Result<(), Box<dyn std::error::Error>> {
    let player = RecordingPlayer::default();
    let mut session = offline(&["c"], &player)?;

    session.play_from(0)?;

    assert_eq!(Some(&track("c")), session.play_track().current());
    assert_eq!(1, player.played.borrow().len());
    Ok(())
}

#[test]
fn keeps_offline_the_track_it_cannot_play_in_sight() -> Result<(), Box<dyn std::error::Error>> {
    let player = RecordingPlayer::default();
    let mut session = offline(&[], &player)?;

    assert!(session.play(1).is_err());
    assert!(session.toggle_pause().is_err());
    assert_eq!(Some(&track("b")), session.play_track().current());
    assert_eq!(Some(true), session.play_track().paused());
    assert!(player.played.borrow().is_empty());

    session.set_online(true)?;
    session.toggle_pause()?;

    assert_eq!(1, player.played.borrow().len());
    Ok(())
}

#[test]
fn lists_the_playlists_with_what_their_tracks_tell() -> Result<(), SessionError> {
    let mut session = searched(both(), &RecordingPlayer::default())?;
    let evening = session.create_playlist("Evening")?;
    session.add_to_playlist(&evening, &track_id("a"))?;

    let listed = session.listed_playlists(Some(&track_id("a")))?;

    let told: Vec<_> = listed
        .iter()
        .map(|listed| (listed.playlist.id.clone(), listed.holds, listed.downloaded))
        .collect();
    assert_eq!(
        vec![(PlaylistId::liked(), false, false), (evening, true, false)],
        told
    );
    Ok(())
}

fn recent_names(session: &Listener) -> Result<Vec<String>, SessionError> {
    Ok(session
        .recent_collections()?
        .into_iter()
        .map(|recent| match recent {
            RecentCollection::Playlist(listed) => listed.playlist.id.to_string(),
            RecentCollection::Album(album) => album.title,
        })
        .collect())
}

fn playlist_of_one(session: &mut Listener, name: &str) -> Result<PlaylistId, SessionError> {
    let id = session.create_playlist(name)?;
    session.add_to_playlist(&id, &track_id("a"))?;
    Ok(id)
}

#[test]
fn lists_what_was_played_most_recent_first_and_once_each() -> Result<(), SessionError> {
    let catalog = FixedCatalog {
        found: both(),
        album: Some(AlbumPage {
            album: Album {
                id: album_id("album-1"),
                title: "Record".into(),
                artist: "Artist".into(),
                kind: "Album".into(),
                year: None,
                cover: None,
            },
            artist_id: None,
            tracks: both(),
        }),
        ..FixedCatalog::default()
    };
    let player = RecordingPlayer::default();
    let mut session = open_session(catalog, UrlFromId, &player, MemoryLibrary::default());
    session.search("query").map_err(PlayQueueError::from)?;
    let evening = playlist_of_one(&mut session, "Evening")?;

    session.play_playlist(&evening, None)?;
    session.play_album(&album_id("album-1"), 0)?;
    session.play_playlist(&evening, None)?;

    assert_eq!(
        vec![evening.to_string(), "Record".to_owned()],
        recent_names(&session)?
    );
    Ok(())
}

#[test]
fn leaves_a_single_out_of_what_was_played() -> Result<(), SessionError> {
    let catalog = FixedCatalog {
        album: Some(AlbumPage {
            album: Album {
                id: album_id("single-1"),
                title: "One song".into(),
                artist: "Artist".into(),
                kind: "Single".into(),
                year: None,
                cover: None,
            },
            artist_id: None,
            tracks: both(),
        }),
        ..FixedCatalog::default()
    };
    let player = RecordingPlayer::default();
    let mut session = open_session(catalog, UrlFromId, &player, MemoryLibrary::default());

    session.play_album(&album_id("single-1"), 0)?;

    assert!(recent_names(&session)?.is_empty());
    Ok(())
}

#[test]
fn leaves_a_deleted_playlist_out_of_what_was_played() -> Result<(), SessionError> {
    let mut session = searched(both(), &RecordingPlayer::default())?;
    let evening = playlist_of_one(&mut session, "Evening")?;
    session.play_playlist(&evening, None)?;

    session.delete_playlist(&evening)?;

    assert!(recent_names(&session)?.is_empty());
    Ok(())
}

#[test]
fn lists_no_more_than_the_eight_played_last() -> Result<(), SessionError> {
    let mut session = searched(both(), &RecordingPlayer::default())?;
    for number in 0..9 {
        let id = playlist_of_one(&mut session, &number.to_string())?;
        session.play_playlist(&id, None)?;
    }

    assert_eq!(8, recent_names(&session)?.len());
    Ok(())
}

fn searched_everything(player: &RecordingPlayer) -> Result<Listener, SessionError> {
    let catalog = FixedCatalog {
        found: both(),
        found_artists: vec![found_artist()],
        found_albums: vec![found_album()],
        ..FixedCatalog::default()
    };
    let mut session = open_session(catalog, UrlFromId, player, MemoryLibrary::default());
    session.search("query").map_err(PlayQueueError::from)?;
    Ok(session)
}

fn found_artist() -> Artist {
    Artist {
        id: artist_id("artist-1"),
        name: "Artist".into(),
        cover: None,
    }
}

fn found_album() -> Album {
    Album {
        id: album_id("album-1"),
        title: "Record".into(),
        artist: "Artist".into(),
        kind: "Album".into(),
        year: None,
        cover: None,
    }
}

#[test]
fn offers_again_what_was_picked_from_a_search_most_recent_first() -> Result<(), SessionError> {
    let mut session = searched_everything(&RecordingPlayer::default())?;

    session.play(1)?;
    session.pick_artist(&artist_id("artist-1"))?;
    session.pick_album(&album_id("album-1"))?;
    session.play(1)?;

    assert_eq!(
        vec![
            SearchPick::Track(track("b")),
            SearchPick::Album(found_album()),
            SearchPick::Artist(found_artist()),
        ],
        session.recent_searches()?
    );
    Ok(())
}

#[test]
fn plays_a_picked_track_after_another_search() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = searched_everything(&player)?;
    session.play(1)?;

    session.play_picked(&track_id("b"))?;

    assert_eq!(vec![&track("b")], queued(&session));
    assert_eq!(None, session.source());
    Ok(())
}

#[test]
fn finds_every_track_of_the_playlists_once_and_plays_it_alone() -> Result<(), SessionError> {
    let player = RecordingPlayer::default();
    let mut session = searched(both(), &player)?;
    playlist_of_one(&mut session, "Evening")?;
    playlist_of_one(&mut session, "Morning")?;

    assert_eq!(1, session.library_songs()?.len());

    session
        .search("nothing else")
        .map_err(PlayQueueError::from)?;
    session.play_song(&track_id("a"))?;

    assert_eq!(1, session.queue().tracks().count());
    Ok(())
}
