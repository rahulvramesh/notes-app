use gpui::{
    div, Context, Entity, IntoElement, Render, Window, 
    FlexDirection, Length, Styled, ParentElement
};

use crate::document::DocumentManager;
use crate::markdown::MarkdownView;
use crate::theme::Theme;

pub struct MainView {
    document_manager: Entity<DocumentManager>,
    markdown_view: Option<Entity<MarkdownView>>,
    theme: Theme,
}

impl MainView {
    pub fn new(
        document_manager: Entity<DocumentManager>,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            document_manager,
            markdown_view: None,
            theme: theme.clone(),
        }
    }

    fn render_sidebar(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .w(Length::Definite(250.0.into()))
            .h_full()
            .bg(self.theme.surface)
            .border_r_1()
            .border_color(self.theme.border_color)
            .p_4()
            .child("File Explorer")
            .child(
                div()
                    .mt_4()
                    .child("Recent Files:")
            )
    }

    fn render_editor(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .bg(self.theme.background)
            .child(
                div()
                    .flex()
                    .h_full()
                    .child(self.render_text_editor())
                    .child(self.render_preview())
            )
    }

    fn render_text_editor(&self) -> impl IntoElement {
        div()
            .flex_1()
            .h_full()
            .bg(self.theme.surface)
            .border_r_1()
            .border_color(self.theme.border_color)
            .p_4()
            .child("Text Editor")
            .child(
                div()
                    .mt_4()
                    .text_color(self.theme.text_color)
                    .child("# Welcome to Notes App\n\nStart typing your markdown here...")
            )
    }

    fn render_preview(&self) -> impl IntoElement {
        div()
            .flex_1()
            .h_full()
            .bg(self.theme.background)
            .p_4()
            .child("Markdown Preview")
            .child(
                div()
                    .mt_4()
                    .child("Preview will appear here...")
            )
    }

    fn render_toolbar(&self) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .h(Length::Definite(40.0.into()))
            .bg(self.theme.surface)
            .border_b_1()
            .border_color(self.theme.border_color)
            .px_4()
            .child("Notes App")
            .child(
                div()
                    .flex_1()
                    .flex()
                    .justify_end()
                    .child("File | Edit | View")
            )
    }
}

impl Render for MainView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(self.theme.background)
            .child(self.render_toolbar())
            .child(
                div()
                    .flex()
                    .flex_1()
                    .child(self.render_sidebar())
                    .child(self.render_editor())
            )
    }
}