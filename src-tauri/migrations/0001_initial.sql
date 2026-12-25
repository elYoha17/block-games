CREATE TABLE high_scores (
    game_id TEXT NOT NULL CHECK (length(trim(game_id)) > 0),
    difficulty TEXT NOT NULL
        CHECK (difficulty IN ('easy', 'normal', 'hard')),
    score INTEGER NOT NULL
        CHECK (typeof(score) = 'integer' AND score BETWEEN 0 AND 4294967295),
    PRIMARY KEY (game_id, difficulty)
);
