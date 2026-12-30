use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use orpheus_application::StreamCache;
use orpheus_domain::{ResolveError, StreamNeed, StreamResolver, StreamUrl, Track};

#[derive(Clone, Default)]
struct CountingResolver(Arc<AtomicUsize>);

impl StreamResolver for CountingResolver {
    fn resolve(&self, _track: &Track, _need: StreamNeed) -> Result<StreamUrl, ResolveError> {
        let count = self.0.fetch_add(1, Ordering::SeqCst) + 1;
        Ok(StreamUrl(count.to_string()))
    }
}

fn track() -> Track {
    orpheus_tests::track("a")
}

#[test]
fn keeps_a_url_while_it_is_valid() -> Result<(), ResolveError> {
    let cache = StreamCache::new(CountingResolver::default(), Duration::from_secs(60));

    assert_eq!(cache.get(&track())?, cache.get(&track())?);
    Ok(())
}

#[test]
fn resolves_again_once_a_url_has_expired() -> Result<(), ResolveError> {
    let cache = StreamCache::new(CountingResolver::default(), Duration::ZERO);

    assert_ne!(cache.get(&track())?, cache.get(&track())?);
    Ok(())
}

#[test]
fn resolves_again_a_forgotten_url() -> Result<(), ResolveError> {
    let cache = StreamCache::new(CountingResolver::default(), Duration::from_secs(60));
    let first = cache.get(&track())?;

    cache.forget(track().id());

    assert_ne!(first, cache.get(&track())?);
    Ok(())
}

#[test]
fn resolves_a_preloaded_track_only_once() -> Result<(), ResolveError> {
    let resolver = CountingResolver::default();
    let cache = StreamCache::new(resolver.clone(), Duration::from_secs(60));

    for lane in cache.preload(&[track()]) {
        assert!(lane.join().is_ok());
    }
    cache.get(&track())?;

    assert_eq!(1, resolver.0.load(Ordering::SeqCst));
    Ok(())
}

/// Each resolution says it has started, then waits to be let through.
struct GatedResolver {
    started: Sender<String>,
    gate: Mutex<Receiver<bool>>,
}

impl StreamResolver for GatedResolver {
    fn resolve(&self, track: &Track, _need: StreamNeed) -> Result<StreamUrl, ResolveError> {
        let closed = || ResolveError("closed".into());
        self.started
            .send(track.id().to_string())
            .map_err(|_| closed())?;
        let gate = self.gate.lock().unwrap_or_else(PoisonError::into_inner);
        match gate.recv() {
            Ok(true) => Ok(StreamUrl(track.id().to_string())),
            _ => Err(closed()),
        }
    }
}

fn gated() -> (StreamCache<GatedResolver>, Receiver<String>, Sender<bool>) {
    let (started, starts) = mpsc::channel();
    let (open, gate) = mpsc::channel();
    let resolver = GatedResolver {
        started,
        gate: Mutex::new(gate),
    };
    let cache = StreamCache::new(resolver, Duration::from_secs(60));
    (cache, starts, open)
}

#[test]
fn waits_for_a_resolution_under_way() {
    let (cache, starts, open) = gated();
    cache.preload_one(&track());
    assert!(starts.recv().is_ok());

    let waiting = {
        let cache = cache.clone();
        thread::spawn(move || cache.get(&track()))
    };
    assert!(open.send(true).is_ok());

    assert!(matches!(waiting.join(), Ok(Ok(_))));
    assert!(starts.try_recv().is_err());
}

#[test]
fn tries_again_after_a_failed_resolution() {
    let (cache, _starts, open) = gated();
    assert!(open.send(false).is_ok());
    assert!(open.send(true).is_ok());

    assert!(cache.get(&track()).is_err());
    assert!(cache.get(&track()).is_ok());
}

#[test]
fn replaces_a_url_with_a_reliable_one() -> Result<(), ResolveError> {
    let cache = StreamCache::new(CountingResolver::default(), Duration::from_secs(60));
    let fast = cache.get(&track())?;

    let reliable = cache.get_reliable(&track())?;

    assert_ne!(fast, reliable);
    assert_eq!(reliable, cache.get(&track())?);
    Ok(())
}

#[test]
fn abandons_the_previous_preload() {
    let (cache, starts, open) = gated();
    let old: Vec<Track> = ["a", "b", "c", "d", "e"]
        .into_iter()
        .map(orpheus_tests::track)
        .collect();
    let lanes = cache.preload(&old);

    cache.preload(&[]);
    for _ in &old {
        assert!(open.send(true).is_ok());
    }
    for lane in lanes {
        assert!(lane.join().is_ok());
    }

    assert!(starts.try_iter().all(|id| id != "youtube:e"));
}
