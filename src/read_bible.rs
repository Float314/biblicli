// read a chapter of bible
use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    layout::{Constraint, Layout},
    widgets::{Block, Paragraph, Wrap},
};

pub fn read_render(txt: String) -> Result<(), Box<dyn std::error::Error>> {
    let book_text = txt.to_owned(); // we use this casuse this dunction is borrowed
    let mut scroll: u16 = 0;

    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| {
                // Center the text column like a real book page
                let [_, area, _] = Layout::horizontal([
                    Constraint::Fill(1),
                    Constraint::Max(120), // Max 80 chars wide for comfortable reading
                    Constraint::Fill(1),
                ])
                .areas(frame.area());

                let page = Paragraph::new(book_text.as_str())
                    .wrap(Wrap { trim: false })
                    .scroll((scroll, 0))
                    .block(Block::bordered().title("Chapter 1"));

                frame.render_widget(page, area);
            })?;

            // Blocks until a key is pressed (0% CPU while reading)
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Down | KeyCode::Char('j') => scroll = scroll.saturating_add(1),
                    KeyCode::Up | KeyCode::Char('k') => scroll = scroll.saturating_sub(1),
                    KeyCode::PageDown => scroll = scroll.saturating_add(20),
                    KeyCode::PageUp => scroll = scroll.saturating_sub(20),
                    _ => {}
                }
            }
        }
        Ok(())
    })
}

