use std::io;

pub struct ReplReader {}

pub enum ReplOpts {
    Exit,
    None,
}

impl ReplReader {
    pub fn read_user(&self) -> ReplOpts {
        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(_line) => {
                if input.trim() == "exit" {
                    ReplOpts::Exit
                } else {
                    ReplOpts::None
                }
            }
            Err(error) => panic!("{error}"),
        }
    }
}
