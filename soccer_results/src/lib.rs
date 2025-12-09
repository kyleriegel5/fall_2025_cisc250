use std::fs;
use std::fmt;

/* 
Still looking to improve: Unit tests for functions and errors, determine where some custom errors aren't needed/aren't being used
*/
#[derive(Debug)]
pub struct Config {
    pub team_name: String,
    pub file_path: String,
}

impl Config {
    /*
    Parameter 'args' can be any type that implements the 'Iterator' trait and returns 'String' items
    Taking ownership of 'args' and mutating it by iterating over it.
    Can this be improved by somehow making 'args' immutable?
    */
    pub fn build(args: &[String]) -> Result<Config, Errors> {

        /*
        Call 'next' to get the value to put in 'team_name' field of 'Config'.
        If 'next' returns 'Some', 'match' is used to extract the value.
        If it returns 'None', not enough arguments were given and returns an 'Err' value.
        */
        let team_name: String = match args.get(1) {
            Some(arg) => arg.to_owned(),
            None => return Err(Errors::TeamNameArgNotFound),
            // Don't need this custom error?
        };

        /* Same concept as 'team_name' above ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ */
        let file_path: String = match args.get(2) {
            Some(arg) => arg.to_owned(),
            None => return Err(Errors::FilePathArgNotFound),
            // Don't need this custom error? 
        };

        Ok(Config {
            team_name,
            file_path,
        })
    }
}

/* Match will be used to format each line that matches 'team_name' */
// #[derive(Clone)] /* For 'set_record' */
pub struct Match {
    pub team: Box<str>,
    pub team_score: u8,
    pub opp_score: u8,
    pub opp_team: String,
    pub team_result: MatchResult,
}

/* Formats each Match instance */
impl fmt::Display for Match {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{} {}-{} {}, Result: {}",
            self.team, self.team_score, self.opp_score, self.opp_team, self.team_result
        )
    }
}

/// Comment Changes
// This implementation of Match will set the fields of the Match struct with the 'get_"x"' functions respectively,
// and that instance of Match is in the get_match function
impl Match {
    pub fn get_match(line: &str, team_name: Box<str>) -> Result<Self, Errors> {
        let team_score: u8 = get_team_score(line, &team_name)?;
        let opp_score: u8 = get_opp_score(line, &team_name)?;
        let opp_team: String = get_opp_team(line, &team_name)?;
        let team_result: MatchResult = get_result(team_score, opp_score);
        
        Ok(Self {
            team: team_name,
            team_score,
            opp_score,
            opp_team,
            team_result,
        })
    }
}

#[derive(Debug, PartialEq)]
pub enum Errors {
    TeamNameArgNotFound,
    FilePathArgNotFound,
    OpponentNotFound,
    TeamNameNotFound,
    FirstScoreNumberNotFound,
    LastScoreNumberNotFound,
    FileReadError,
    NotEnoughArgs,

}

impl std::error::Error for Errors {}

impl fmt::Display for Errors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let i: &'static str = match self {
            Errors::TeamNameArgNotFound => "CUSTOM ERROR: Team name argument wasn't found",
            Errors::FilePathArgNotFound => "CUSTOM ERROR: File path argument wasn't found",
            Errors::OpponentNotFound => "CUSTOM ERROR: Opponent team was not found in a soccer match, but which soccer match?",
            Errors::TeamNameNotFound => "CUSTOM ERROR: Couldn't find the given team name, but what team name?",
            Errors::FirstScoreNumberNotFound => "CUSTOM ERROR: First number was not found in a soccer match, but which soccer match?",
            Errors::LastScoreNumberNotFound => "CUSTOM ERROR: Last number was not found in a soccer match, but which soccer match?",
            Errors::FileReadError => "CUSTOM ERROR: The file or file path doesn't exist, or user doesn't have permissions to access file or file path",
            Errors::NotEnoughArgs => "CUSTOM ERROR: Not enough arguments were given",
        };

        write!(
            f,
            "{}",
            i
        )
    }
}

/*
This will get the first number of each line, by first splitting the line into an iterator of words (.split_whitespace()).
Then tries to parse each word as a 'u8' number, and returns the first successful parse (.find_map(|word: &str| word.parse::<u8>().ok())).
Then if a number was successfuly found it will be returned, or if not successful will return 0 by default (.unwrap_or(0)).
*/
// Custome Error doesn't work. Troubleshoot
pub fn get_first_number(line: &str) -> Result<u8, Errors> { 
    line.split_whitespace()
    .find_map(|word: &str| word.parse::<u8>().ok())
    .ok_or_else(|| Errors::FirstScoreNumberNotFound)
    // Change to Ok and Err?
}

