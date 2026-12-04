use std::time::Duration;

/// Typing speed and accuracy statistics for a single test.
///
/// WPM (words-per-minute) conventionally assumes 5 characters = 1 word, a
/// convention built around Latin-script typing cadence. Persian word
/// lengths and typing rhythm differ, so CPM (characters-per-minute) is
/// exposed as an equally first-class metric rather than a derived
/// afterthought.
#[derive(Debug, Default)]
pub struct Stats {
    pub correct_keystrokes: usize,
    pub total_keystrokes: usize,
    elapsed: Duration,
}

const CHARS_PER_WORD: f64 = 5.0;

impl Stats {
    pub fn record_keystroke(&mut self, correct: bool) {
        self.total_keystrokes += 1;
        if correct {
            self.correct_keystrokes += 1;
        }
    }

    pub fn finalize(&mut self, elapsed: Duration) {
        self.elapsed = elapsed;
    }

    pub fn accuracy(&self) -> f64 {
        if self.total_keystrokes == 0 {
            return 0.0;
        }
        self.correct_keystrokes as f64 / self.total_keystrokes as f64
    }

    pub fn cpm(&self) -> f64 {
        let minutes = self.elapsed.as_secs_f64() / 60.0;
        if minutes <= 0.0 {
            return 0.0;
        }
        self.correct_keystrokes as f64 / minutes
    }

    pub fn wpm(&self) -> f64 {
        self.cpm() / CHARS_PER_WORD
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accuracy_with_no_keystrokes_is_zero() {
        let stats = Stats::default();
        assert_eq!(stats.accuracy(), 0.0);
    }

    #[test]
    fn perfect_accuracy() {
        let mut stats = Stats::default();
        for _ in 0..10 {
            stats.record_keystroke(true);
        }
        assert_eq!(stats.accuracy(), 1.0);
    }

    #[test]
    fn cpm_and_wpm_relationship() {
        let mut stats = Stats::default();
        for _ in 0..100 {
            stats.record_keystroke(true);
        }
        stats.finalize(Duration::from_secs(60));
        assert_eq!(stats.cpm(), 100.0);
        assert_eq!(stats.wpm(), 20.0);
    }
}
