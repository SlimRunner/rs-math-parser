use std::io::{self, Write};

pub struct ReplReader {
    pub prompt: String,
}

pub enum ReplOpts {
    Exit,
    None,
}

impl ReplReader {
    pub fn read_user(&self) -> ReplOpts {
        let mut input = String::new();
        print!("{}", self.prompt);
        io::stdout().flush().unwrap();
        match io::stdin().read_line(&mut input) {
            Ok(_line) => match input.trim() {
                "exit" => ReplOpts::Exit,
                _ => ReplOpts::None,
            },
            Err(error) => panic!("{error}"),
        }
    }
}
