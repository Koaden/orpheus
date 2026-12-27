use std::io::{self, BufRead, Write};
use std::sync::mpsc;
use std::thread;

pub fn prompt() -> io::Result<()> {
    print!("> ");
    io::stdout().flush()
}

/// Reading blocks, so it happens aside to keep chaining tracks in the meantime.
pub fn read_lines() -> mpsc::Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for line in io::stdin().lock().lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    receiver
}
