use ratatui::layout::{Alignment, Constraint, Direction, Layout};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::app::App;

pub fn render(frame: &mut Frame, app: &App) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(7), Constraint::Min(1)])
        .split(frame.area());

    let lines = vec![
        Line::from(format!("WPM:      {:.1}", app.stats.wpm())),
        Line::from(format!("CPM:      {:.1}", app.stats.cpm())),
        Line::from(format!("Accuracy: {:.1}%", app.stats.accuracy() * 100.0)),
        Line::from(format!(
            "Keystrokes: {} correct / {} total",
            app.stats.correct_keystrokes, app.stats.total_keystrokes
        )),
        Line::from(""),
        Line::from("esc: quit"),
    ];

    let block = Block::default().borders(Borders::ALL).title("Results");
    let paragraph = Paragraph::new(lines)
        .block(block)
        .alignment(Alignment::Left);
    frame.render_widget(paragraph, layout[0]);
}
