use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
};
use windows::core::{BOOL, PWSTR};

use super::{PlayState, Session};

const EXECUTABLE: &str = "qobuz.exe";
const FROZEN_MS: i64 = 22_000;

#[derive(Default)]
pub struct Scraper {
    seen: Option<(i64, i64)>,
}

impl Scraper {
    pub fn read(&mut self) -> Option<Session> {
        let (title, artist) = window_titles().iter().find_map(|t| parse(t))?;
        let (state, position) = self.progress();
        Some(Session {
            tag: EXECUTABLE.to_owned(),
            state,
            title,
            artist,
            album: String::new(),
            art: None,
            position,
            length: None,
        })
    }

    fn progress(&mut self) -> (PlayState, Option<Duration>) {
        let Some((value, written)) = saved_position() else {
            return (PlayState::Playing, None);
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        let changed = match self.seen {
            Some((last, at)) if last == value => at,
            Some(_) => now,
            None => written,
        };
        self.seen = Some((value, changed));
        if now - changed > FROZEN_MS || now - written > FROZEN_MS {
            return (PlayState::Paused, Some(millis(value)));
        }
        (
            PlayState::Playing,
            Some(millis(value + (now - written).max(0))),
        )
    }
}

fn millis(value: i64) -> Duration {
    Duration::from_millis(u64::try_from(value).unwrap_or(0))
}

fn saved_position() -> Option<(i64, i64)> {
    let path = dirs::config_dir()?.join("Qobuz").join("player-0.json");
    let json: Value = serde_json::from_str(&fs::read_to_string(path).ok()?).ok()?;
    let position = &json["player"]["data"]["position"];
    let number = |key: &str| position[key].as_f64().map(|n| n as i64);
    Some((number("value")?, number("timestamp")?))
}

fn parse(window_title: &str) -> Option<(String, String)> {
    let (title, artist) = window_title.rsplit_once(" - ")?;
    let (title, artist) = (title.trim(), artist.trim());
    (!title.is_empty() && !artist.is_empty()).then(|| (title.to_owned(), artist.to_owned()))
}

fn window_titles() -> Vec<String> {
    let mut titles: Vec<String> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&raw mut titles as isize));
    }
    titles
}

unsafe extern "system" fn collect(window: HWND, data: LPARAM) -> BOOL {
    unsafe {
        let mut process = 0;
        GetWindowThreadProcessId(window, Some(&mut process));
        let mut buffer = [0u16; 512];
        let length = usize::try_from(GetWindowTextW(window, &mut buffer)).unwrap_or(0);
        if length > 0 && is_qobuz(process) {
            let titles = &mut *(data.0 as *mut Vec<String>);
            let title = String::from_utf16_lossy(&buffer[..length]);
            if IsWindowVisible(window).as_bool() {
                titles.insert(0, title);
            } else {
                titles.push(title);
            }
        }
    }
    true.into()
}

fn is_qobuz(process: u32) -> bool {
    let mut buffer = [0u16; 1024];
    let mut length = buffer.len() as u32;
    let queried = unsafe {
        let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process) else {
            return false;
        };
        let result = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(handle);
        result.is_ok()
    };
    queried
        && Path::new(&String::from_utf16_lossy(&buffer[..length as usize]))
            .file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case(EXECUTABLE))
}
