use results::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_team_name_missing() {
        let args = vec!["program_name".to_string()].into_iter();
        let err = Config::build(args).unwrap_err();

        assert_eq!(
            err,
            Errors::TeamNameNotFound
        );

        assert_eq!(format!("{}", err), "Couldn't find team named: Missing team name");
    }
    
    #[test]
    fn test_get_first_number_error() {
        let line = "No numbers here";

        let err = get_first_number(line).unwrap_err();

        assert_eq!(
            err,
             Errors::FirstScoreNumberNotFound
        );

        assert_eq!(
            format!("{}", err),
            format!("First number was not found in this match: {}", line)
        );
    }
}