use std::env;
use std::process;
use results::{Config, MatchResult, Errors, Match};

fn main() {
    // env::args returns an iterator. Now passing ownership of the iterator returned from 'env::args' to 'Config::build' directly
    let args: Vec<String> = env::args().collect();
    let config = match Config::build(&args) {
        Ok(correct) => correct,
        Err(_) => {
            eprintln!("{}", Errors::NotEnoughArgs);
            process::exit(1);
        }
    };

    match results::run(&config) {
        Ok(soccer_matches) => {
            let (wins, losses, ties) = 
                soccer_matches.into_iter().fold((0u8, 0u8, 0u8), |(wins, losses, ties), soccer_match_info: Match| {
                println!("{soccer_match_info}");

            match soccer_match_info.team_result {
                MatchResult::Win => (wins + 1, losses, ties),
                MatchResult::Loss => (wins, losses + 1, ties),
                MatchResult::Tie => (wins, losses, ties + 1),
            }});

            println!(
                "Conference record for {}: {}-{}-{}",
                config.team_name, wins, losses, ties
            );
        },
        
        // Custom error here?
        Err(err) => {
            eprintln!("Application error: {err}"); 
            process::exit(1)
        }
    };
}