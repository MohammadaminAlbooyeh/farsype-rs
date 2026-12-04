use rand::seq::SliceRandom;
use rand::thread_rng;

const COMMON_WORDS: &str = include_str!("fa_common_words.txt");
const POETRY: &str = include_str!("fa_poetry.txt");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorpusKind {
    Common,
    Poetry,
}

impl CorpusKind {
    pub fn parse(s: &str) -> Self {
        match s {
            "poetry" => CorpusKind::Poetry,
            _ => CorpusKind::Common,
        }
    }
}

/// Builds the target text for a test: a random sample of `word_count`
/// words for `Common`, or the raw excerpt text for `Poetry`.
pub fn load(kind: CorpusKind, word_count: usize) -> String {
    match kind {
        CorpusKind::Common => {
            let mut words: Vec<&str> = COMMON_WORDS.split_whitespace().collect();
            let mut rng = thread_rng();
            words.shuffle(&mut rng);
            words
                .into_iter()
                .take(word_count.max(1))
                .collect::<Vec<_>>()
                .join(" ")
        }
        CorpusKind::Poetry => POETRY.trim().to_string(),
    }
}
