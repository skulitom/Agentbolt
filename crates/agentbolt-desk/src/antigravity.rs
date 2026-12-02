//! Read the local conversation inventory through Antigravity's supported, read-only CLI.
use crate::sessions::{Activity, Session, checked_local_path, clean_title};
use agentbolt_core::navigation::{ChatTarget, valid_session_id};
use jiff::civil::DateTime;
use jiff::tz::{AmbiguousOffset, TimeZone};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};
use tokio::io::AsyncReadExt;

const ROW_LIMIT: usize = 5000;
const BYTE_LIMIT: u64 = 4 * 1024 * 1024;

#[derive(Default)]
pub struct Inventory {
    read_at: Option<Instant>,
    items: Vec<Session>,
    warning: Option<String>,
}

impl Inventory {
    pub fn append(&mut self, items: &mut Vec<Session>, warnings: &mut Vec<String>) {
        if self
            .read_at
            .is_none_or(|t| t.elapsed() >= Duration::from_secs(30))
        {
            (self.items, self.warning) = match read() {
                Ok(result) => result,
                Err(error) => (
                    Vec::new(),
                    Some(format!("Antigravity sessions unavailable: {error}")),
                ),
            };
            self.read_at = Some(Instant::now());
        }
        items.extend(self.items.iter().cloned());
        warnings.extend(self.warning.iter().cloned());
    }
}

pub fn installed_cli() -> Result<Option<PathBuf>, String> {
    // Discovery and terminal resume use the same executable, independently of the project cwd.
    let Some(local) = std::env::var_os("LOCALAPPDATA") else {
        return Ok(None);
    };
    checked_local_path(&Path::new(&local).join("agy/bin/agy.exe"))
}

fn read() -> Result<(Vec<Session>, Option<String>), String> {
    let Some(exe) = installed_cli()? else {
        return Ok(Default::default());
    };
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    rt.block_on(async {
        tokio::time::timeout(Duration::from_secs(5), list(&exe))
            .await
            .map_err(|_| "the local conversation list timed out".to_string())?
    })
}

async fn list(exe: &Path) -> Result<(Vec<Session>, Option<String>), String> {
    let mut command = tokio::process::Command::new(exe);
    #[cfg(windows)]
    command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    let mut child = command
        .args(["conversations", "list", "--limit", &ROW_LIMIT.to_string()])
        .current_dir(exe.parent().ok_or("missing CLI directory")?)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut output = Vec::new();
    child
        .stdout
        .take()
        .ok_or("missing CLI output")?
        .take(BYTE_LIMIT + 1)
        .read_to_end(&mut output)
        .await
        .map_err(|e| e.to_string())?;
    if output.len() as u64 > BYTE_LIMIT {
        return Err("the conversation list exceeds the size limit".into());
    }
    if !child.wait().await.map_err(|e| e.to_string())?.success() {
        return Err("agy could not list conversations. Check the installed CLI version.".into());
    }
    parse(std::str::from_utf8(&output).map_err(|_| "invalid conversation list encoding")?)
}

fn parse(text: &str) -> Result<(Vec<Session>, Option<String>), String> {
    let count = text.lines().find_map(|line| {
        line.trim()
            .strip_prefix("Saved conversations:")?
            .split_whitespace()
            .next()?
            .parse::<usize>()
            .ok()
    });
    if count == Some(0) || text.trim().starts_with("No saved conversations") {
        return Ok(Default::default());
    }
    let mut lines = text.lines();
    let header = lines
        .find(|line| {
            line.split_whitespace()
                .eq(["ID", "SIZE", "MODIFIED", "STATUS", "TITLE"])
        })
        .ok_or("unrecognized agy conversation list format")?;
    // Only slice the ASCII columns to the left of the free-form Unicode title.
    let modified = header.find("MODIFIED").ok_or("missing modification date")?;
    let status = header.find("STATUS").ok_or("missing status")?;
    let title = header.find("TITLE").ok_or("missing title")?;
    let zone = TimeZone::system();
    let mut items = Vec::new();
    for row in lines.take(ROW_LIMIT) {
        let Some(id) = row
            .split_whitespace()
            .next()
            .filter(|id| valid_session_id(id))
        else {
            continue;
        };
        let Some(open) = row.get(status..title).and_then(|state| match state.trim() {
            "active" => Some(true),
            "idle" => Some(false),
            _ => None,
        }) else {
            continue;
        };
        let updated = row
            .get(modified..status)
            .and_then(|s| modified_at(s, &zone));
        items.push(Session {
            target: ChatTarget::Antigravity(id.into()),
            source_id: id.into(),
            title: clean_title(row.get(title..).unwrap_or("").trim(), "Antigravity chat"),
            cwd: String::new(),
            updated: updated.unwrap_or_default(),
            open,
            background: false,
            activity: Activity::Unknown,
        });
    }
    let warning = match count {
        Some(n) if items.len() < n.min(ROW_LIMIT) => {
            Some("Some Antigravity list entries could not be read.".into())
        }
        Some(n) if n > ROW_LIMIT => Some(format!(
            "Antigravity discovery is limited to {ROW_LIMIT} conversations."
        )),
        None if items.is_empty() => return Err("unrecognized agy conversation list".into()),
        _ => None,
    };
    Ok((items, warning))
}

fn modified_at(text: &str, zone: &TimeZone) -> Option<i64> {
    let local = DateTime::strptime("%Y-%m-%d %H:%M", text.trim()).ok()?;
    let timestamp = zone.to_ambiguous_timestamp(local);
    if matches!(timestamp.offset(), AmbiguousOffset::Gap { .. }) {
        return None;
    }
    Some(timestamp.earlier().ok()?.as_second())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_modification_time_preserves_daylight_saving_boundaries() {
        let london = TimeZone::get("Europe/London").unwrap();
        let first: jiff::Timestamp = "2026-10-25T00:30:00Z".parse().unwrap();
        assert_eq!(
            modified_at("2026-10-25 01:30", &london),
            Some(first.as_second())
        );
        assert_eq!(modified_at("2026-03-29 01:30", &london), None);
    }

    #[test]
    fn parses_open_chats_without_claiming_a_running_turn() {
        let list = "Saved conversations: 2 (total 1.4 MB)\n\
ID                                    SIZE      MODIFIED          STATUS  TITLE\n\
058877ab-816d-45b5-b48b-eb5661674022  1.2 MB    2026-12-02 09:31  active  Café notes\n\
9ae75580-0211-4be6-b4d0-fccb84a315d0  200.0 KB  2026-12-01 21:31  idle    An active project\n";
        let (items, warning) = parse(list).unwrap();
        assert!(warning.is_none());
        assert_eq!(items[0].title, "Café notes");
        assert_eq!(items[0].status(), "Open");
        assert!(!items[0].running());
        assert_eq!(items[1].status(), "Recent");
        assert_eq!(items[1].title, "An active project");
        assert!(parse("unexpected CLI output").is_err());
    }
}
