//! What happens without the page asking: chaining tracks and keeping what was heard.

use std::thread;
use std::time::Duration;

use tauri::{AppHandle, Manager, Runtime};

use super::{Shared, drive, emit};
use crate::failure::Failure;
use crate::platform::Session;

const TICK: Duration = Duration::from_millis(500);

pub fn run<R: Runtime>(app: &AppHandle<R>) {
    loop {
        thread::sleep(TICK);
        tick(app);
    }
}

fn tick<R: Runtime>(app: &AppHandle<R>) {
    drive(app, Session::advance_if_finished);
    log_listen(app);
    keep_resume_point(app);
}

fn keep_resume_point<R: Runtime>(app: &AppHandle<R>) {
    let kept = app.state::<Shared>().lock().keep_resume_point();
    if let Err(error) = kept {
        emit(app, "problem", Failure::of(error));
    }
}

fn log_listen<R: Runtime>(app: &AppHandle<R>) {
    let logged = app.state::<Shared>().lock().log_listen();
    match logged {
        Ok(true) => {
            emit(app, "history", ());
        }
        Ok(false) => {}
        Err(error) => {
            emit(app, "problem", Failure::of(error));
        }
    }
}
