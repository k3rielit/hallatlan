use std::collections::{HashMap, HashSet};

use crate::core::cards::{answer_key, fold_accents, question_key};

pub const SIMILARITY_THRESHOLD: f64 = 0.6;

const MAX_MATCHES: usize = 3;

type Trigram = [char; 3];

/// Another card that may ask about the same fact. It never carries an answer.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PossibleDuplicate {
    pub question: String,
    pub same_answer: bool,
}

impl PossibleDuplicate {
    pub fn message(&self) -> String {
        if self.same_answer {
            format!("azonos válasz ezen a kártyán: „{}”", self.question)
        } else {
            format!("hasonló kérdés: „{}”", self.question)
        }
    }
}

struct Entry {
    question: String,
    question_key: String,
    answer_key: String,
    trigrams: HashSet<Trigram>,
}

impl Entry {
    fn new(question: &str, answer: &str) -> Self {
        let question_key = question_key(question);

        Self {
            question: question.to_owned(),
            answer_key: answer_key(answer),
            trigrams: trigrams(&question_key),
            question_key,
        }
    }
}

/// Every known card, addressed by the slot in which it was inserted.
#[derive(Default)]
pub struct CardIndex {
    entries: Vec<Entry>,
    slots_by_question: HashMap<String, usize>,
    slots_by_trigram: HashMap<Trigram, Vec<usize>>,
}

impl CardIndex {
    pub fn insert(&mut self, question: &str, answer: &str) -> usize {
        let slot = self.entries.len();

        self.entries.push(Entry::new(question, answer));
        self.link(slot);

        slot
    }

    pub fn replace(&mut self, slot: usize, question: &str, answer: &str) {
        self.unlink(slot);
        self.entries[slot] = Entry::new(question, answer);
        self.link(slot);
    }

    pub fn find_exact(&self, question: &str) -> Option<usize> {
        self.slots_by_question.get(&question_key(question)).copied()
    }

    /// The closest possible duplicates first, leaving out the card in `except`.
    pub fn possible_duplicates(&self, question: &str, answer: &str, except: Option<usize>) -> Vec<PossibleDuplicate> {
        let candidate = Entry::new(question, answer);
        let shared = self.shared_trigrams(&candidate);

        let mut matches: Vec<(f64, PossibleDuplicate)> = self
            .entries
            .iter()
            .zip(shared)
            .enumerate()
            .filter(|(slot, _)| Some(*slot) != except)
            .filter_map(|(_, (entry, shared))| {
                let same_answer = !candidate.answer_key.is_empty() && candidate.answer_key == entry.answer_key;
                let similarity = jaccard(shared, candidate.trigrams.len(), entry.trigrams.len());

                (same_answer || similarity >= SIMILARITY_THRESHOLD).then(|| {
                    let question = entry.question.clone();

                    (similarity, PossibleDuplicate { question, same_answer })
                })
            })
            .collect();

        matches.sort_by(|(left, _), (right, _)| right.total_cmp(left));
        matches.truncate(MAX_MATCHES);

        matches.into_iter().map(|(_, duplicate)| duplicate).collect()
    }

    /// How many trigrams each entry shares with the candidate. Looking entries up by trigram keeps large
    /// imports fast, because most cards share almost none.
    fn shared_trigrams(&self, candidate: &Entry) -> Vec<usize> {
        let mut shared = vec![0; self.entries.len()];

        for slot in candidate
            .trigrams
            .iter()
            .filter_map(|trigram| self.slots_by_trigram.get(trigram))
            .flatten()
        {
            shared[*slot] += 1;
        }

        shared
    }

    fn link(&mut self, slot: usize) {
        let entry = &self.entries[slot];

        self.slots_by_question.insert(entry.question_key.clone(), slot);

        for trigram in &entry.trigrams {
            self.slots_by_trigram.entry(*trigram).or_default().push(slot);
        }
    }

    fn unlink(&mut self, slot: usize) {
        let entry = &self.entries[slot];

        self.slots_by_question.remove(&entry.question_key);

        for trigram in &entry.trigrams {
            if let Some(slots) = self.slots_by_trigram.get_mut(trigram) {
                slots.retain(|other| *other != slot);
            }
        }
    }
}

pub fn similarity(left: &str, right: &str) -> f64 {
    let left = trigrams(&question_key(left));
    let right = trigrams(&question_key(right));

    jaccard(left.intersection(&right).count(), left.len(), right.len())
}

/// Words are padded so that their beginnings weigh more than their endings, as in PostgreSQL's `pg_trgm`.
fn trigrams(question_key: &str) -> HashSet<Trigram> {
    fold_accents(question_key)
        .split_whitespace()
        .flat_map(|word| {
            let padded: Vec<char> = "  ".chars().chain(word.chars()).chain(" ".chars()).collect();

            padded
                .windows(3)
                .map(|window| [window[0], window[1], window[2]])
                .collect::<Vec<_>>()
        })
        .collect()
}

fn jaccard(shared: usize, left: usize, right: usize) -> f64 {
    if shared == 0 {
        return 0.0;
    }

    shared as f64 / (left + right - shared) as f64
}
