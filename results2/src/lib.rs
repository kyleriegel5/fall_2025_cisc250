use std::fs;
use std::fmt;

// UPDATE/COMMENT CHANGES
pub struct MatchStats {
    pub results: Vec<Match>,
    pub totals: String,
}

/* Still looking to improve: Unit tests for functions and errors, determine where some custom errors aren't needed/aren't being used */
#[derive(Debug)]
pub struct Config {
    pub query: String,
    pub file_path: String,
}

impl Config {
    // UPDATE/COMMENT CHANGES
    pub fn build(args: &[String]) -> Result<Config, Errors> {

        // UPDATE/COMMENT CHANGES
        let query: String = match args.get(1) {
            Some(arg) => arg.to_owned(),
            None => return Err(Errors::TeamNameArgNotFound),
        };

        /* Same concept as 'team_name' above ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ */
        let file_path: String = match args.get(2) {
            Some(arg) => arg.to_owned(),
            None => return Err(Errors::FilePathArgNotFound),
        };

        Ok(Config {
            query,
            file_path,
        })
    }
}

/* Match will be used to format each line that matches 'team_name' */
pub struct Match {
    pub team: Box<String>,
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

// UPDATE/COMMENT CHANGES
impl Match {
    pub fn get_match(line: &str, query: &str) -> Self {
        let line_vec: Vec<&str> = line.split_whitespace().collect();
        let team1: String = line_vec[0].to_string();
        let score1: u8 = line_vec[1].parse().unwrap();
        let score2: u8 = line_vec[2].parse().unwrap();
        let team2: String = line_vec[3].to_string();
        
        if query.to_lowercase() == team1.to_lowercase() {
            let team_result: MatchResult = get_result(score1, score2);
            Self {
                team: Box::new(team1),
                team_score: score1,
                opp_score: score2,
                opp_team: team2,
                team_result,
            }
        } else {
            let team_result: MatchResult = get_result(score2, score1);
            Self {
                team: Box::new(team2),
                team_score: score2,
                opp_score: score1,
                opp_team: team1,
                team_result,
            }
        }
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
            Errors::TeamNameArgNotFound => "Team name argument wasn't found",
            Errors::FilePathArgNotFound => "File path argument wasn't found",
            Errors::OpponentNotFound => "Opponent team was not found in a soccer match, but which soccer match?",
            Errors::TeamNameNotFound => "Couldn't find the given team name, but what team name?",
            Errors::FirstScoreNumberNotFound => "First number was not found in a soccer match, but which soccer match?",
            Errors::LastScoreNumberNotFound => "Last number was not found in a soccer match, but which soccer match?",
            Errors::FileReadError => "The file or file path doesn't exist, or user doesn't have permissions to access file or file path",
            Errors::NotEnoughArgs => "Not enough arguments were given",
        };

        write!(f,"{}",i)
    }
}

/* MatchResult will determine the result of each match of the team in the 'query' arg */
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
// UPDATE/COMMENT CHANGES
pub fn get_result(team_score: u8, opp_score: u8 ) -> MatchResult {
    /* n is team_score */
    match team_score {
        n if n > opp_score => MatchResult::Win,
        n if n < opp_score => MatchResult::Loss,
        _ => MatchResult::Tie,
    }
}


// Creates a vector to store lines from the text file that match the query
// UPDATE/COMMENT CHANGES
pub fn search(query: &str, contents: &str) -> Result<Vec<Match>, Errors> {
    let mut results: Vec<Match> = Vec::new();
    let lc_query: String = query.to_string();
    for line in contents.lines() {
        if line.to_lowercase().contains(&lc_query.to_lowercase()) {
            let result: Match = Match::get_match(line, query);
            results.push(result);
        }
    }

    match results.is_empty() {
        false => Ok(results),
        true => Err(Errors::TeamNameNotFound),
    }
}

// This function will use the search function to get a vector of lines that match the query and then output the matches
// UPDATE/COMMENT CHANGES
pub fn run(config: &Config) -> Result<MatchStats, Errors> {
    let contents: String = match fs::read_to_string(&config.file_path) {
        Ok(correct) => correct,
        Err(_) => return Err(Errors::FileReadError)
    };

    let results: Vec<Match> = match search(&config.query, &contents) {
        Ok(s) => s,
        Err(_) => return Err(Errors::TeamNameNotFound),
    };

    let mut wins: u8 = 0;
    let mut losses: u8 = 0;
    let mut ties: u8 = 0;

    for result in &results {
        match result.team_result {
            MatchResult::Win => wins += 1,
            MatchResult::Loss => losses += 1,
            MatchResult::Tie => ties += 1,
        }
    }
    let totals: String = format!(
        "Conference record for {}: {}-{}-{}",
        config.query, wins, losses, ties
    );
    Ok(MatchStats { results, totals })
}