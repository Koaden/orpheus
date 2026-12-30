use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use orpheus_domain::{ResolveError, StreamNeed, StreamResolver, StreamUrl, Track, TrackId};

/// Tracks resolved at the same time ahead of being played.
const PRELOAD_LANES: usize = 4;

enum Slot {
    Pending,
    Ready(StreamUrl, Instant),
}

struct Shared<R> {
    resolver: R,
    slots: Mutex<HashMap<TrackId, Slot>>,
    changed: Condvar,
    /// The preload in force: starting another one abandons it.
    batch: AtomicUsize,
}

/// Keeps stream URLs while they are valid, so that each track is resolved once.
pub struct StreamCache<R> {
    shared: Arc<Shared<R>>,
    lifetime: Duration,
}

impl<R> Clone for StreamCache<R> {
    fn clone(&self) -> Self {
        Self {
            shared: Arc::clone(&self.shared),
            lifetime: self.lifetime,
        }
    }
}

impl<R: StreamResolver + Send + Sync + 'static> StreamCache<R> {
    pub fn new(resolver: R, lifetime: Duration) -> Self {
        let shared = Shared {
            resolver,
            slots: Mutex::default(),
            changed: Condvar::new(),
            batch: AtomicUsize::new(0),
        };
        Self {
            shared: Arc::new(shared),
            lifetime,
        }
    }

    /// Waits for the resolution already under way, if any.
    pub fn get(&self, track: &Track) -> Result<StreamUrl, ResolveError> {
        let mut slots = self.lock();
        loop {
            match slots.get(track.id()) {
                Some(Slot::Ready(url, since)) if since.elapsed() < self.lifetime => {
                    return Ok(url.clone());
                }
                Some(Slot::Pending) => {
                    slots = self
                        .shared
                        .changed
                        .wait(slots)
                        .unwrap_or_else(PoisonError::into_inner);
                }
                _ => break,
            }
        }
        slots.insert(track.id().clone(), Slot::Pending);
        drop(slots);
        self.resolve(track, StreamNeed::Fast)
    }

    /// Replaces a URL that could not be played.
    pub fn get_reliable(&self, track: &Track) -> Result<StreamUrl, ResolveError> {
        self.lock().insert(track.id().clone(), Slot::Pending);
        self.resolve(track, StreamNeed::Reliable)
    }

    fn resolve(&self, track: &Track, need: StreamNeed) -> Result<StreamUrl, ResolveError> {
        let resolved = self.shared.resolver.resolve(track, need);

        let mut slots = self.lock();
        match &resolved {
            Ok(url) => slots.insert(track.id().clone(), Slot::Ready(url.clone(), Instant::now())),
            Err(_) => slots.remove(track.id()),
        };
        self.shared.changed.notify_all();
        resolved
    }

    /// Resolves in the background, dropping what is left of the previous call.
    /// A failure is left for `get` to report.
    pub fn preload(&self, tracks: &[Track]) -> Vec<JoinHandle<()>> {
        let batch = self.shared.batch.fetch_add(1, Ordering::SeqCst) + 1;
        let lanes = 0..PRELOAD_LANES.min(tracks.len());
        let spawn = |lane| {
            let cache = self.clone();
            let tracks: Vec<Track> = tracks
                .iter()
                .skip(lane)
                .step_by(PRELOAD_LANES)
                .cloned()
                .collect();
            thread::spawn(move || {
                for track in &tracks {
                    if cache.shared.batch.load(Ordering::SeqCst) != batch {
                        break;
                    }
                    cache.try_get(track);
                }
            })
        };
        lanes.map(spawn).collect()
    }

    pub fn preload_one(&self, track: &Track) {
        let cache = self.clone();
        let track = track.clone();
        thread::spawn(move || {
            cache.try_get(&track);
        });
    }

    /// Ahead of time, so the failure is reported when the track is asked for.
    fn try_get(&self, track: &Track) {
        if let Err(error) = self.get(track) {
            log::debug!("{} not preloaded: {error}", track.title);
        }
    }

    pub fn forget(&self, id: &TrackId) {
        self.lock().remove(id);
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<TrackId, Slot>> {
        self.shared
            .slots
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
