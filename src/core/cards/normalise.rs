use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;
use unicode_properties::{GeneralCategoryGroup, UnicodeGeneralCategory};

const LEADING_ARTICLES: [&str; 3] = ["a", "az", "egy"];

/// Accents stay, because `kor`, `kór` and `kör` are different Hungarian words.
pub fn question_key(question: &str) -> String {
    let without_punctuation: String = lowercase(question)
        .chars()
        .filter(|character| character.general_category_group() != GeneralCategoryGroup::Punctuation)
        .collect();

    collapse_whitespace(&without_punctuation)
}

pub fn answer_key(answer: &str) -> String {
    let key = question_key(answer);

    match key.split_once(' ') {
        Some((article, rest)) if LEADING_ARTICLES.contains(&article) => rest.to_owned(),
        _ => key,
    }
}

/// Punctuation stays, so that tags such as `C` and `C++` remain distinct.
pub fn tag_key(tag: &str) -> String {
    collapse_whitespace(&lowercase(tag))
}

pub fn fold_accents(text: &str) -> String {
    text.nfd().filter(|character| !is_combining_mark(*character)).collect()
}

fn lowercase(text: &str) -> String {
    text.nfkc().collect::<String>().to_lowercase().nfkc().collect()
}

fn collapse_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
