use csv::{ReaderBuilder, StringRecord};

use super::COLUMNS;
use super::plan::RowError;

const CODE_FENCE: &str = "```";
const MAX_ROWS: usize = 5_000;

/// Messages never quote the file, because any part of it may be an answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FileError {
    #[error("A fájl nem UTF-8 kódolású. Excelben a „CSV UTF-8” formátumot válaszd.")]
    NotUtf8,
    #[error("A CSV üres.")]
    Empty,
    #[error("Hiányzik a fejléc. Legalább a question és az answer, vagy az id oszlop szükséges.")]
    MissingHeader,
    #[error("Ez az oszlop többször szerepel a fejlécben: {0}.")]
    RepeatedColumn(&'static str),
    #[error(
        "Hibásak az idézőjelek ebben a sorban: {0}. A mezőn belüli idézőjelet duplázd meg, vagy kérd újra a CSV-t az AI-tól."
    )]
    MalformedQuotes(usize),
    #[error("A fejléc után nincs egyetlen sor sem.")]
    NoRows,
    #[error("Egyszerre legfeljebb {MAX_ROWS} sor importálható.")]
    TooManyRows,
}

/// `number` counts the header as row 1, as a spreadsheet does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedRow {
    pub number: usize,
    pub cells: Result<Cells, RowError>,
}

/// A missing column and an empty cell both read as `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cells {
    pub id: Option<String>,
    pub question: Option<String>,
    pub answer: Option<String>,
    pub tags: Option<String>,
    pub source_url: Option<String>,
    pub status: Option<String>,
    pub note: Option<String>,
}

pub fn parse(bytes: &[u8]) -> Result<Vec<ParsedRow>, FileError> {
    let text = std::str::from_utf8(bytes).map_err(|_| FileError::NotUtf8)?;
    let text = strip_code_fence(text.trim_start_matches('\u{feff}').trim());

    if text.is_empty() {
        return Err(FileError::Empty);
    }

    let (delimiter, header) = detect_header(text)?;
    let text = tidy_quotes(text, delimiter)?;
    let mut rows = Vec::new();

    for (index, record) in records(&text, delimiter).skip(1).enumerate() {
        if record.iter().all(|cell| cell.trim().is_empty()) {
            continue;
        }

        if rows.len() == MAX_ROWS {
            return Err(FileError::TooManyRows);
        }

        rows.push(ParsedRow {
            number: index + 2,
            cells: header.read(&record),
        });
    }

    if rows.is_empty() {
        Err(FileError::NoRows)
    } else {
        Ok(rows)
    }
}

fn strip_code_fence(text: &str) -> &str {
    if !text.starts_with(CODE_FENCE) {
        return text;
    }

    let body = text.split_once('\n').map_or("", |(_, body)| body);

    match body.rfind("\n```") {
        Some(end) => body[..end].trim(),
        None => body.trim(),
    }
}

struct Header {
    positions: [Option<usize>; COLUMNS.len()],
    width: usize,
}

impl Header {
    fn read(&self, record: &StringRecord) -> Result<Cells, RowError> {
        // An unquoted separator shifts every later column, so nothing in the row can be trusted...
        if record.iter().skip(self.width).any(|cell| !cell.trim().is_empty()) {
            return Err(RowError::TooManyFields);
        }

        let [id, question, answer, tags, source_url, status, note] = self.positions.map(|position| {
            position
                .and_then(|position| record.get(position))
                .map(str::trim)
                .filter(|cell| !cell.is_empty())
                .map(str::to_owned)
        });

        Ok(Cells {
            id,
            question,
            answer,
            tags,
            source_url,
            status,
            note,
        })
    }

    fn recognised(&self) -> usize {
        self.positions.iter().flatten().count()
    }
}

fn detect_header(text: &str) -> Result<(u8, Header), FileError> {
    let semicolons = read_header(text, b';')?;
    let commas = read_header(text, b',')?;

    let (delimiter, header) = if commas.recognised() > semicolons.recognised() {
        (b',', commas)
    } else {
        (b';', semicolons)
    };

    let [id, question, answer, ..] = header.positions;

    if id.is_none() && (question.is_none() || answer.is_none()) {
        return Err(FileError::MissingHeader);
    }

    Ok((delimiter, header))
}

fn read_header(text: &str, delimiter: u8) -> Result<Header, FileError> {
    let first_line = text.lines().next().unwrap_or_default();
    let record = records(first_line, delimiter).next().unwrap_or_default();
    let mut positions = [None; COLUMNS.len()];

    for (position, name) in record.iter().enumerate() {
        let name = name.trim().trim_matches('"').to_lowercase();

        if let Some(column) = COLUMNS.iter().position(|column| *column == name)
            && positions[column].replace(position).is_some()
        {
            return Err(FileError::RepeatedColumn(COLUMNS[column]));
        }
    }

    Ok(Header {
        positions,
        width: record.len(),
    })
}

/// Records of a string can't fail to read: there is no I/O, the text is UTF-8 and rows may have any length.
fn records(text: &str, delimiter: u8) -> impl Iterator<Item = StringRecord> {
    ReaderBuilder::new()
        .delimiter(delimiter)
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes())
        .into_records()
        .map_while(Result::ok)
}

/// The `csv` crate accepts stray quotes and merges the cells around them, which could show an answer as part of
/// a question. This rejects them, and drops spaces before an opening quote.
fn tidy_quotes(text: &str, delimiter: u8) -> Result<String, FileError> {
    enum Position {
        FieldStart,
        Unquoted,
        Quoted,
        AfterQuoted,
    }

    let delimiter = char::from(delimiter);
    let mut tidy = String::with_capacity(text.len());
    let mut position = Position::FieldStart;
    let mut row = 1;
    let mut row_is_blank = true;
    let mut characters = text.chars().peekable();

    while let Some(character) = characters.next() {
        if matches!(position, Position::Quoted) {
            tidy.push(character);

            if character == '"' {
                if characters.next_if_eq(&'"').is_some() {
                    tidy.push('"');
                } else {
                    position = Position::AfterQuoted;
                }
            }

            continue;
        }

        match character {
            '\n' => {
                row += usize::from(!row_is_blank);
                row_is_blank = true;
                position = Position::FieldStart;
            }
            '\r' => {}
            _ if character == delimiter => {
                row_is_blank = false;
                position = Position::FieldStart;
            }
            ' ' | '\t' if !matches!(position, Position::Unquoted) => continue,
            '"' if matches!(position, Position::FieldStart) => {
                row_is_blank = false;
                position = Position::Quoted;
            }
            _ if matches!(position, Position::AfterQuoted) => return Err(FileError::MalformedQuotes(row)),
            _ => {
                row_is_blank = false;
                position = Position::Unquoted;
            }
        }

        tidy.push(character);
    }

    if matches!(position, Position::Quoted) {
        return Err(FileError::MalformedQuotes(row));
    }

    Ok(tidy)
}
