use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameId {
    Snake,
    Tank,
    Blockfall,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Won,
    Lost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Waiting,
    Running,
    Paused,
    Finished(Outcome),
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Score(u32);

impl Score {
    pub const fn value(self) -> u32 {
        self.0
    }

    pub fn add(&mut self, points: u32) {
        self.0 = self.0.saturating_add(points);
    }
}

#[cfg(test)]
mod tests {
    use super::{Difficulty, GameId, Score};

    #[test]
    fn score_starts_at_zero_and_saturates() {
        let mut score = Score::default();
        assert_eq!(score.value(), 0);
        score.add(u32::MAX - 1);
        score.add(5);
        score.add(1);
        assert_eq!(score.value(), u32::MAX);
    }

    #[test]
    fn identifiers_use_stable_serialized_names() {
        assert_eq!(
            serde_json::to_string(&GameId::Blockfall).unwrap(),
            "\"blockfall\""
        );
        assert_eq!(
            serde_json::to_string(&Difficulty::Normal).unwrap(),
            "\"normal\""
        );
        assert!(serde_json::from_str::<Difficulty>("\"unknown\"").is_err());
    }
}
