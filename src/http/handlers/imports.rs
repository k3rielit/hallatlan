use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage;
use laravel::str::{self, Ulid};
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions;
use crate::core::cards::CardChanges;
use crate::core::csv_io::{self, Action, ParsedRow, PlannedRow};
use crate::http::handlers::cards;

const DIRECTORY: &str = "imports";

#[laravel::input]
#[validate(anyone)]
pub struct NewImport {
    #[validate(
        extensions("csv", "txt").message("Csak .csv vagy .txt fájl tölthető fel."),
        max_kilobytes(5_120).message("A fájl legfeljebb 5 MB lehet."),
    )]
    file: Option<UploadedFile>,
    text: Option<String>,
}

#[derive(Serialize)]
struct PreviewRow {
    number: usize,
    question: Option<String>,
    kind: &'static str,
    details: Vec<String>,
}

impl From<&PlannedRow> for PreviewRow {
    fn from(row: &PlannedRow) -> Self {
        let (kind, details) = match &row.action {
            Action::Create(_) => ("create", Vec::new()),
            Action::Skip => ("skip", Vec::new()),
            Action::Ask(_, duplicates) => ("ask", duplicates.iter().map(|duplicate| duplicate.message()).collect()),
            Action::Update(_, changes) => ("update", describe(changes)),
            Action::Unchanged => ("unchanged", Vec::new()),
            Action::Reject(error) => ("error", vec![error.to_string()]),
        };

        Self {
            number: row.number,
            question: row.question.clone(),
            kind,
            details,
        }
    }
}

pub async fn create() -> Page {
    inertia::render("Imports/Create", ())
}

/// The file stays on the server between the preview and the commit, because it contains answers.
pub async fn store(Valid(input): Valid<NewImport>) -> laravel::Result<Redirect> {
    let contents = match (&input.file, &input.text) {
        (Some(file), _) => file.bytes().await?.to_vec(),
        (None, Some(text)) => text.clone().into_bytes(),
        (None, None) => invalid!(source => "Válassz egy fájlt, vagy illeszd be a CSV szövegét."),
    };

    if let Err(error) = csv_io::parse(&contents) {
        invalid!(source => error.to_string());
    }

    // Only the newest preview is kept, so abandoned ones don't leave answers on the disk...
    storage::delete_directory(DIRECTORY).await?;

    let import = str::ulid();
    storage::put(&path(import), contents).await?;

    Ok(redirect!(show, import))
}

pub async fn show(Params(import): Params<Ulid>) -> laravel::Result<Page> {
    let plan = actions::imports::plan(read(import).await?).await?;
    let rows: Vec<PreviewRow> = plan.rows.iter().map(PreviewRow::from).collect();

    Ok(inertia::render(
        "Imports/Show",
        props! { import, rows, fingerprint => plan.fingerprint() },
    ))
}

pub async fn destroy(Params(import): Params<Ulid>) -> laravel::Result<Redirect> {
    delete(import).await?;

    Ok(redirect!(cards::index))
}

pub(super) async fn read(import: Ulid) -> laravel::Result<Vec<ParsedRow>> {
    let path = path(import);

    if storage::missing(&path).await? {
        laravel::abort!(404);
    }

    Ok(csv_io::parse(&storage::get(&path).await?)?)
}

pub(super) async fn delete(import: Ulid) -> laravel::Result<()> {
    storage::delete(&path(import)).await
}

fn path(import: Ulid) -> String {
    format!("{DIRECTORY}/{import}.csv")
}

fn describe(changes: &CardChanges) -> Vec<String> {
    [
        (changes.question.is_some(), "a kérdés változik"),
        (changes.answer.is_some(), "a válasz is változik"),
        (changes.tags.is_some(), "a címkék változnak"),
        (changes.source_url.is_some(), "a forrás változik"),
        (changes.status.is_some(), "az állapot változik"),
        (changes.note.is_some(), "a megjegyzés változik"),
    ]
    .into_iter()
    .filter(|(changed, _)| *changed)
    .map(|(_, description)| description.to_owned())
    .collect()
}
