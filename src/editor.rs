use crossterm::event::{read, Event::Key, KeyCode::Char};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};

pub struct Editor {}

impl Default for Editor {
    fn default() -> Self {
        Editor {}
    }
}

impl Editor {
    pub fn run(&self) {
        if let Err(err) = self.repl() {
            panic!("Editor error: {err:#?}");
        }

        println!("Editor finish.");
    }
    
    pub fn repl(&self) -> Result<(), std::io::Error> {
        enable_raw_mode()?;
    
        loop {
            if let Key(event) = read()? {
                println!("{event:?}\r");
                if let Char('q') = event.code { break }
            }
        }
        
        disable_raw_mode()?;
        Ok(())
    }
}