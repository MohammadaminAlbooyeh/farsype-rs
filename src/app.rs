use std::io;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::DefaultTerminal;

use crate::bidi;
use crate::config::Config;
use crate::stats::Stats;
use crate::ui;

/// The current phase of a typing test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Typing,
    Paused,
    Results,
}

/// A single typed character, compared against the target text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharResult {
    Correct,
    Incorrect,
    Untyped,
}

pub struct App {
    /// The target text, already reshaped for display.
    pub target: Vec<char>,
    /// What the user has typed so far, aligned with `target`.
    pub results: Vec<CharResult>,
    pub cursor: bidi::cursor::CursorState,
    pub phase: Phase,
    pub duration: Duration,
    pub started_at: Option<Instant>,
    pub stats: Stats,
    pub config: Config,
}

impl App {
    pub fn new(target_text: String, duration_secs: u64, config: Config) -> Self {
        let reshaped = bidi::reshape::reshape(&target_text);
        let target: Vec<char> = reshaped.chars().collect();
        let results = vec![CharResult::Untyped; target.len()];
        let cursor = bidi::cursor::CursorState::new(&target);

        Self {
            target,
            results,
            cursor,
            phase: Phase::Typing,
            duration: Duration::from_secs(duration_secs),
            started_at: None,
            stats: Stats::default(),
            config,
        }
    }

    pub fn run(&mut self, mut terminal: DefaultTerminal) -> io::Result<()> {
        loop {
            terminal.draw(|frame| match self.phase {
                Phase::Typing | Phase::Paused => ui::typing_view::render(frame, self),
                Phase::Results => ui::results_view::render(frame, self),
            })?;

            if !event::poll(Duration::from_millis(100))? {
                self.check_timeout();
                continue;
            }

            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match key.code {
                    KeyCode::Esc => return Ok(()),
                    KeyCode::Char(c) if self.phase == Phase::Typing => self.on_char(c),
                    KeyCode::Backspace if self.phase == Phase::Typing => self.on_backspace(),
                    _ => {}
                }
            }

            self.check_timeout();
        }
    }

    fn on_char(&mut self, c: char) {
        if self.started_at.is_none() {
            self.started_at = Some(Instant::now());
        }

        let pos = self.cursor.position();
        if pos >= self.target.len() {
            return;
        }

        let correct = self.target[pos] == c;
        self.results[pos] = if correct {
            CharResult::Correct
        } else {
            CharResult::Incorrect
        };
        self.stats.record_keystroke(correct);
        self.cursor.advance();

        if self.cursor.position() >= self.target.len() {
            self.finish();
        }
    }

    fn on_backspace(&mut self) {
        if self.cursor.position() == 0 {
            return;
        }
        self.cursor.retreat();
        self.results[self.cursor.position()] = CharResult::Untyped;
    }

    fn check_timeout(&mut self) {
        if self.phase != Phase::Typing {
            return;
        }
        if let Some(started) = self.started_at {
            if started.elapsed() >= self.duration {
                self.finish();
            }
        }
    }

    fn finish(&mut self) {
        self.phase = Phase::Results;
        if let Some(started) = self.started_at {
            self.stats.finalize(started.elapsed());
        }
    }
}
