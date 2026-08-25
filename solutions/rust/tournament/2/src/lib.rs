use std::{collections::HashMap, fmt::Display, str::FromStr};

#[derive(Clone, Copy)]
enum MatchOutcome {
    Win,
    Draw,
    Loss,
}

impl FromStr for MatchOutcome {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "win" => Ok(Self::Win),
            "draw" => Ok(Self::Draw),
            "loss" => Ok(Self::Loss),
            _ => Err(()),
        }
    }
}

impl MatchOutcome {
    fn opposite(self) -> Self {
        match self {
            Self::Win => Self::Loss,
            Self::Draw => Self::Draw,
            Self::Loss => Self::Win,
        }
    }

    fn points(self) -> u32 {
        match self {
            Self::Win => 3,
            Self::Draw => 1,
            Self::Loss => 0,
        }
    }
}

struct Match<'a> {
    team1: &'a str,
    team2: &'a str,
    outcome: MatchOutcome,
}

impl<'a> Match<'a> {
    fn parse(s: &'a str) -> Option<Self> {
        let mut parts = s.split(";");
        let team1 = parts.next()?;
        let team2 = parts.next()?;
        let outcome = MatchOutcome::from_str(parts.next()?).ok()?;
        if team1.is_empty() || team2.is_empty() {
            return None;
        }
        Some(Self {
            team1,
            team2,
            outcome,
        })
    }
}

#[derive(Debug, Default)]
struct Score {
    played: u32,
    wins: u32,
    draws: u32,
    losses: u32,
    points: u32,
}

impl Score {
    fn update(&mut self, outcome: MatchOutcome) {
        self.played += 1;
        match outcome {
            MatchOutcome::Win => self.wins += 1,
            MatchOutcome::Draw => self.draws += 1,
            MatchOutcome::Loss => self.losses += 1,
        }
        self.points += outcome.points();
    }
}

#[derive(Debug, Default)]
struct ScoreBoard<'a>(HashMap<&'a str, Score>);

impl<'a> ScoreBoard<'a> {
    fn update(&mut self, m: Match<'a>) {
        self.0.entry(m.team1).or_default().update(m.outcome);
        self.0.entry(m.team2).or_default().update(m.outcome.opposite());
    }
}

const HEADER: &str = "Team                           | MP |  W |  D |  L |  P";

impl Display for ScoreBoard<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut entries: Vec<(&str, &Score)> =
            self.0.iter().map(|(name, score)| (*name, score)).collect();
        entries.sort_by(|(team1, score1), (team2, score2)| {
            score2
                .points
                .cmp(&score1.points)
                .then_with(|| team1.cmp(team2))
        });

        write!(f, "{HEADER}")?;
        for (team, score) in entries {
            write!(
                f,
                "\n{:<31}| {:>2} | {:>2} | {:>2} | {:>2} | {:>2}",
                team, score.played, score.wins, score.draws, score.losses, score.points
            )?;
        }

        Ok(())
    }
}

pub fn tally(match_results: &str) -> String {
    let mut scores = ScoreBoard::default();
    match_results
        .lines()
        .filter_map(Match::parse)
        .for_each(|m| scores.update(m));

    scores.to_string()
}