mod normalise;

use std::collections::HashSet;

pub use normalise::{answer_key, fold_accents, question_key, tag_key};

pub const TAG_SEPARATOR: char = '|';

pub const MAX_QUESTION_CHARS: usize = 500;
pub const MAX_ANSWER_CHARS: usize = 300;
const MAX_NOTE_CHARS: usize = 2_000;
const MAX_SOURCE_URL_CHARS: usize = 2_000;
const MAX_TAG_CHARS: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Status {
    Unchecked,
    Verified,
    Doubtful,
    Rejected,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unchecked => "unchecked",
            Self::Verified => "verified",
            Self::Doubtful => "doubtful",
            Self::Rejected => "rejected",
        }
    }

    pub fn parse(text: &str) -> Result<Self, FieldError> {
        match text.trim().to_lowercase().as_str() {
            "unchecked" => Ok(Self::Unchecked),
            "verified" => Ok(Self::Verified),
            "doubtful" => Ok(Self::Doubtful),
            "rejected" => Ok(Self::Rejected),
            _ => Err(FieldError::InvalidStatus),
        }
    }

    /// A check only holds for the text that was checked, so new text needs a new check.
    pub fn after_edit(self, text_changed: bool, supplied: Option<Self>) -> Self {
        match supplied {
            Some(status) => status,
            None if text_changed => Self::Unchecked,
            None => self,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NewCard {
    pub question: String,
    pub answer: String,
    pub tags: Vec<String>,
    pub source_url: Option<String>,
    pub status: Status,
    pub note: Option<String>,
}

/// `None` leaves a value unchanged, while `Some(None)` clears an optional one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct CardChanges {
    pub question: Option<String>,
    pub answer: Option<String>,
    pub tags: Option<Vec<String>>,
    pub source_url: Option<Option<String>>,
    pub status: Option<Status>,
    pub note: Option<Option<String>>,
}

impl CardChanges {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn text_changed(&self) -> bool {
        self.question.is_some() || self.answer.is_some()
    }
}

/// Messages never repeat the rejected value, because a shifted column could put an answer in any field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum FieldError {
    #[error("Hiányzik a kérdés.")]
    MissingQuestion,
    #[error("A kérdés legfeljebb {MAX_QUESTION_CHARS} karakter lehet.")]
    QuestionTooLong,
    #[error("A kérdésben nincs betű vagy szám.")]
    QuestionWithoutText,
    #[error("Hiányzik a válasz.")]
    MissingAnswer,
    #[error("A válasz legfeljebb {MAX_ANSWER_CHARS} karakter lehet.")]
    AnswerTooLong,
    #[error("A megjegyzés legfeljebb {MAX_NOTE_CHARS} karakter lehet.")]
    NoteTooLong,
    #[error("A forrás csak http:// vagy https:// kezdetű webcím lehet.")]
    InvalidSourceUrl,
    #[error("Ismeretlen állapot. Lehetséges értékek: unchecked, verified, doubtful, rejected.")]
    InvalidStatus,
    #[error("Egy címke legfeljebb {MAX_TAG_CHARS} karakter lehet, és nem tartalmazhat | jelet.")]
    InvalidTag,
}

pub fn clean_question(text: &str) -> Result<String, FieldError> {
    let question = clean(text).ok_or(FieldError::MissingQuestion)?;

    if question.chars().count() > MAX_QUESTION_CHARS {
        return Err(FieldError::QuestionTooLong);
    }

    if question_key(&question).is_empty() {
        return Err(FieldError::QuestionWithoutText);
    }

    Ok(question)
}

pub fn clean_answer(text: &str) -> Result<String, FieldError> {
    let answer = clean(text).ok_or(FieldError::MissingAnswer)?;

    if answer.chars().count() > MAX_ANSWER_CHARS {
        return Err(FieldError::AnswerTooLong);
    }

    Ok(answer)
}

pub fn clean_note(text: &str) -> Result<Option<String>, FieldError> {
    let note = clean(text);

    if note.as_ref().is_some_and(|note| note.chars().count() > MAX_NOTE_CHARS) {
        return Err(FieldError::NoteTooLong);
    }

    Ok(note)
}

pub fn clean_source_url(text: &str) -> Result<Option<String>, FieldError> {
    let Some(url) = clean(text) else {
        return Ok(None);
    };

    let lowercase = url.to_lowercase();
    let host = lowercase
        .strip_prefix("https://")
        .or_else(|| lowercase.strip_prefix("http://"));
    let is_valid = host.is_some_and(|host| !host.is_empty())
        && url.chars().count() <= MAX_SOURCE_URL_CHARS
        && !url.chars().any(char::is_whitespace);

    if is_valid {
        Ok(Some(url))
    } else {
        Err(FieldError::InvalidSourceUrl)
    }
}

/// Drops blank tags and repeated ones that differ only in case or spacing.
pub fn clean_tags<'a>(tags: impl IntoIterator<Item = &'a str>) -> Result<Vec<String>, FieldError> {
    let mut seen = HashSet::new();
    let mut cleaned = Vec::new();

    for tag in tags {
        let tag = tag.split_whitespace().collect::<Vec<_>>().join(" ");

        if tag.is_empty() {
            continue;
        }

        if tag.chars().count() > MAX_TAG_CHARS || tag.contains(TAG_SEPARATOR) {
            return Err(FieldError::InvalidTag);
        }

        if seen.insert(tag_key(&tag)) {
            cleaned.push(tag);
        }
    }

    Ok(cleaned)
}

fn clean(text: &str) -> Option<String> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let text = text.trim();

    (!text.is_empty()).then(|| text.to_owned())
}
