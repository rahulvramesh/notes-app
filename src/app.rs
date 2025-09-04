use anyhow::Result;
use gpui::{App, Context, Entity, Render, Window, div};
use std::path::PathBuf;

use crate::document::DocumentManager;
use crate::settings::Settings;
use crate::theme::Theme;
use crate::ui::MainView;

pub struct NotesApp {
    document_manager: Entity<DocumentManager>,
    settings: Settings,
    theme: Theme,
}

impl NotesApp {
    pub fn new(cx: &mut App) -> Result<Entity<Self>> {
        let settings = Settings::load()?;
        let theme = Theme::default();
        let document_manager = cx.new(DocumentManager::new());

        let app = Self {
            document_manager,
            settings,
            theme,
        };

        Ok(cx.new(app))
    }

    pub fn build_main_window(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<MainView> {
        cx.new(MainView::new(
            self.document_manager.clone(),
            &self.theme,
            window,
            cx,
        ))
    }

    pub fn open_document(&mut self, path: PathBuf, cx: &mut Context<Self>) -> Result<()> {
        self.document_manager.update(cx, |manager, cx| {
            manager.open_document(path, cx)
        })?
    }
}

impl Render for NotesApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div().child("Notes App")
    }
}