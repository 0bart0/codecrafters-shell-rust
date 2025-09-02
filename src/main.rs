#[allow(unused_imports)]
use std::io::{self, Write};
use std::path::Path;
use std::fs;
use std::os::unix::fs::PermissionsExt;

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let tokens: Vec<&str> = input.split_whitespace().collect();
        let command: &str = tokens[0];
        let builtins: Vec<&str> = vec!["echo", "exit", "type", "pwd"];
        let path = std::env::var("PATH").expect("cannot get PATH");
        if  command == "exit" {
            if tokens.len() == 1 { std::process::exit(0); }
            let status: i32 = tokens[1].parse().unwrap();
            std::process::exit(status);
        } else if command == "echo" {
            for token in tokens.iter().skip(1) {
                print!("{} ", token);
            }
            println!();
        } else if command == "type" {
            let path_exec = find_exec(&path, tokens[1]);
            if builtins.contains(&tokens[1]) {
                println!("{} is a shell builtin", tokens[1]);
            } else if path_exec.is_some() {
                println!("{} is {}", tokens[1], path_exec.unwrap().display()); 
            } else {
                println!("{}: not found", tokens[1]);
            }
        } else if command == "pwd" {
            let cwd = std::env::current_dir().expect("cannot access current working directory");
            println!("{}", cwd.display());
        } else if command == "cd" {
            if tokens[1] == "~" {
                let home = std::env::var("HOME").expect("cannot get HOME env variable");
                let _ = std::env::set_current_dir(home);
                continue;
            }
            let res = std::env::set_current_dir(tokens[1]);
            if res.is_err() { println!("cd: {}: No such file or directory", tokens[1]); }
        } else if find_exec(&path, command).is_some() {
            let mut command = std::process::Command::new(command);
            for token in &tokens[1..] {
                command.arg(token);
            }
            let _ = command.status();
        } else {
            println!("{}: command not found", input.trim());
        }
    }
}


fn find_exec(path: &str, exec_name: &str) -> Option<std::path::PathBuf>{
    let path_trimmed = path.trim_start_matches("PATH=").trim_end_matches(":$PATH").trim_matches('"');
    for dir in path_trimmed.split(':') {
        let candidate = Path::new(dir).join(exec_name);
        if candidate.is_file() && is_exec(&candidate) {
            return Some(candidate);
        }
    }
    None
}

fn is_exec(path: &std::path::PathBuf) -> bool {
    let meta_data = fs::metadata(path).unwrap();
    let mode = meta_data.permissions().mode();
    mode & 0o111 != 0
}
