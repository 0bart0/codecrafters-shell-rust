#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let tokens: Vec<&str> = input.split_whitespace().collect();
        let command: &str = tokens[0];
        if  command == "exit" {
            let status: i32 = tokens[1].parse().unwrap();
            std::process::exit(status);
        } else if command == "echo" {
            for token in tokens.iter().skip(1) {
                print!("{} ", token);
            }
            println!();
        }
        else {
            println!("{}: command not found", input.trim());
        }
    }
}
