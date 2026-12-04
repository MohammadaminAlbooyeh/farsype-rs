use serde::{Deserialize, Serialize};

/// User-configurable settings, loaded from a config file in a future
/// version; for now this just holds the in-memory defaults.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub theme: Theme,
    pub default_duration_secs: u64,
    pub default_corpus: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub correct: String,
    pub incorrect: String,
    pub untyped: String,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            correct: "green".into(),
            incorrect: "red".into(),
            untyped: "darkgray".into(),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            default_duration_secs: 30,
            default_corpus: "common".into(),
        }
    }
}
