//! Status: turns the supervisor's event list into the one line the app shows
//! ("Engine ready", "Starting…", "Restarting in 4 s", "Engine stopped after 6 crashes").
//! Code decides this, not the screen, so every screen shows the same truth.

use crate::supervisor::Event;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// No llama-server found on this computer yet.
    NotInstalled,
    Starting,
    Ready,
    /// Something went wrong; waiting `after_ms` before trying again.
    Restarting { after_ms: u64 },
    /// Too many crashes in 10 minutes; the engine stays off until Ali presses "Try again".
    GaveUp,
    Stopped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Summary {
    pub state: State,
    /// How many times the engine was restarted since the app opened.
    pub restarts: u32,
    /// How many times it was healthy (became ready).
    pub times_ready: u32,
}

/// Read the events in order. Anything after `GaveUp` or `Stopped` is ignored (the supervisor
/// never sends more, but the screen must not flicker if something odd arrives).
pub fn summarize(events: &[Event]) -> Summary {
    let mut s = Summary { state: State::Starting, restarts: 0, times_ready: 0 };
    for e in events {
        if matches!(s.state, State::GaveUp | State::Stopped) {
            break;
        }
        s.state = match *e {
            Event::Started => State::Starting,
            Event::Healthy => {
                s.times_ready += 1;
                State::Ready
            }
            Event::Restarting { after_ms } => {
                s.restarts += 1;
                State::Restarting { after_ms }
            }
            // A problem is shown as "restarting" right away; the exact wait follows in the next event.
            Event::Exited(_) | Event::StoppedAnswering | Event::NeverHealthy => State::Restarting { after_ms: 0 },
            Event::GaveUp => State::GaveUp,
            Event::Stopped => State::Stopped,
        };
    }
    s
}
