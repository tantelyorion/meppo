//! Journaux centralisés : mémoire (temps réel) + fichiers avec rotation.
use crate::{paths, security};
use serde::Serialize;
use std::{collections::{HashMap, VecDeque}, io::Write, sync::Mutex};
use tauri::{AppHandle, Emitter};

const MAX_MEMORY: usize = 2000;
const MAX_FILE: u64 = 5 * 1024 * 1024;

#[derive(Serialize, Clone)]
pub struct LogLine { pub category: String, pub ts: String, pub line: String }

#[derive(Default)]
pub struct LogStore { buf: Mutex<HashMap<String, VecDeque<LogLine>>> }

impl LogStore {
    pub fn push(&self, app: &AppHandle, category: &str, raw: &str) {
        let line = security::redact(raw.trim_end());
        let entry = LogLine { category: category.into(), ts: chrono::Local::now().format("%H:%M:%S").to_string(), line };
        {
            let mut b = self.buf.lock().unwrap();
            let q = b.entry(category.into()).or_default();
            q.push_back(entry.clone());
            if q.len() > MAX_MEMORY { q.pop_front(); }
        }
        write_file(&entry);
        let _ = app.emit("meppo://log", entry);
    }

    pub fn get(&self, category: &str, limit: usize) -> Vec<LogLine> {
        let b = self.buf.lock().unwrap();
        let mut all: Vec<LogLine> = if category == "all" {
            b.values().flat_map(|q| q.iter().cloned()).collect()
        } else {
            b.get(category).map(|q| q.iter().cloned().collect()).unwrap_or_default()
        };
        all.sort_by(|a, b| a.ts.cmp(&b.ts));
        let n = all.len();
        all.into_iter().skip(n.saturating_sub(limit)).collect()
    }
}

fn write_file(e: &LogLine) {
    let path = paths::logs_dir().join(format!("{}.log", e.category));
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > MAX_FILE { let _ = std::fs::rename(&path, path.with_extension("log.1")); }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{} {}", e.ts, e.line);
    }
}
