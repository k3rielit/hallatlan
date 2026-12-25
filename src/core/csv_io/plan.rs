use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use super::parse::{Cells, ParsedRow};
use crate::core::cards::{
    CardChanges, FieldError, NewCard, Status, TAG_SEPARATOR, clean_answer, clean_note, clean_question,
    clean_source_url, clean_tags, tag_key,
};
use crate::core::dedupe::{CardIndex, PossibleDuplicate};

pub struct ExistingCard {
    pub id: i64,
    pub public_id: String,
    pub question: String,
    pub answer: String,
    pub tags: Vec<String>,
    pub source_url: Option<String>,
    pub status: Status,
    pub note: Option<String>,
}

#[derive(Debug, Hash)]
pub struct ImportPlan {
    pub rows: Vec<PlannedRow>,
}

impl ImportPlan {
    /// Identifies what the user approved, so that a commit can tell whether the plan has changed since.
    pub fn fingerprint(&self) -> String {
        let mut hasher = DefaultHasher::new();
        self.hash(&mut hasher);

        format!("{:016x}", hasher.finish())
    }
}

#[derive(Debug, Hash)]
pub struct PlannedRow {
    pub number: usize,
    pub question: Option<String>,
    pub action: Action,
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Create(NewCard),
    Skip,
    Ask(NewCard, Vec<PossibleDuplicate>),
    Update(i64, CardChanges),
    Unchanged,
    Reject(RowError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum RowError {
    #[error(transparent)]
    Field(#[from] FieldError),
    #[error("Több mező van a sorban, mint a fejlécben. Valószínűleg hiányzik egy idézőjel.")]
    TooManyFields,
    #[error("Nincs kártya ezzel az azonosítóval.")]
    UnknownId,
    #[error("Ez az azonosító már szerepelt egy korábbi sorban.")]
    RepeatedId,
    #[error("Az új kérdés már szerepel egy másik kártyán.")]
    QuestionTaken,
}

pub fn plan(existing: &[ExistingCard], rows: Vec<ParsedRow>) -> ImportPlan {
    let mut planner = Planner::new(existing);

    let rows = rows
        .into_iter()
        .map(|row| {
            let question = planner.shown_question(&row);
            let action = row
                .cells
                .and_then(|cells| planner.decide(&cells))
                .unwrap_or_else(Action::Reject);

            PlannedRow {
                number: row.number,
                question,
                action,
            }
        })
        .collect();

    ImportPlan { rows }
}

struct Planner<'a> {
    existing: &'a [ExistingCard],
    slots_by_id: HashMap<String, usize>,
    index: CardIndex,
    updated: HashSet<usize>,
}

impl<'a> Planner<'a> {
    fn new(existing: &'a [ExistingCard]) -> Self {
        let mut index = CardIndex::default();
        let slots_by_id = existing
            .iter()
            .map(|card| {
                (
                    card.public_id.to_uppercase(),
                    index.insert(&card.question, &card.answer),
                )
            })
            .collect();

        Self {
            existing,
            slots_by_id,
            index,
            updated: HashSet::new(),
        }
    }

    fn shown_question(&self, row: &ParsedRow) -> Option<String> {
        let cells = row.cells.as_ref().ok()?;

        match &cells.question {
            Some(question) => clean_question(question).ok(),
            None => self
                .find(cells.id.as_ref()?)
                .map(|slot| self.existing[slot].question.clone()),
        }
    }

    fn decide(&mut self, cells: &Cells) -> Result<Action, RowError> {
        match &cells.id {
            Some(id) => self.update(id, cells),
            None => self.create(cells),
        }
    }

    fn create(&mut self, cells: &Cells) -> Result<Action, RowError> {
        let card = NewCard {
            question: clean_question(cells.question.as_deref().unwrap_or_default())?,
            answer: clean_answer(cells.answer.as_deref().unwrap_or_default())?,
            tags: read_tags(cells)?.unwrap_or_default(),
            source_url: clean_source_url(cells.source_url.as_deref().unwrap_or_default())?,
            status: read_status(cells)?.unwrap_or(Status::Unchecked),
            note: clean_note(cells.note.as_deref().unwrap_or_default())?,
        };

        if self.index.find_exact(&card.question).is_some() {
            return Ok(Action::Skip);
        }

        let duplicates = self.index.possible_duplicates(&card.question, &card.answer, None);
        self.index.insert(&card.question, &card.answer);

        Ok(if duplicates.is_empty() {
            Action::Create(card)
        } else {
            Action::Ask(card, duplicates)
        })
    }

    fn update(&mut self, id: &str, cells: &Cells) -> Result<Action, RowError> {
        let slot = self.find(id).ok_or(RowError::UnknownId)?;

        if self.updated.contains(&slot) {
            return Err(RowError::RepeatedId);
        }

        let card = &self.existing[slot];
        let changes = changes(card, cells)?;

        if let Some(question) = &changes.question
            && self.index.find_exact(question).is_some_and(|owner| owner != slot)
        {
            return Err(RowError::QuestionTaken);
        }

        self.updated.insert(slot);

        if changes.is_empty() {
            return Ok(Action::Unchanged);
        }

        self.index.replace(
            slot,
            changes.question.as_deref().unwrap_or(&card.question),
            changes.answer.as_deref().unwrap_or(&card.answer),
        );

        Ok(Action::Update(card.id, changes))
    }

    fn find(&self, id: &str) -> Option<usize> {
        self.slots_by_id.get(&id.to_uppercase()).copied()
    }
}

fn changes(card: &ExistingCard, cells: &Cells) -> Result<CardChanges, RowError> {
    let question = cells.question.as_deref().map(clean_question).transpose()?;
    let answer = cells.answer.as_deref().map(clean_answer).transpose()?;
    let source_url = cells.source_url.as_deref().map(clean_source_url).transpose()?;
    let note = cells.note.as_deref().map(clean_note).transpose()?;

    let mut changes = CardChanges {
        question: question.filter(|question| *question != card.question),
        answer: answer.filter(|answer| *answer != card.answer),
        tags: read_tags(cells)?.filter(|tags| !same_tags(tags, &card.tags)),
        source_url: source_url.filter(|source_url| *source_url != card.source_url),
        status: None,
        note: note.filter(|note| *note != card.note),
    };

    let status = card.status.after_edit(changes.text_changed(), read_status(cells)?);
    changes.status = (status != card.status).then_some(status);

    Ok(changes)
}

fn read_status(cells: &Cells) -> Result<Option<Status>, FieldError> {
    cells.status.as_deref().map(Status::parse).transpose()
}

/// A cell holding only separators counts as empty.
fn read_tags(cells: &Cells) -> Result<Option<Vec<String>>, FieldError> {
    let tags = clean_tags(cells.tags.as_deref().unwrap_or_default().split(TAG_SEPARATOR))?;

    Ok((!tags.is_empty()).then_some(tags))
}

fn same_tags(left: &[String], right: &[String]) -> bool {
    let keys = |tags: &[String]| tags.iter().map(|tag| tag_key(tag)).collect::<HashSet<_>>();

    keys(left) == keys(right)
}
