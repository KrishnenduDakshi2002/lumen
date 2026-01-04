use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();

    for line in stdin.lock().lines() {
        match line {
            Ok(content) => {
                println!("content = {}", content);
            }
            Err(error) => {
                eprintln!("error reading line: {}", error);
                break;
            }
        }
    }
}
