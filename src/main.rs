use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::Rect,
    prelude::*,
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::*,
};
use std::io;
use germ;
use url;

#[derive(Debug, Default)]
pub struct App {
    counter: u8,
    exit: bool,
}
impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }
    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            // it's important to check that the event is a key press event as
            // crossterm also emits key release and repeat events on Windows.
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Char('i') => self.send_gemini_request("legumes"),
            _ => {}
        }
    }
    
    fn exit(&mut self) {
        self.exit = true;
    }

    async fn send_gemini_request(&mut self, url: &str) {
        perform_germ_request("gemini://tilde.team/~khuxkm/leo/");
    }
}
impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from("Ganymede Minimal".bold());
        let block = Block::bordered()
            .title(title.centered())
            .border_set(border::THICK);
        let counter_text = Text::from(vec![Line::from(vec![
            "Value: ".into(),
            self.counter.to_string().yellow(),
        ])]);
        Paragraph::new(counter_text)
            .centered()
            .block(block)
            .render(area, buf);
    }
}

// Async helper function to perform germ request
async fn perform_germ_request(url: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    // Parse the URL
    let parsed_url = url::Url::parse(url).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
    
    // Perform a non-blocking request to the Gemini capsule
    let request = germ::request::request(&parsed_url).await;

    match request {
        // If the request was successful, return the content
        Ok(response) => {
            // Return the content of the response, if present
            match response.content() {
                Some(content) => Ok(content.to_string()),
                None => Ok("Response had no content".to_string()),
            }
        }
        // If the request was unsuccessful, return an error
        Err(e) => Err(Box::new(std::io::Error::new(std::io::ErrorKind::Other, format!("Germ error: {}", e)))),
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut terminal = ratatui::init();
    App::default().run(&mut terminal)?;
    ratatui::restore();
    Ok(())
}
