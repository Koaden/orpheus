use std::io::{self, BufRead, BufReader, Write};
use std::process::{ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};

use serde::Deserialize;
use serde_json::Value;

const SCRIPT: &str = include_str!("worker.py");

/// Python processes with yt-dlp already imported, reused from one request to the next.
/// Each serves one request at a time and ends when its input closes.
#[derive(Clone)]
pub struct Workers {
    /// The program of a worker, then its arguments.
    command: Arc<[String]>,
    idle: Arc<Mutex<Vec<Worker>>>,
    /// Extra workers, started during a burst of requests, end once it is over.
    kept: usize,
}

impl Workers {
    pub fn start(kept: usize) -> io::Result<Self> {
        let python = ["python", "-X", "utf8", "-c", SCRIPT];
        Self::start_with(python.map(String::from).to_vec(), kept)
    }

    /// Workers running another program, which must speak the same protocol.
    pub fn start_with(command: Vec<String>, kept: usize) -> io::Result<Self> {
        let workers = Self {
            command: command.into(),
            idle: Arc::default(),
            kept,
        };
        for _ in 0..kept {
            workers.release(Worker::spawn(&workers.command)?);
        }
        Ok(workers)
    }

    pub fn ask(&self, request: &Value) -> Result<Value, String> {
        let idle = self.lock().pop();
        let mut worker = match idle {
            Some(worker) => worker,
            None => Worker::spawn(&self.command)
                .map_err(|error| format!("cannot start yt-dlp: {error}"))?,
        };
        let line = worker
            .exchange(request)
            .map_err(|error| format!("yt-dlp stopped answering: {error}"))?;
        self.release(worker);
        read_answer(&line)
    }

    fn release(&self, worker: Worker) {
        let mut idle = self.lock();
        if idle.len() < self.kept {
            idle.push(worker);
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<Worker>> {
        self.idle.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// An app without a console would otherwise get a window per Python process.
#[cfg(windows)]
fn without_console(mut command: Command) -> Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
    command
}

#[cfg(not(windows))]
fn without_console(command: Command) -> Command {
    command
}

struct Worker {
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Worker {
    fn spawn(command: &[String]) -> io::Result<Self> {
        let Some((program, args)) = command.split_first() else {
            return Err(io::Error::other("no worker program"));
        };
        let mut process = without_console(Command::new(program))
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        match (process.stdin.take(), process.stdout.take()) {
            (Some(input), Some(output)) => Ok(Self {
                input,
                output: BufReader::new(output),
            }),
            _ => Err(io::Error::other("no pipe to python")),
        }
    }

    fn exchange(&mut self, request: &Value) -> io::Result<String> {
        writeln!(self.input, "{request}")?;
        let mut line = String::new();
        if self.output.read_line(&mut line)? == 0 {
            return Err(io::Error::other(
                "are the libraries of requirements.txt installed for python?",
            ));
        }
        Ok(line)
    }
}

#[derive(Deserialize)]
struct Answer {
    ok: Option<Value>,
    error: Option<String>,
}

pub fn read_answer(line: &str) -> Result<Value, String> {
    let answer: Answer =
        serde_json::from_str(line).map_err(|error| format!("unexpected yt-dlp answer: {error}"))?;
    match answer.ok {
        Some(value) => Ok(value),
        None => Err(answer.error.unwrap_or_else(|| "empty yt-dlp answer".into())),
    }
}
