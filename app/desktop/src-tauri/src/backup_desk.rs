//! The Backups card and the daily timer (A-U3, A-U4; Ali's OK 2026-12-06), on top of backup_store.rs.
//! - every day at 09:15 (or the first time the app runs after 09:15 that day) and before every update;
//! - after each backup, old ones are removed by Ali's rule: the last 14 days + 8 weeks (A-U3);
//! - "Back up now"; "Restore…" (the screen asks; backup_store backs up today first);
//! - each backup and restore is written to "What happened".

use crate::activity_store::{local, ActivityStore, Event};
use crate::backup_store::{prune, BackupError, BackupInfo, Backups};
use std::sync::Mutex;

pub const DAILY_AT: &str = "0915";
pub const KEEP_DAYS: usize = 14;
pub const KEEP_WEEKS: usize = 8;

pub struct BackupDesk {
    pub backups: Backups,
    pub activity: Option<ActivityStore>,
    /// One backup or restore at a time.
    busy: Mutex<()>,
}

/// Is the daily backup due? Pure, tested: `now` and `last` are (local date, hhmm).
pub fn daily_due(now: (&str, &str), last: Option<&str>) -> bool { now.1 >= DAILY_AT && last != Some(now.0) }

fn mb(bytes: u64) -> String { format!("{:.1} MB", bytes as f64 / 1_048_576.0) }

pub fn error_code(e: &BackupError) -> String {
    match e { BackupError::NotFound => "not_found".into(), BackupError::Damaged(_) => "damaged".into(), BackupError::Unsafe(_) => "unsafe".into(), BackupError::Disk(_) => "disk".into() }
}

impl BackupDesk {
    pub fn new(backups: Backups, activity: Option<ActivityStore>) -> Self { Self { backups, activity, busy: Mutex::new(()) } }

    fn log(&self, what: &str, text: String, detail: String, now_ms: u64) {
        if let Some(a) = &self.activity { a.record(Event { ms: now_ms, kind: "backups".into(), what: what.into(), text, detail, ..Default::default() }); }
    }

    /// Make a backup (why: daily | now | before_update), then remove old ones by the rule. Returns the new one.
    pub fn make(&self, why: &str, now_ms: u64) -> Result<BackupInfo, BackupError> {
        let _g = self.busy.lock().unwrap();
        let (date, hhmm, _, _) = local(now_ms);
        let b = self.backups.make(why, now_ms, &format!("{date} {hhmm}"))?;
        let m = &b.manifest;
        self.log("backup", format!("{} chats, {} facts, {} skills", m.chats, m.facts, m.skills), format!("{} · {}", mb(b.bytes), why), now_ms);
        let list = self.backups.list();
        for name in prune(&list, KEEP_DAYS, KEEP_WEEKS, &|ms| local(ms).3) {
            let _ = std::fs::remove_file(self.backups.dir.join(name));
        }
        Ok(b)
    }

    /// Restore (the screen asked). Returns the name of the backup of "now" made first.
    pub fn restore(&self, name: &str, now_ms: u64) -> Result<String, BackupError> {
        let _g = self.busy.lock().unwrap();
        let (date, hhmm, _, _) = local(now_ms);
        let before = self.backups.restore(name, now_ms, &format!("{date} {hhmm}"))?;
        self.log("restore", name.trim_start_matches("Super App backup ").trim_end_matches(".zip").to_string(), format!("today's data first saved as {}", before.trim_start_matches("Super App backup ").trim_end_matches(".zip")), now_ms);
        Ok(before)
    }

    /// The timer's step: a daily backup if one is due. Returns true if one was made.
    pub fn tick(&self, now_ms: u64) -> bool {
        let (date, hhmm, _, _) = local(now_ms);
        let last = self.backups.list().into_iter().find(|b| b.manifest.why == "daily").map(|b| local(b.manifest.made_ms).0);
        daily_due((&date, &hhmm), last.as_deref()) && self.make("daily", now_ms).is_ok()
    }
}
