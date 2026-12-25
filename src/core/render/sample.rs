use super::PrintCard;
use crate::core::cards::{MAX_ANSWER_CHARS, MAX_QUESTION_CHARS};

const PANGRAM: &str = "árvíztűrő tükörfúrógép";
const FILLER: &str = "Ez a mintaszöveg olyan hosszú, amennyit egy kártya legfeljebb elbír. ";

/// Fake cards that show the extremes a real card may reach. The numbers make a mismatched back obvious.
/// `shortening` divides the longest texts, for cards too small to hold them.
pub fn sample_cards(count: usize, shortening: usize) -> Vec<PrintCard> {
    (1..=count)
        .map(|number| {
            let (question, answer) = match number % 3 {
                1 => ("Mi ez?".to_owned(), "Ez.".to_owned()),
                2 => (
                    filler(MAX_QUESTION_CHARS / shortening),
                    filler(MAX_ANSWER_CHARS / shortening),
                ),
                _ => (format!("Mire jó az {PANGRAM}?"), PANGRAM.to_uppercase()),
            };

            PrintCard {
                question,
                answer,
                label: Some(number.to_string()),
            }
        })
        .collect()
}

fn filler(length: usize) -> String {
    let text: String = FILLER.chars().cycle().take(length - 1).collect();

    format!("{}.", text.trim_end_matches([' ', '.', ',']))
}

pub fn preview_text(is_front: bool, long: bool) -> String {
    match (is_front, long) {
        (true, false) => format!("Mire jó az {PANGRAM}?"),
        (false, false) => "Árvíztűrő tükör fúrására".into(),
        (true, true) => filler(MAX_QUESTION_CHARS),
        (false, true) => filler(MAX_ANSWER_CHARS),
    }
}
