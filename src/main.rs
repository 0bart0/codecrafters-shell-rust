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
        let commands: Vec<&str> = vec!["echo", "exit", "type"];
        if  command == "exit" {
            let status: i32 = tokens[1].parse().unwrap();
            std::process::exit(status);
        } else if command == "echo" {
            for token in tokens.iter().skip(1) {
                print!("{} ", token);
            }
            println!();
        } else if command == "type" {
            if commands.contains(&tokens[1]) {
                println!("{} is a shell builtin", tokens[1]);
            } else {
                println!("{}: not found", tokens[1]);
            }
        } else {
            println!("{}: command not found", input.trim());
        }
    }
}
