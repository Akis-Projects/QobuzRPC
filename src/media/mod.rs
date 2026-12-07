use std::time::Duration;

mod window;
mod windows;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayState {
    Playing,
    Paused,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub tag: String,
    pub state: PlayState,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub art: Option<String>,
    pub position: Option<Duration>,
    pub length: Option<Duration>,
}

pub use windows::Backend as Poller;
