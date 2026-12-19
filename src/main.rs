use std::env;
use std::fs;

mod parser;

struct Config {
    path: String,
}

fn run(config: &Config) {
    let path = &config.path;
    let content = fs::read(path).unwrap_or_else(|e| panic!("Failed to open {}: {}", path, e));
    let res = parser::parse(&content).expect("ggs");
    println!("{:#?}", res)
}

fn main() {
    let args_n = env::args().len();
    if args_n < 2 {
        let file_name = env::args().nth(0).unwrap_or(String::from("./file_name"));
        eprintln!("Usage: {file_name} <PATH>");
    }
    let config = Config {
        path: env::args().nth(1).expect("No path provided"),
    };
    run(&config);
}
