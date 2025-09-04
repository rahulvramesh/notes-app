use anyhow::Result;
use gpui::{div, AnyElement, Context, Entity, IntoElement, Render, Window};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use std::collections::HashMap;

use crate::theme::Theme;

pub struct MarkdownRenderer {
    theme: Theme,
    options: Options,
}

impl MarkdownRenderer {
    pub fn new(theme: Theme) -> Self {
        let mut options = Options::empty();
        options.insert(Options::ENABLE_TABLES);
        options.insert(Options::ENABLE_FOOTNOTES);
        options.insert(Options::ENABLE_STRIKETHROUGH);
        options.insert(Options::ENABLE_TASKLISTS);

        Self { theme, options }
    }

    pub fn render_markdown(&self, content: &str) -> Vec<AnyElement> {
        let parser = Parser::new_ext(content, self.options);
        let mut elements = Vec::new();
        let mut current_text = String::new();
        let mut in_paragraph = false;

        for event in parser {
            match event {
                Event::Start(Tag::Paragraph) => {
                    in_paragraph = true;
                    current_text.clear();
                }
                Event::End(TagEnd::Paragraph) => {
                    if in_paragraph && !current_text.is_empty() {
                        elements.push(self.render_paragraph(&current_text));
                        current_text.clear();
                    }
                    in_paragraph = false;
                }
                Event::Start(Tag::Heading { level, .. }) => {
                    current_text.clear();
                }
                Event::End(TagEnd::Heading(level)) => {
                    if !current_text.is_empty() {
                        elements.push(self.render_heading(level as u8, &current_text));
                        current_text.clear();
                    }
                }
                Event::Text(text) => {
                    current_text.push_str(&text);
                }
                Event::Code(code) => {
                    current_text.push_str(&format!("`{}`", code));
                }
                Event::Start(Tag::CodeBlock(_)) => {
                    current_text.clear();
                }
                Event::End(TagEnd::CodeBlock) => {
                    if !current_text.is_empty() {
                        elements.push(self.render_code_block(&current_text));
                        current_text.clear();
                    }
                }
                _ => {}
            }
        }

        // Handle any remaining text
        if !current_text.is_empty() {
            elements.push(self.render_paragraph(&current_text));
        }

        elements
    }

    fn render_paragraph(&self, text: &str) -> AnyElement {
        div()
            .text_color(self.theme.text_color)
            .text_size(self.theme.body_text_size)
            .mb_3()
            .child(text.to_string())
            .into_any_element()
    }

    fn render_heading(&self, level: u8, text: &str) -> AnyElement {
        let size = match level {
            1 => self.theme.h1_text_size,
            2 => self.theme.h2_text_size,
            3 => self.theme.h3_text_size,
            _ => self.theme.body_text_size,
        };

        div()
            .text_color(self.theme.heading_color)
            .text_size(size)
            .font_weight(gpui::FontWeight::BOLD)
            .mb_4()
            .mt_6()
            .child(text.to_string())
            .into_any_element()
    }

    fn render_code_block(&self, code: &str) -> AnyElement {
        div()
            .bg(self.theme.code_background)
            .text_color(self.theme.code_text_color)
            .text_size(self.theme.code_text_size)
            .font_family("monospace")
            .p_4()
            .rounded_md()
            .mb_4()
            .child(code.to_string())
            .into_any_element()
    }
}

pub struct MarkdownView {
    content: String,
    renderer: MarkdownRenderer,
}

impl MarkdownView {
    pub fn new(content: String, theme: Theme) -> Self {
        Self {
            content,
            renderer: MarkdownRenderer::new(theme),
        }
    }

    pub fn update_content(&mut self, content: String) {
        self.content = content;
    }
}

impl Render for MarkdownView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let elements = self.renderer.render_markdown(&self.content);
        
        div()
            .flex()
            .flex_col()
            .p_4()
            .children(elements)
    }
}