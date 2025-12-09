use results2::*;

#[cfg(test)]
mod tests {
    use super::*;

    // PURPOSE: Ensures program detects no team name arg and returns Err
    #[test]
    fn test_config_build_missing_team_name() {
        // Sims no team name arg
        let args: Vec<String> = vec!["program".to_string()];
        let result: Result<Config, Errors> = Config::build(&args);
        // Should return Err(Errors::TeamNameArgNotFound)
        assert!(matches!(result, Err(Errors::TeamNameArgNotFound)));
    }

    // PURPOSE: Ensures program detects no file path arg and returns Err
    #[test]
    fn test_config_build_missing_file_path() {
        // Sims no file path arg
        let args: Vec<String> = vec!["program".to_string(), "Elmira".to_string()];
        let result: Result<Config, Errors> = Config::build(&args);
        // Should return Err(Errors::FilePathArgNotFound)
        assert!(matches!(result, Err(Errors::FilePathArgNotFound)));
    }

    // PURPOSE: Ensures the error is handled when the query team isn't found
    #[test]
    fn test_search_no_results() {
        // Sims file contents without "Elmira"
        let contents: &str = "Nazareth 2 2 Fisher\n";
        // Should return Err(Errors::TeamNameNotFound)
        let result: Result<Vec<Match>, Errors> = search("Elmira", contents);
        assert!(matches!(result, Err(Errors::TeamNameNotFound)));
    }

    // PURPOSE: Ensures the file reading error is handled properly
    #[test]
    fn test_run_file_not_found() {
        // Tries to run with a nonexistent file
        let config: Config = Config {
            query: "Elmira".to_string(),
            file_path: "nonexistent.txt".to_string(),
        };
        // result should return Err(Errors::FileReadError)
        let result: Result<MatchStats, Errors> = run(&config);
        assert!(matches!(result, Err(Errors::FileReadError)));
    }
}