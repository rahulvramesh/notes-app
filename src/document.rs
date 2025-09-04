use anyhow::Result;
use gpui::{Context, Entity, EventEmitter};
use ropey::Rope;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DocumentId(Uuid);

impl DocumentId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentMetadata {
    pub title: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub modified_at: chrono::DateTime<chrono::Utc>,
    pub tags: Vec<String>,
}

pub struct Document {
    pub id: DocumentId,
    pub path: PathBuf,
    pub buffer: Rope,
    pub metadata: DocumentMetadata,
    pub is_dirty: bool,
}

impl Document {
    pub fn new(path: PathBuf, content: String) -> Self {
        let now = chrono::Utc::now();
        let title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled")
            .to_string();

        Self {
            id: DocumentId::new(),
            path,
            buffer: Rope::from_str(&content),
            metadata: DocumentMetadata {
                title,
                created_at: now,
                modified_at: now,
                tags: Vec::new(),
            },
            is_dirty: false,
        }
    }

    pub fn from_file(path: PathBuf) -> Result<Self> {
        let content = std::fs::read_to_string(&path)?;
        Ok(Self::new(path, content))
    }

    pub fn insert_text(&mut self, pos: usize, text: &str) {
        self.buffer.insert(pos, text);
        self.is_dirty = true;
        self.metadata.modified_at = chrono::Utc::now();
    }

    pub fn delete_range(&mut self, start: usize, end: usize) {
        self.buffer.remove(start..end);
        self.is_dirty = true;
        self.metadata.modified_at = chrono::Utc::now();
    }

    pub fn text(&self) -> String {
        self.buffer.to_string()
    }

    pub fn save(&mut self) -> Result<()> {
        std::fs::write(&self.path, self.text())?;
        self.is_dirty = false;
        Ok(())
    }
}

pub struct DocumentManager {
    documents: HashMap<DocumentId, Document>,
    active_document: Option<DocumentId>,
}

impl DocumentManager {
    pub fn new() -> Self {
        Self {
            documents: HashMap::new(),
            active_document: None,
        }
    }

    pub fn open_document(&mut self, path: PathBuf, cx: &mut Context<Self>) -> Result<DocumentId> {
        let document = Document::from_file(path)?;
        let id = document.id.clone();
        
        self.documents.insert(id.clone(), document);
        self.active_document = Some(id.clone());
        
        cx.emit(DocumentEvent::Opened(id.clone()));
        cx.notify();
        
        Ok(id)
    }

    pub fn get_active_document(&self) -> Option<&Document> {
        self.active_document
            .as_ref()
            .and_then(|id| self.documents.get(id))
    }

    pub fn get_active_document_mut(&mut self) -> Option<&mut Document> {
        self.active_document
            .as_ref()
            .and_then(|id| self.documents.get_mut(id))
    }
}

#[derive(Debug, Clone)]
pub enum DocumentEvent {
    Opened(DocumentId),
    Closed(DocumentId),
    Modified(DocumentId),
    Saved(DocumentId),
}

impl EventEmitter<DocumentEvent> for DocumentManager {}