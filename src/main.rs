pub mod io_utils;
pub mod math;

use io_utils::repl_reader::ReplReader;
use io_utils::repl_reader::ReplOpts;

fn main() {
    let reader = ReplReader {
        prompt: String::from(">> "),
    };
    loop {
        match reader.read_user() {
            ReplOpts::Exit => {
                break;
            }
            ReplOpts::None => println!("unrecognized function"),
        }
    }
}
