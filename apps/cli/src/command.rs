use orpheus_domain::EndOfQueue;

pub const HELP: &str = "\
search <words>          find tracks
play <n>                play result n, then its radio
from <n>                play the results as a playlist, starting at n
add <n>                 add result n to the queue
next | prev             change track
pause                   pause or resume
stop                    stop the music
queue                   show the queue
shuffle on|off          play the queue in random order
repeat on|off           repeat the current track
end radio|stop|repeat   what happens after the last track
help | quit";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Search(String),
    Play(usize),
    From(usize),
    Add(usize),
    Next,
    Previous,
    Pause,
    Stop,
    Queue,
    Shuffle(bool),
    Repeat(bool),
    End(EndOfQueue),
    Help,
    Quit,
}

/// Track numbers are typed from 1 and returned from 0.
pub fn parse(line: &str) -> Option<Command> {
    let line = line.trim();
    let (name, argument) = line.split_once(' ').unwrap_or((line, ""));
    let argument = argument.trim();
    let index = || argument.parse::<usize>().ok()?.checked_sub(1);
    let switch = || match argument {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    };

    Some(match name {
        "search" if !argument.is_empty() => Command::Search(argument.to_owned()),
        "play" => Command::Play(index()?),
        "from" => Command::From(index()?),
        "add" => Command::Add(index()?),
        "next" => Command::Next,
        "prev" => Command::Previous,
        "pause" => Command::Pause,
        "stop" => Command::Stop,
        "queue" => Command::Queue,
        "shuffle" => Command::Shuffle(switch()?),
        "repeat" => Command::Repeat(switch()?),
        "end" => Command::End(match argument {
            "radio" => EndOfQueue::Radio,
            "stop" => EndOfQueue::Stop,
            "repeat" => EndOfQueue::Repeat,
            _ => return None,
        }),
        "help" => Command::Help,
        "quit" | "exit" => Command::Quit,
        _ => return None,
    })
}
