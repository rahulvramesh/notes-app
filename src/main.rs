use anyhow::Result;
use gpui::{App, Application, Window};
use log::info;

mod app;
mod document;
mod editor;
mod markdown;
mod settings;
mod theme;
mod ui;

use app::NotesApp;

fn main() -> Result<()> {
    env_logger::init();
    info!("Starting Notes App");

    Application::new().run(|cx: &mut App| {
        // Initialize the main application
        let app = NotesApp::new(cx)?;
        
        // Open the main window
        cx.open_window(Default::default(), |window: &mut Window, cx| {
            app.build_main_window(window, cx)
        })?;

        Ok(())
    })
}