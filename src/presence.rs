use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use discord_rich_presence::activity::{Activity, ActivityType, Assets, Timestamps};
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};

use crate::art::ArtLookup;
use crate::config::Config;
use crate::media::{PlayState, Poller, Session};

const TICK: Duration = Duration::from_millis(1000);
const DRIFT_SECS: i64 = 4;
const PLAYER_TAG: &str = "qobuz";

#[derive(Clone, PartialEq, Default)]
pub enum Link {
    #[default]
    Waiting,
    NoAppId,
    Connected,
    Failed(String),
}

#[derive(Clone)]
pub struct Now {
    pub state: PlayState,
    pub title: String,
    pub artist: String,
}

#[derive(Clone, Default)]
pub struct Shared {
    pub now: Option<Now>,
    pub showing: bool,
    pub link: Link,
}

enum Cmd {
    Quit,
}

pub struct Handle {
    shared: Arc<Mutex<Shared>>,
    tx: Sender<Cmd>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl Handle {
    pub fn shutdown(&self) {
        let _ = self.tx.send(Cmd::Quit);
        if let Some(worker) = self.worker.lock().ok().and_then(|mut w| w.take()) {
            let _ = worker.join();
        }
    }

    pub fn snapshot(&self) -> Shared {
        self.shared.lock().map(|s| s.clone()).unwrap_or_default()
    }
}

pub fn spawn(config: Arc<Mutex<Config>>) -> Handle {
    let shared = Arc::new(Mutex::new(Shared::default()));
    let (tx, rx) = mpsc::channel();
    let worker_shared = shared.clone();
    let worker = thread::spawn(move || run(config, worker_shared, rx));
    Handle {
        shared,
        tx,
        worker: Mutex::new(Some(worker)),
    }
}

fn pick(sessions: &[Session]) -> Option<&Session> {
    let mut matching = sessions.iter().filter(|s| s.tag.contains(PLAYER_TAG));
    let first = matching.next()?;
    if first.state == PlayState::Playing {
        return Some(first);
    }
    matching
        .find(|s| s.state == PlayState::Playing)
        .or(Some(first))
}

fn run(config: Arc<Mutex<Config>>, shared: Arc<Mutex<Shared>>, rx: mpsc::Receiver<Cmd>) {
    let mut poller = Poller::new();
    let mut art = ArtLookup::new();
    let mut output = Output::default();

    loop {
        match rx.recv_timeout(TICK) {
            Ok(Cmd::Quit) | Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {}
        }

        let cfg = match config.lock() {
            Ok(guard) => guard.clone(),
            Err(_) => break,
        };
        let sessions = poller.poll();
        let session = pick(&sessions);

        let now = session.map(|s| Now {
            state: s.state,
            title: s.title.clone(),
            artist: s.artist.clone(),
        });
        let playing = session
            .filter(|s| s.state == PlayState::Playing && !s.title.is_empty())
            .filter(|_| cfg.enabled);

        let app_id = cfg.client_id.trim().to_owned();
        let mut showing = false;
        let mut link = None;

        if app_id.is_empty() {
            output.clear();
            link = Some(Link::NoAppId);
        } else if let Some(session) = playing {
            let mut session = session.clone();
            let incomplete = session.album.is_empty() || session.length.is_none();
            let wanted = incomplete || (cfg.thumbnail && session.art.is_none());
            let found = (wanted && !session.artist.is_empty())
                .then(|| art.find(&session.artist, &session.title))
                .flatten();
            if let Some(track) = &found {
                if session.album.is_empty() {
                    session.album = track.album.clone();
                }
                session.length = session.length.or(track.length);
            }
            let thumb = cfg
                .thumbnail
                .then(|| session.art.clone().or_else(|| found.and_then(|t| t.cover)))
                .flatten();
            match output.publish(&app_id, &cfg, &session, thumb.as_deref()) {
                Ok(()) => {
                    showing = true;
                    link = Some(Link::Connected);
                }
                Err(err) => link = Some(Link::Failed(err)),
            }
        } else {
            output.clear();
            if output.connected() {
                link = Some(Link::Connected);
            }
        }

        if let Ok(mut state) = shared.lock() {
            state.now = now;
            state.showing = showing;
            if let Some(next) = link {
                state.link = next;
            } else if state.link == Link::NoAppId {
                state.link = Link::Waiting;
            }
        }
    }

    output.clear();
    output.close();
}

#[derive(Default)]
struct Output {
    client: Option<(String, DiscordIpcClient)>,
    sent: Option<Sent>,
}

struct Sent {
    key: String,
    start: Option<i64>,
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn present(value: Option<&str>) -> Option<&str> {
    value.filter(|s| !s.is_empty())
}

fn clip(text: &str) -> String {
    let mut out: String = text.chars().take(128).collect();
    if out.chars().count() < 2 {
        out.push('\u{200b}');
        out.push('\u{200b}');
    }
    out
}

impl Output {
    fn connected(&self) -> bool {
        self.client.is_some()
    }

