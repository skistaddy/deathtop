use crate::imports::*;

pub struct Config {
    pub atomic: bool,
    pub cards: Option<Vec<PathBuf>>,
    pub debug: bool,
    pub takeover: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            atomic: false,
            cards: None,
            debug: cfg!(debug_assertions),
            takeover: false,
        }
    }
}
