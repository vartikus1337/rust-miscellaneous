use crossterm::event;
use crossterm::event::{Event, KeyCode, KeyEventKind};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| {
                frame.render_widget("Hello world!, `q` - exit", frame.area())
            })?;

            match event::read()? {
                Event::Key(key) => {
                    if key.kind != KeyEventKind::Press {
                        continue
                    }
                    match key.code {
                        KeyCode::Esc | KeyCode::Char('q') => {
                            ratatui::restore();
                            break Ok(());
                        },
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    })
}
