use std::{collections::HashMap, fmt::Display};

enum MatchOutcome {
    Win,
    Draw,
    Loss,
}

impl MatchOutcome {
    fn from_str(s: &str) -> Option<Self> {
        match s {
            "win" => Some(MatchOutcome::Win),
            "draw" => Some(MatchOutcome::Draw),
            "loss" => Some(MatchOutcome::Loss),
            _ => None,
        }
    }

    fn opposite(&self) -> Self {
        match self {
            MatchOutcome::Win => MatchOutcome::Loss,
            MatchOutcome::Draw => MatchOutcome::Draw,
            MatchOutcome::Loss => MatchOutcome::Win,
        }
    }

    fn score(&self) -> u32 {
        match self {
            MatchOutcome::Win => 3,
            MatchOutcome::Draw => 1,
            MatchOutcome::Loss => 0,
        }
    }
}

struct Match<'a> {
    team1: &'a str,
    team2: &'a str,
    team1_outcome: MatchOutcome,
    team2_outcome: MatchOutcome,
}

impl<'a> Match<'a> {
    fn parse(s: &'a str) -> Self {
        let mut parts = s.split(";");
        let team1 = parts.next().expect("Missing team1");
        let team2 = parts.next().expect("Missing team2");
        let outcome = parts
            .next()
            .and_then(MatchOutcome::from_str)
            .expect("Missing or invali outcome");
        let team1_outcome = outcome;
        let team2_outcome = team1_outcome.opposite();

        Match {
            team1,
            team2,
            team1_outcome,
            team2_outcome,
        }
    }
}

#[derive(Debug, Default)]
struct Score {
    played: u32,
    wins: u32,
    draws: u32,
    losses: u32,
    score: u32,
}

impl Score {
    fn update(&mut self, outcome: MatchOutcome) {
        self.played += 1;
        match outcome {
            MatchOutcome::Win => {
                self.wins += 1;
            }
            MatchOutcome::Draw => {
                self.draws += 1;
            }
            MatchOutcome::Loss => {
                self.losses += 1;
            }
        }
        self.score += outcome.score();
    }
}

#[derive(Debug, Default)]
struct ScoreBoard<'a>(HashMap<&'a str, Score>);

impl<'a> ScoreBoard<'a> {
    fn update(&mut self, m: Match<'a>) {
        self.0.entry(m.team1).or_default().update(m.team1_outcome);
        self.0.entry(m.team2).or_default().update(m.team2_outcome);
    }
}

impl<'a> Display for ScoreBoard<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut entries: Vec<(&str, &Score)> =
            self.0.iter().map(|(name, score)| (*name, score)).collect();
        // sort by score DESC, team name ASC
        entries.sort_by(|(team1, score1), (team2, score2)| {
            if score1.score != score2.score {
                score1.score.cmp(&score2.score).reverse()
            } else {
                team1.cmp(team2)
            }
        });

        write!(f, "Team                           | MP |  W |  D |  L |  P")?;
        for (team, score) in entries {
            write!(
                f,
                "\n{:<31}| {:>2} | {:>2} | {:>2} | {:>2} | {:>2}",
                team, score.played, score.wins, score.draws, score.losses, score.score
            )?;
        }

        Ok(())
    }
}

pub fn tally(match_results: &str) -> String {
    let mut scores = ScoreBoard::default();
    match_results
        .lines()
        .map(Match::parse)
        .for_each(|m| scores.update(m));

    scores.to_string()
}
