use crate::*;

#[derive(Debug)]
pub struct Config {
    pub atomic: bool,
    pub exec: Vec<String>,
    pub cards: Option<Vec<PathBuf>>,
    pub debug: bool,
    pub font_size: f32,
    pub takeover: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            atomic: false,
            exec: vec![],
            cards: None,
            debug: cfg!(debug_assertions),
            font_size: 20.0,
            takeover: false,
        }
    }
}
