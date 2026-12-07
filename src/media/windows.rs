use std::time::{Duration, SystemTime, UNIX_EPOCH};

use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as WinSession,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

use super::window::Scraper;
use super::{PlayState, Session};

const EPOCH_OFFSET_TICKS: i64 = 116_444_736_000_000_000;

pub struct Backend {
    manager: Option<Manager>,
    scraper: Scraper,
}

impl Backend {
    pub fn new() -> Self {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        Self {
            manager: request_manager(),
            scraper: Scraper::default(),
        }
    }

    pub fn poll(&mut self) -> Vec<Session> {
        let mut sessions = self.media_sessions();
        if !sessions.iter().any(|s| s.tag.contains("qobuz")) {
            sessions.extend(self.scraper.read());
        }
        sessions
    }

    fn media_sessions(&mut self) -> Vec<Session> {
        if self.manager.is_none() {
            self.manager = request_manager();
        }
        let Some(manager) = self.manager.as_ref() else {
            return Vec::new();
        };
        let Ok(sessions) = manager.GetSessions() else {
            return Vec::new();
        };
        sessions.into_iter().filter_map(read_session).collect()
    }
}

fn request_manager() -> Option<Manager> {
    Manager::RequestAsync().ok()?.join().ok()
}

fn text(value: windows::core::HSTRING) -> String {
    String::from_utf16_lossy(&value)
}

fn ticks(value: i64) -> Duration {
    Duration::from_nanos(u64::try_from(value).unwrap_or(0).saturating_mul(100))
}

fn now_ticks() -> i64 {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    (since_epoch.as_nanos() / 100) as i64 + EPOCH_OFFSET_TICKS
}

fn read_session(session: WinSession) -> Option<Session> {
    let tag = text(session.SourceAppUserModelId().ok()?).to_lowercase();
    let status = session.GetPlaybackInfo().ok()?.PlaybackStatus().ok()?;
    let state = if status == Status::Playing {
        PlayState::Playing
    } else {
        PlayState::Paused
    };
    let props = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let title = text(props.Title().ok()?);
    let artist = props.Artist().map(text).unwrap_or_default();
    let album = props.AlbumTitle().map(text).unwrap_or_default();

    let mut position = None;
    let mut length = None;
    if let Ok(timeline) = session.GetTimelineProperties() {
        let start = timeline.StartTime().map(|t| t.duration).unwrap_or(0);
        let end = timeline.EndTime().map(|t| t.duration).unwrap_or(0);
        let base = timeline.Position().map(|t| t.duration).unwrap_or(0);
        let updated = timeline
            .LastUpdatedTime()
            .map(|t| t.universal_time)
            .unwrap_or(0);
        let mut at = base;
        if state == PlayState::Playing && updated > 0 {
            at += (now_ticks() - updated).max(0);
        }
        if end > start {
            length = Some(ticks(end - start));
            at = at.min(end);
        }
        position = Some(ticks((at - start).max(0)));
    }

    Some(Session {
        tag,
        state,
        title,
        artist,
        album,
        art: None,
        position,
        length,
    })
}
