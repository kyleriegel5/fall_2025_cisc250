use results::*;
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_first_number() {
        let line = "Hartwick 3 0 Fischer";
        assert_eq!(get_first_number(line).unwrap(), 3);
    }

    #[test]
    fn test_get_last_number() {
        let line = "Hartwick 3 0 Fischer";
        assert_eq!(get_last_number(line).unwrap(), 0);
    }

    #[test]
    fn test_get_team_score_first() {
        let line = "Hartwick 3 0 Fischer";
        let team_name = "Hartwick";
        assert_eq!(get_team_score(line, team_name).unwrap(), 3);
    }

    #[test]
    fn test_get_team_score_last() {
        let line = "Fischer 0 3 Hartwick";
        let team_name = "Hartwick";
        assert_eq!(get_team_score(line, team_name).unwrap(), 3);
    }

    #[test]
    fn test_get_opp_score_first() {
        let line = "Fischer 0 3 Hartwick";
        let team_name = "Hartwick";
        assert_eq!(get_opp_score(line, team_name).unwrap(), 0);
    }

    #[test]
    fn test_get_opp_score_last() {
        let line = "Hartwick 3 0 Fischer";
        let team_name = "Hartwick";
        assert_eq!(get_opp_score(line, team_name).unwrap(), 0);
    }

    #[test]
    fn test_get_opp_team() {
        let line = "Hartwick 3 0 Fischer";
        let team_name = "Hartwick";
        assert_eq!(get_opp_team(line, team_name).unwrap(), "Fischer");
    }

    #[test]
    fn test_get_result_win() {
        assert_eq!(format!("{}", get_result(3, 0)), "Win");
    }

    #[test]
    fn test_get_result_loss() {
        assert_eq!(format!("{}", get_result(0, 3)), "Loss");
    }

    #[test]
    fn test_get_result_tie() {
        assert_eq!(format!("{}", get_result(3, 3)), "Tie");
    }

    /*#[test]
    fn test_set_record() {
        let matches = vec![
            Match {
                team: "Hartwick".into(),
                team_score: 3,
                opp_score: 0,
                opp_team: "Fisher".into(),
                team_result: MatchResult::Win,
            },
            Match {
                team: "Hartwick".into(),
                team_score: 2,
                opp_score: 2,
                opp_team: "Fisher".into(),
                team_result: MatchResult::Tie,
            },
            Match {
                team: "Hartwick".into(),
                team_score: 0,
                opp_score: 1,
                opp_team: "Fisher".into(),
                team_result: MatchResult::Loss,
            },
        ];
        let (wins, losses, ties) = set_record(matches);
        assert_eq!((wins, losses, ties), (1, 1, 1));
    }*/
}