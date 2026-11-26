use std::fs;

// read a chapter of bible
use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    layout::{Constraint, Layout},
    widgets::{Block, Paragraph, Wrap},
};

use crate::downloadbible::{BibleBook, get_bible_dir, new_testament_contents, old_testament_contents};

pub fn matchContents_bible(bookname: String) -> Result<BibleBook, Box<dyn std::error::Error>> {
    let ot_contents = old_testament_contents();
    let nt_contents = new_testament_contents();

    if let Some(book) = ot_contents.iter().find(|b| b.name == bookname) {
        return Ok(*book);
    }
    else if let Some(book) = nt_contents.iter().find(|b| b.name == bookname) {
        return Ok(*book);
    } 
    else {
        return Err("Not able to found Book youre refrencing to.".into())
    }
}

pub fn fetch_bible_text(book: BibleBook, chapter: u8) -> Result<String, Box<dyn std::error::Error>> {
    let bible_contents_dir = get_bible_dir().unwrap().join(book.name);
    let filepat = bible_contents_dir.to_str().unwrap();
    let filepat2 = format!("{}/{}", filepat, chapter);
    Ok(fs::read_to_string(filepat2).unwrap())
}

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

