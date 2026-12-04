use ratatui::layout::{Alignment, Constraint, Direction, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

use crate::app::{App, CharResult};

pub fn render(frame: &mut Frame, app: &App) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(3), Constraint::Length(3)])
        .split(frame.area());

    render_text(frame, app, layout[0]);
    render_status(frame, app, layout[1]);
}

fn render_text(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let cursor_visual_col = app.cursor.visual_column();

    // Render in visual order so RTL runs display right-to-left and mixed
    // LTR fragments (Latin words, digits) keep their own left-to-right
    // order within the line, exactly as `unicode-bidi` resolved it.
    let spans: Vec<Span> = app
        .cursor
        .render_order()
        .iter()
        .enumerate()
        .map(|(visual_col, &logical_idx)| {
            let ch = app.target[logical_idx];
            let result = app.results[logical_idx];

            let mut style = match result {
                CharResult::Correct => Style::default().fg(app.config.theme.correct_color()),
                CharResult::Incorrect => Style::default().fg(app.config.theme.incorrect_color()),
                CharResult::Untyped => Style::default().fg(app.config.theme.untyped_color()),
            };

            if visual_col == cursor_visual_col {
                style = style.add_modifier(Modifier::REVERSED);
            }

            Span::styled(ch.to_string(), style)
        })
        .collect();

    let block = Block::default().borders(Borders::ALL).title("farsype");
    let paragraph = Paragraph::new(Line::from(spans))
        .block(block)
        .alignment(Alignment::Right)
        .wrap(Wrap { trim: false });
    frame.render_widget(paragraph, area);
}

fn render_status(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let remaining = app
        .started_at
        .map(|started| app.duration.saturating_sub(started.elapsed()))
        .unwrap_or(app.duration);

    let text = format!("time left: {:>3}s   esc: quit", remaining.as_secs());
    let paragraph = Paragraph::new(text).block(Block::default().borders(Borders::ALL));
    frame.render_widget(paragraph, area);
}
