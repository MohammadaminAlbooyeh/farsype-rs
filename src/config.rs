use std::fs;
use std::path::PathBuf;

use ratatui::style::Color;
use serde::{Deserialize, Serialize};

/// User-configurable settings, loaded from `~/.config/farsype/config.toml`
/// when present, falling back to defaults otherwise.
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

impl Theme {
    pub fn correct_color(&self) -> Color {
        parse_color(&self.correct, Color::Green)
    }

    pub fn incorrect_color(&self) -> Color {
        parse_color(&self.incorrect, Color::Red)
    }

    pub fn untyped_color(&self) -> Color {
        parse_color(&self.untyped, Color::DarkGray)
    }
}

/// Maps a handful of common color names to a `ratatui::style::Color`,
/// falling back to `default` for anything unrecognized rather than
/// failing config loading over a typo.
fn parse_color(name: &str, default: Color) -> Color {
    match name.to_ascii_lowercase().as_str() {
        "black" => Color::Black,
        "red" => Color::Red,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "blue" => Color::Blue,
        "magenta" => Color::Magenta,
        "cyan" => Color::Cyan,
        "gray" | "grey" => Color::Gray,
        "darkgray" | "darkgrey" => Color::DarkGray,
        "lightred" => Color::LightRed,
        "lightgreen" => Color::LightGreen,
        "lightyellow" => Color::LightYellow,
        "lightblue" => Color::LightBlue,
        "lightmagenta" => Color::LightMagenta,
        "lightcyan" => Color::LightCyan,
        "white" => Color::White,
        _ => default,
    }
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

impl Config {
    /// The config file path: `~/.config/farsype/config.toml`. Returns
    /// `None` if `$HOME` isn't set.
    fn path() -> Option<PathBuf> {
        let home = std::env::var_os("HOME")?;
        Some(PathBuf::from(home).join(".config/farsype/config.toml"))
    }

    /// Loads config from disk, falling back to defaults if the file is
    /// missing, unreadable, or fails to parse (a malformed config should
    /// never stop the app from starting).
    pub fn load() -> Self {
        Self::path()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|contents| toml::from_str(&contents).ok())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_color_name_falls_back_to_default() {
        assert_eq!(parse_color("not-a-color", Color::Green), Color::Green);
    }

    #[test]
    fn known_color_name_parses_case_insensitively() {
        assert_eq!(parse_color("RED", Color::Green), Color::Red);
    }

    #[test]
    fn default_config_round_trips_through_toml() {
        let config = Config::default();
        let serialized = toml::to_string(&config).unwrap();
        let parsed: Config = toml::from_str(&serialized).unwrap();
        assert_eq!(parsed.default_duration_secs, config.default_duration_secs);
    }
}