    fn close(&mut self) {
        if let Some((_, mut client)) = self.client.take() {
            let _ = client.close();
        }
    }

    fn clear(&mut self) {
        if self.sent.take().is_some() {
            if let Some((_, client)) = self.client.as_mut() {
                if client.clear_activity().is_err() {
                    self.close();
                }
            }
        }
    }

    fn ensure(&mut self, app_id: &str) -> Result<&mut DiscordIpcClient, String> {
        let stale = self
            .client
            .as_ref()
            .is_some_and(|(current, _)| current != app_id);
        if stale {
            self.clear();
            self.close();
        }
        if self.client.is_none() {
            let mut client = DiscordIpcClient::new(app_id);
            client
                .connect()
                .map_err(|_| "Discord is not running".to_owned())?;
            self.sent = None;
            self.client = Some((app_id.to_owned(), client));
        }
        match self.client.as_mut() {
            Some((_, client)) => Ok(client),
            None => Err("Discord is not running".to_owned()),
        }
    }

    fn publish(
        &mut self,
        app_id: &str,
        cfg: &Config,
        session: &Session,
        thumb: Option<&str>,
    ) -> Result<(), String> {
        let title = present(cfg.title.then_some(session.title.as_str()));
        let artist = present(cfg.artist.then_some(session.artist.as_str()));
        let album = present(cfg.album.then_some(session.album.as_str()));

        let start = if cfg.progress {
            session.position.map(|p| unix_now() - p.as_secs() as i64)
        } else {
            None
        };
        let end = match (start, session.length) {
            (Some(s), Some(len)) => Some(s + len.as_secs() as i64),
            _ => None,
        };

        let key = format!(
            "{app_id}|{title:?}|{artist:?}|{album:?}|{thumb:?}|{:?}",
            session.length
        );
        let unchanged = self.sent.as_ref().is_some_and(|sent| {
            sent.key == key
                && match (sent.start, start) {
                    (Some(a), Some(b)) => (a - b).abs() <= DRIFT_SECS,
                    (None, None) => true,
                    _ => false,
                }
        });
        if unchanged && self.client.is_some() {
            return Ok(());
        }

        let details = title.map(clip);
        let state = artist.map(clip);
        let album_text = album.map(clip);

        let mut activity = Activity::new().activity_type(ActivityType::Listening);
        if let Some(text) = details.as_deref() {
            activity = activity.details(text);
        }
        if let Some(text) = state.as_deref() {
            activity = activity.state(text);
        }
        if thumb.is_some() || album_text.is_some() {
            let mut assets = Assets::new();
            if let Some(url) = thumb {
                assets = assets.large_image(url);
            }
            if let Some(text) = album_text.as_deref() {
                assets = assets.large_text(text);
            }
            activity = activity.assets(assets);
        }
        if let Some(s) = start {
            let mut stamps = Timestamps::new().start(s);
            if let Some(e) = end {
                stamps = stamps.end(e);
            }
            activity = activity.timestamps(stamps);
        }

        let result = {
            let client = self.ensure(app_id)?;
            client.set_activity(activity)
        };
        match result {
            Ok(()) => {
                self.sent = Some(Sent { key, start });
                Ok(())
            }
            Err(_) => {
                self.close();
                self.sent = None;
                Err("Discord rejected the update".to_owned())
            }
        }
    }
}
