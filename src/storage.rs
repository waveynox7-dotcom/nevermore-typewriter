use crate::model::NoteDocument;
use chrono::{DateTime, Local, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortMode {
    Recent,
    Title,
}

impl SortMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Recent => Self::Title,
            Self::Title => Self::Recent,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Recent => "Sort: Recent",
            Self::Title => "Sort: A-Z",
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredNote {
    id: String,
    title: String,
    created_at: String,
    updated_at: String,
    text: String,
    #[serde(default)]
    red_indices: Vec<usize>,
    #[serde(default)]
    pinned: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredNotebook {
    active_id: String,
    notes: Vec<StoredNote>,
}

pub struct NotebookStore {
    pub notes: Vec<NoteDocument>,
    pub active_index: usize,
    pub sort_mode: SortMode,
    storage_path: PathBuf,
}

impl NotebookStore {
    pub fn load_or_init() -> Self {
        let storage_path = resolve_storage_path();
        if let Ok(raw) = fs::read_to_string(&storage_path)
            && let Ok(parsed) = serde_json::from_str::<StoredNotebook>(&raw)
            && !parsed.notes.is_empty()
        {
            let notes: Vec<NoteDocument> = parsed
                .notes
                .into_iter()
                .map(|n| {
                    NoteDocument::from_parts(
                        n.id,
                        n.title,
                        n.created_at,
                        n.updated_at,
                        &n.text,
                        &n.red_indices,
                        n.pinned,
                    )
                })
                .collect();
            let active_index = notes
                .iter()
                .position(|n| n.id == parsed.active_id)
                .unwrap_or(0);
            return Self {
                notes,
                active_index,
                sort_mode: SortMode::Recent,
                storage_path,
            };
        }

        let notes = default_starter_notes();
        let store = Self {
            notes,
            active_index: 0,
            sort_mode: SortMode::Recent,
            storage_path,
        };
        let _ = store.save();
        store
    }

    pub fn active(&self) -> &NoteDocument {
        &self.notes[self.active_index]
    }

    pub fn active_mut(&mut self) -> &mut NoteDocument {
        &mut self.notes[self.active_index]
    }

    pub fn create_note(&mut self, title: impl Into<String>, initial_text: &str) {
        let id = format!("sheet-{}", Utc::now().timestamp_millis());
        let doc = NoteDocument::new(id, title, initial_text);
        self.notes.insert(0, doc);
        self.active_index = 0;
        self.apply_sort();
        let _ = self.save();
    }

    pub fn duplicate_note(&mut self, idx: usize) {
        let Some(src) = self.notes.get(idx).cloned() else {
            return;
        };
        let id = format!("sheet-{}", Utc::now().timestamp_millis());
        let now = Utc::now().to_rfc3339();
        let copy = NoteDocument::from_parts(
            id,
            format!("{} (Copy)", src.title),
            now.clone(),
            now,
            &src.plain_text(),
            &src.red_indices(),
            false,
        );
        self.notes.insert(0, copy);
        self.active_index = 0;
        self.apply_sort();
        let _ = self.save();
    }

    pub fn delete_note(&mut self, idx: usize) {
        if idx >= self.notes.len() {
            return;
        }
        if self.notes.len() <= 1 {
            // Reset the last remaining sheet cleanly instead of blocking deletion.
            let id = format!("sheet-{}", Utc::now().timestamp_millis());
            self.notes[0] = NoteDocument::new(id, "Untitled Sheet 1", "");
            self.active_index = 0;
            let _ = self.save();
            return;
        }
        self.notes.remove(idx);
        if self.active_index >= self.notes.len() {
            self.active_index = self.notes.len() - 1;
        } else if idx < self.active_index {
            self.active_index -= 1;
        }
        let _ = self.save();
    }

    pub fn toggle_pin(&mut self, idx: usize) {
        if let Some(note) = self.notes.get_mut(idx) {
            note.pinned = !note.pinned;
            self.apply_sort();
            let _ = self.save();
        }
    }

    pub fn rename_note(&mut self, idx: usize, new_title: String) {
        if let Some(note) = self.notes.get_mut(idx) {
            let trimmed = new_title.trim();
            if !trimmed.is_empty() {
                note.title = trimmed.to_owned();
                note.updated_at = Utc::now().to_rfc3339();
                self.apply_sort();
                let _ = self.save();
            }
        }
    }

    pub fn apply_sort(&mut self) {
        let active_id = self
            .notes
            .get(self.active_index)
            .map(|n| n.id.clone())
            .unwrap_or_default();

        match self.sort_mode {
            SortMode::Recent => {
                self.notes.sort_by(|a, b| {
                    b.pinned
                        .cmp(&a.pinned)
                        .then_with(|| b.updated_at.cmp(&a.updated_at))
                });
            }
            SortMode::Title => {
                self.notes.sort_by(|a, b| {
                    b.pinned
                        .cmp(&a.pinned)
                        .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
                });
            }
        }

        self.active_index = self
            .notes
            .iter()
            .position(|n| n.id == active_id)
            .unwrap_or(0);
    }

    pub fn save(&self) -> std::io::Result<()> {
        if let Some(parent) = self.storage_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let active_id = self
            .notes
            .get(self.active_index)
            .map(|n| n.id.clone())
            .unwrap_or_default();
        let payload = StoredNotebook {
            active_id,
            notes: self
                .notes
                .iter()
                .map(|n| StoredNote {
                    id: n.id.clone(),
                    title: n.title.clone(),
                    created_at: n.created_at.clone(),
                    updated_at: n.updated_at.clone(),
                    text: n.plain_text(),
                    red_indices: n.red_indices(),
                    pinned: n.pinned,
                })
                .collect(),
        };
        let json = serde_json::to_string_pretty(&payload)
            .map_err(std::io::Error::other)?;
        fs::write(&self.storage_path, json)
    }

    /// Exports the currently active sheet as `.txt` or `.md` into `Documents\Nevermore Manuscripts`.
    pub fn export_active(&self, ext: &str) -> std::io::Result<PathBuf> {
        let note = self.active();
        let safe_name: String = note
            .title
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let trimmed = safe_name.trim();
        let file_stem = if trimmed.is_empty() { "manuscript" } else { trimmed };
        let export_dir = Self::export_dir();
        fs::create_dir_all(&export_dir)?;
        let out_path = export_dir.join(format!("{file_stem}.{ext}"));
        let content = if ext == "md" {
            format!("# {}\n\n{}\n", note.title, note.plain_text())
        } else {
            note.plain_text()
        };
        fs::write(&out_path, content)?;
        Ok(out_path)
    }

    pub fn export_dir() -> PathBuf {
        let base_dir = dirs::document_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."));
        base_dir.join("Nevermore Manuscripts")
    }
}

/// Formats an RFC3339 timestamp into a short local label (`17:30` today, else `Dec 04`).
pub fn format_short_timestamp(rfc3339: &str) -> String {
    let Ok(parsed) = DateTime::parse_from_rfc3339(rfc3339) else {
        return String::new();
    };
    let local_dt = parsed.with_timezone(&Local);
    let today = Local::now().date_naive();
    if local_dt.date_naive() == today {
        local_dt.format("%H:%M").to_string()
    } else {
        local_dt.format("%b %d").to_string()
    }
}

fn resolve_storage_path() -> PathBuf {
    let base = dirs::data_local_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("NevermoreTypewriter").join("manuscripts.json")
}

fn default_starter_notes() -> Vec<NoteDocument> {
    let mut first = NoteDocument::new(
        "sheet-chapter-i",
        "Chapter I — Viper de la Muerte",
        "OCTOBER 31\n\nI do not believe in writer's block. People simply lack\nsomething sharp enough to say.\n\nThe ribbon is freshly inked. Outside, the rain keeps\na respectable cadence against the stained glass. Start typing\nbelow or click any key on the iron chassis.\n\n- Switch the ribbon lever on the right for RED ink.\n- Press ENTER for a full mechanical carriage return.",
    );
    first.pinned = true;

    let second = NoteDocument::new(
        "sheet-field-notes",
        "Ophelia Hall — Field Notes",
        "OBSERVATIONS ON THE QUADRANGLE\n\n1. Never trust anyone who smiles before noon.\n2. Mechanical typebars leave evidence; digital keyboards\n   merely leave excuses.\n3. Keep the margin bell armed.",
    );

    vec![first, second]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_note_serialization_preserves_text_and_red_ink() {
        let stored = StoredNotebook {
            active_id: "n1".into(),
            notes: vec![StoredNote {
                id: "n1".into(),
                title: "Test".into(),
                created_at: "2026-01-01T00:00:00Z".into(),
                updated_at: "2026-01-01T00:00:00Z".into(),
                text: "Hello Crimson".into(),
                red_indices: vec![6, 7, 8, 9, 10, 11, 12],
                pinned: true,
            }],
        };
        let json = serde_json::to_string(&stored).unwrap();
        let back: StoredNotebook = serde_json::from_str(&json).unwrap();
        let doc = NoteDocument::from_parts(
            back.notes[0].id.clone(),
            back.notes[0].title.clone(),
            back.notes[0].created_at.clone(),
            back.notes[0].updated_at.clone(),
            &back.notes[0].text,
            &back.notes[0].red_indices,
            back.notes[0].pinned,
        );
        assert_eq!(doc.plain_text(), "Hello Crimson");
        assert_eq!(doc.red_indices(), vec![6, 7, 8, 9, 10, 11, 12]);
        assert!(doc.pinned);
    }

    #[test]
    fn delete_last_note_resets_to_blank_sheet() {
        let mut store = NotebookStore {
            notes: vec![NoteDocument::new("only", "Only Note", "Some text")],
            active_index: 0,
            sort_mode: SortMode::Recent,
            storage_path: std::env::temp_dir().join("nevermore_test_delete.json"),
        };
        store.delete_note(0);
        assert_eq!(store.notes.len(), 1);
        assert_eq!(store.notes[0].plain_text(), "");
        let _ = fs::remove_file(&store.storage_path);
    }
}
