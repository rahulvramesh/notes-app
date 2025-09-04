use gpui::{Hsla, Length};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    
    // Colors
    pub background: Hsla,
    pub surface: Hsla,
    pub text_color: Hsla,
    pub heading_color: Hsla,
    pub code_background: Hsla,
    pub code_text_color: Hsla,
    pub accent_color: Hsla,
    pub border_color: Hsla,
    
    // Typography
    pub body_text_size: Length,
    pub h1_text_size: Length,
    pub h2_text_size: Length,
    pub h3_text_size: Length,
    pub code_text_size: Length,
    
    // Spacing
    pub base_padding: Length,
    pub base_margin: Length,
}

impl Default for Theme {
    fn default() -> Self {
        Self::light_theme()
    }
}

impl Theme {
    pub fn light_theme() -> Self {
        Self {
            name: "Light".to_string(),
            
            // Light theme colors
            background: Hsla::new(0.0, 0.0, 0.98, 1.0),
            surface: Hsla::new(0.0, 0.0, 1.0, 1.0),
            text_color: Hsla::new(0.0, 0.0, 0.1, 1.0),
            heading_color: Hsla::new(0.0, 0.0, 0.05, 1.0),
            code_background: Hsla::new(0.0, 0.0, 0.95, 1.0),
            code_text_color: Hsla::new(0.0, 0.0, 0.2, 1.0),
            accent_color: Hsla::new(210.0, 0.8, 0.5, 1.0),
            border_color: Hsla::new(0.0, 0.0, 0.9, 1.0),
            
            // Typography
            body_text_size: Length::Definite(14.0.into()),
            h1_text_size: Length::Definite(24.0.into()),
            h2_text_size: Length::Definite(20.0.into()),
            h3_text_size: Length::Definite(16.0.into()),
            code_text_size: Length::Definite(12.0.into()),
            
            // Spacing
            base_padding: Length::Definite(8.0.into()),
            base_margin: Length::Definite(8.0.into()),
        }
    }

    pub fn dark_theme() -> Self {
        Self {
            name: "Dark".to_string(),
            
            // Dark theme colors
            background: Hsla::new(0.0, 0.0, 0.08, 1.0),
            surface: Hsla::new(0.0, 0.0, 0.12, 1.0),
            text_color: Hsla::new(0.0, 0.0, 0.9, 1.0),
            heading_color: Hsla::new(0.0, 0.0, 0.95, 1.0),
            code_background: Hsla::new(0.0, 0.0, 0.15, 1.0),
            code_text_color: Hsla::new(0.0, 0.0, 0.8, 1.0),
            accent_color: Hsla::new(210.0, 0.8, 0.6, 1.0),
            border_color: Hsla::new(0.0, 0.0, 0.2, 1.0),
            
            // Typography
            body_text_size: Length::Definite(14.0.into()),
            h1_text_size: Length::Definite(24.0.into()),
            h2_text_size: Length::Definite(20.0.into()),
            h3_text_size: Length::Definite(16.0.into()),
            code_text_size: Length::Definite(12.0.into()),
            
            // Spacing
            base_padding: Length::Definite(8.0.into()),
            base_margin: Length::Definite(8.0.into()),
        }
    }
}