/* 
Same concept as 'get_first_number' above ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
Only difference is iterator's direction is reversed (.rev()).
*/
// Custome Error doesn't work. Troubleshoot
pub fn get_last_number(line: &str) -> Result<u8, Errors> {
    line.split_whitespace()
    .rev()
    .find_map(|word: &str| word.parse::<u8>().ok())
    .ok_or_else(|| Errors::LastScoreNumberNotFound)
    // Change to Ok and Err?

}

/*
This function will get the requested team's score from each line to store in instances of Match,
and uses the two previous functions ('get_first_number' and 'get_last_number'), depending on the location of the requested team.
Then matches 'first_team' with either 'get_first_number' if 'first_team' (or n) is equal to team_name argument,
or with 'get_last_number' for any result other than n == team_name (even though the only other possible result would be n != team_name).
*/
// Custome Error doesn't work. Troubleshoot. May not need custom error here? Error handled in search function?
pub fn get_team_score(line: &str, team_name: &str) -> Result<u8, Errors> {
    let first_team: &str = 
    line.split_whitespace()
    .next()
    .ok_or_else(|| Errors::TeamNameNotFound)?;
    // Change to Ok and Err?

    /* n is 'first_team' */
    match first_team {
        n if n == team_name => get_first_number(line),
        _ => get_last_number(line),
    }
}

/* Same concept as 'get_team_score' above ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ */
// Custome Error doesn't work. Troubleshoot.
pub fn get_opp_score(line: &str, team_name: &str) -> Result<u8, Errors> {
    let last_team: &str = 
    line.split_whitespace()
    .next()
    .ok_or_else(|| Errors::OpponentNotFound)?;
    // Change to Ok and Err?

    /* n is last_team */
    match last_team {
        n if n == team_name => get_last_number(line),
        _ => get_first_number(line),
    }
}

/*
This will get the first number of each line, by first splitting the line into an iterator of words (.split_whitespace()).
Then finds the first word that isn't equal to 'team_name', and that word isn't parsable as a u8 (an integer) (.find())
Then if there is no matching word in .find(), an empty string is returned (ERROR) (.unwrap_or())
Then will convert the resulting &str into a String (.to_string())
*/
// Custome Error doesn't work. Troubleshoot
pub fn get_opp_team(line: &str, team_name: &str) -> Result<String, Errors> {
    // .find(|word| word.to_lowercase() != team_name.to_lowercase() && word.parse::<u8>().is_err()) /* Use with 'search_case_insensitive' */
    line.split_whitespace()
    .find(|word: &&str| word != &team_name && word.parse::<u8>().is_err())
    .map(|s: &str| s.to_string())
    .ok_or_else(|| Errors::OpponentNotFound)
    // Change to Ok and Err?
}

/* MatchResult will determine the result of each match of the team in the 'team_name' arg */
// #[derive(Clone)] /* For 'set_record()' */
pub enum MatchResult {
    Win,
    Loss,
    Tie,
}

/* Formats the line of each MatchResult instance */
impl fmt::Display for MatchResult {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let i: &'static str = match self {
            MatchResult::Win => "Win",
            MatchResult::Loss => "Loss",
            MatchResult::Tie => "Tie",
        };

        write!(f,"{}",i)
    }
}

/* This will get the result of a match for the requested team. */
// (Can this have any improvements to error handling?)
pub fn get_result(team_score: u8, opp_score: u8 ) -> MatchResult {
    /* n is team_score */
    match team_score {
        n if n > opp_score => MatchResult::Win,
        n if n < opp_score => MatchResult::Loss,
        _ => MatchResult::Tie,
    }
}


// Creates a vector to store lines from the text file that match the team_name
pub fn search(team_name: &str, contents: &str) -> Result<Vec<Match>, Errors> {
    let found: Vec<Match> = contents.lines()
    .filter(|line: &&str| line.contains(team_name))
    .filter_map(|line: &str| Match::get_match(line, team_name.to_string().into_boxed_str()).ok())
    .collect();

    match found.is_empty() {
        false => Ok(found),
        true => Err(Errors::TeamNameNotFound),
    }
}

// Fix: Output isn't correct when team_name is lowercase (e.g. 'hartwick')
/* pub fn search_case_insensitive(team_name: &str, contents: &str) -> Vec<Match> {
    let team_name_lower: String = team_name.to_lowercase();

    contents.lines()
    .filter(|line: &&str| line.to_lowercase().contains(&team_name_lower))
    .map(|line: &str| Match::get_match(line, team_name.to_string().into_boxed_str()))
    .collect()
} */

// This function will use the search function to get a vector of lines that match the team_name and then output the matches
pub fn run(config: &Config) -> Result<Vec<Match>, Errors> {
    let contents = match fs::read_to_string(&config.file_path) {
        Ok(correct) => correct,
        Err(_) => return Err(Errors::FileReadError)
    };
    search(&config.team_name, &contents)
}