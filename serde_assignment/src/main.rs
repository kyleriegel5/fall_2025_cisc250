use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::{self, Display, Formatter};
use std::fs;

#[derive(Debug, Deserialize, Serialize)]
struct Scores {
    name: String,
    wins: HashMap<Game, usize>,
}

impl Display for Scores {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{} has the following wins:\n", self.name)?;
        for win in &self.wins {
            write!(f, "\t{:?}: {}\n", win.0, win.1)?;
        }
        Ok(())
    }
}

#[derive(Debug, Hash, PartialEq, Eq, Deserialize, Serialize)]
enum Game {
    Solitaire,
    GoFish,
    War,
    TicTacToe,
}

fn main() {
    let input: String = fs::read_to_string("scores_input.json").unwrap_or_else(|err| {
        eprintln!("Error reading file: {err}");
        std::process::exit(1);
    });
    
    let mut scores: Scores = serde_json::from_str(&input).unwrap_or_else(|err| {
        eprintln!("Error parsing JSON: {err}");
        std::process::exit(1);
    });

    println!("Loaded:\n{scores}");

    *scores.wins.entry(Game::GoFish).or_insert(0) += 5;

    let output: String = serde_json::to_string_pretty(&scores).unwrap_or_else(|err| {
        eprintln!("Error serializing: {err}");
        std::process::exit(1);
    });

    fs::write("scores_output.json", output).unwrap_or_else(|err| {
        eprintln!("Error writing file: {err}");
        std::process::exit(1);
    });

    println!("Updated data written to scores_output.json");
}