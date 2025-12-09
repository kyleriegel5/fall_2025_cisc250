use results2::*;

#[cfg(test)]
mod tests {
    use super::*;

    // PURPOSE: Ensures arg parsing worked with valid input
    #[test]
    fn test_config_build_success() {
        // Sims correct num of args
        let args: Vec<String> = vec![
            "program".to_string(),
            "Elmira".to_string(),
            "matches.txt".to_string(),
        ];
        // Should return a Config of (query = "Elmira") and (file_path = "matches.txt")
        let config: Config = Config::build(&args).unwrap();
        assert_eq!(config.query, "Elmira");
        assert_eq!(config.file_path, "matches.txt");
    }

    // PURPOSE: Ensures all possible outcomes of a game are consistenly correct
    #[test]
    fn test_get_result_win_loss_tie() {
        assert!(matches!(get_result(3, 1), MatchResult::Win));
        assert!(matches!(get_result(1, 2), MatchResult::Loss));
        assert!(matches!(get_result(2, 2), MatchResult::Tie));
    }

    // PURPOSE: Ensures correct parsing and the query team is FIRST in the line
    #[test]
    fn test_match_get_match_as_team1() {
        let line: &str = "Elmira 2 1 Alfred";
        // Get an instance of Match
        let m: Match = Match::get_match(line, "Elmira");
        // Dereference team: &str to return to expected team: Box<String> according to Match struct
        assert_eq!(*m.team, "Elmira");
        assert_eq!(m.team_score, 2);
        assert_eq!(m.opp_score, 1);
        assert_eq!(m.opp_team, "Alfred");
        // Match team_result to a win, meaning query team is first in the line
        assert!(matches!(m.team_result, MatchResult::Win));
    }

    /* ^^^^^^^^^^^^^^^^^^ Same Concept ^^^^^^^^^^^^^^^^^^^^^^^^ */
    #[test]
    fn test_match_get_match_as_team2() {
        let line = "Elmira 1 3 Alfred";
        let m = Match::get_match(line, "Alfred");
        assert_eq!(*m.team, "Alfred");
        assert_eq!(m.team_score, 3);
        assert_eq!(m.opp_score, 1);
        assert_eq!(m.opp_team, "Elmira");
        assert!(matches!(m.team_result, MatchResult::Win));
    }

    // PURPOSE: Ensures search finds all relevant lines and returns them properly
    #[test]
    fn test_search_found_results() {
        // Sims file contents with lines containging "Elmira" twice
        let contents: &str = "Elmira 2 1 Alfred\nSage 1 2 Elmira\n";
        // Results should contain two 'items' of a Vec of Matches
        let results: Vec<Match> = search("Elmira", contents).unwrap();
        assert_eq!(results.len(), 2);
    }
}
