use std::io;

struct ReplReader {}

enum ReplOpts {
    Exit,
    None,
}

impl ReplReader {
    fn read_user(&self) -> ReplOpts {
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

fn main() {
    let reader = ReplReader {};
    loop {
        match reader.read_user() {
            ReplOpts::Exit => {
                break;
            }
            ReplOpts::None => println!("unrecognized function"),
        }
    }
}
