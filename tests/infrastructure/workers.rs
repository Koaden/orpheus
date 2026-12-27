use std::io;
use std::thread;

use orpheus_infrastructure::Workers;
use serde_json::{Value, json};

const FAKE_WORKER: &str = include_str!("../fakes/fake_worker.py");

fn workers(kept: usize) -> io::Result<Workers> {
    let command = ["python", "-c", FAKE_WORKER];
    Workers::start_with(command.map(String::from).to_vec(), kept)
}

fn ask(workers: &Workers, op: &str) -> Result<Value, String> {
    workers.ask(&json!({ "op": op }))
}

/// The processes that served two requests made at the same time.
fn two_at_once(workers: &Workers) -> Vec<Value> {
    thread::scope(|scope| {
        let requests = [(); 2].map(|()| scope.spawn(|| ask(workers, "slow")));
        requests
            .into_iter()
            .filter_map(|request| request.join().ok()?.ok())
            .collect()
    })
}

#[test]
fn reuses_a_warm_worker() -> io::Result<()> {
    let workers = workers(1)?;

    assert_eq!(ask(&workers, "pid"), ask(&workers, "pid"));
    Ok(())
}

#[test]
fn reports_what_the_worker_refused() -> io::Result<()> {
    let workers = workers(1)?;

    assert_eq!(Err("video unavailable".into()), ask(&workers, "refuse"));
    Ok(())
}

#[test]
fn reports_an_answer_it_cannot_read() -> io::Result<()> {
    let workers = workers(1)?;

    let answer = ask(&workers, "garbage");

    assert!(answer.is_err_and(|error| error.starts_with("unexpected yt-dlp answer")));
    Ok(())
}

#[test]
fn replaces_a_worker_that_died() -> io::Result<()> {
    let workers = workers(1)?;

    assert!(ask(&workers, "die").is_err());

    assert!(ask(&workers, "pid").is_ok());
    Ok(())
}

#[test]
fn ends_the_extra_workers_of_a_burst() -> io::Result<()> {
    let workers = workers(1)?;

    let first = two_at_once(&workers);
    let second = two_at_once(&workers);

    assert_eq!((2, 2), (first.len(), second.len()));
    let reused = second.iter().filter(|pid| first.contains(pid)).count();
    assert_eq!(1, reused);
    Ok(())
}

#[test]
fn reports_a_program_that_cannot_be_started() {
    let command = vec!["no-such-program".into()];

    assert!(Workers::start_with(command, 1).is_err());
}
