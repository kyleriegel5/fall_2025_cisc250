use std::env;
use std::process;
use results2::{Config, Errors};

fn main() {
    // UPDATE/COMMENT CHANGES
    let args: Vec<String> = env::args().collect();
    let config = match Config::build(&args) {
        Ok(correct) => correct,
        Err(_) => {
            eprintln!("{}", Errors::NotEnoughArgs);
            process::exit(1);
        }
    };

    // UPDATE/COMMENT CHANGES
    match results2::run(&config) {
        Ok(r) => {
            for result in r.results {
                println!("{result}");
            }
            println!("{}", r.totals);
        }
        Err(e) => {
            eprintln!("Application error: {e}");
            process::exit(1);
        }
    }
}