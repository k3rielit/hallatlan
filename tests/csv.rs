use app::core::cards::{CardChanges, FieldError, Status};
use app::core::csv_io::{self, Action, Cells, ExistingCard, ExportedCard, FileError, RowError};

const ID: &str = "01KDB0000000000000000000AA";
const OTHER_ID: &str = "01KDB0000000000000000000BB";

#[test]
fn both_separators_and_a_byte_order_mark_are_accepted() {
    for text in [
        "\u{feff}question;answer\nMi ez?;Alma\n",
        "answer,question\r\nAlma,Mi ez?\r\n",
        "\"Question\";\"Answer\"\n\"Mi ez?\"; \"Alma\"",
    ] {
        assert_eq!(cells(text), [card_cells("Mi ez?", "Alma")], "{text}");
    }
}

#[test]
fn quoted_cells_may_hold_separators_quotes_and_line_breaks() {
    let text = "question;answer\n\"Mi az, hogy \"\"a;b\"\"?\nÉs miért?\";Alma\nMi ez?;Körte";

    assert_eq!(
        cells(text),
        [
            card_cells("Mi az, hogy \"a;b\"?\nÉs miért?", "Alma"),
            card_cells("Mi ez?", "Körte"),
        ]
    );
}

#[test]
fn a_surrounding_code_fence_is_removed() {
    for text in [
        "```csv\nquestion;answer\nMi ez?;Alma\n```",
        "\n```\nquestion;answer\nMi ez?;Alma\n```\nRemélem, segítettem!",
    ] {
        assert_eq!(cells(text), [card_cells("Mi ez?", "Alma")], "{text}");
    }
}

#[test]
fn unreadable_files_are_refused() {
    let refused = |bytes: &[u8]| csv_io::parse(bytes).unwrap_err();

    assert_eq!(refused(b"question;answer\n\xE1;b"), FileError::NotUtf8);
    assert_eq!(refused(b" \n "), FileError::Empty);
    assert_eq!(refused(b"question;note\na;b"), FileError::MissingHeader);
    assert_eq!(
        refused(b"question;answer;answer\na;b;c"),
        FileError::RepeatedColumn("answer")
    );
    assert_eq!(refused(b"question;answer\n;\n"), FileError::NoRows);
}

#[test]
fn stray_quotes_are_refused_before_they_can_merge_cells() {
    for text in [
        "question;answer\nMi ez?;Alma\n\"Mi az \"x\"?\";\"Titok\"",
        "question;answer\nMi ez?;Alma\n\"Mi az?;Titok",
    ] {
        assert_eq!(
            csv_io::parse(text.as_bytes()).unwrap_err(),
            FileError::MalformedQuotes(3)
        );
    }
}

#[test]
fn an_unquoted_separator_rejects_the_row_without_showing_it() {
    let plan = plan(&[], "question;answer\nMi; ez?;Titok\nMi az?;Alma");

    assert_eq!(plan.rows[0].action, Action::Reject(RowError::TooManyFields));
    assert_eq!(plan.rows[0].question, None);
    assert!(matches!(plan.rows[1].action, Action::Create(_)));
}

#[test]
fn row_numbers_count_the_header_and_blank_cells() {
    let plan = plan(&[], "question;answer\n;\nMi ez?;");

    assert_eq!(plan.rows.len(), 1);
    assert_eq!(plan.rows[0].number, 3);
    assert_eq!(plan.rows[0].action, Action::Reject(FieldError::MissingAnswer.into()));
}

#[test]
fn invalid_cells_are_rejected() {
    let text = "question;answer;source_url;status;tags\n\
        ???;Alma;;;\n\
        Egy?;Alma;javascript:alert(1);;\n\
        Kettő?;Alma;;kész;\n";
    let errors: Vec<_> = plan(&[], text).rows.into_iter().map(|row| row.action).collect();

    assert_eq!(
        errors,
        [
            Action::Reject(FieldError::QuestionWithoutText.into()),
            Action::Reject(FieldError::InvalidSourceUrl.into()),
            Action::Reject(FieldError::InvalidStatus.into()),
        ]
    );
}

#[test]
fn exact_duplicates_are_skipped_in_the_database_and_in_the_file() {
    let plan = plan(
        &[existing()],
        "question;answer\nmi EZ;Barack\nHol van?;Itt\nHol van;Ott",
    );

    assert_eq!(plan.rows[0].action, Action::Skip);
    assert!(matches!(plan.rows[1].action, Action::Create(_)));
    assert_eq!(plan.rows[2].action, Action::Skip);
}

#[test]
fn a_matching_answer_asks_the_user() {
    let plan = plan(&[existing()], "question;answer\nMit evett Newton a fa alatt?;az alma");

    assert!(matches!(&plan.rows[0].action, Action::Ask(_, duplicates) if duplicates[0].same_answer));
}

#[test]
fn missing_columns_and_empty_cells_keep_their_values() {
    let plan = plan(&[existing()], &format!("id;answer;note;tags\n{ID};;;"));

    assert_eq!(plan.rows[0].action, Action::Unchanged);
    assert_eq!(plan.rows[0].question.as_deref(), Some("Mi ez?"));
}

#[test]
fn a_changed_text_resets_the_status_unless_the_row_supplies_one() {
    let reset = CardChanges {
        answer: Some("Körte".into()),
        status: Some(Status::Unchecked),
        ..CardChanges::default()
    };
    let supplied = CardChanges {
        answer: Some("Körte".into()),
        ..CardChanges::default()
    };

    assert_eq!(update(&format!("id;answer\n{ID};Körte")), reset);
    assert_eq!(update(&format!("id;answer;status\n{ID};Körte;verified")), supplied);
}

#[test]
fn ids_must_be_known_and_unique() {
    let plan = plan(&[existing()], &format!("id;note\n{OTHER_ID};a\n{ID};b\n{ID};c"));

    assert_eq!(plan.rows[0].action, Action::Reject(RowError::UnknownId));
    assert!(matches!(plan.rows[1].action, Action::Update(1, _)));
    assert_eq!(plan.rows[2].action, Action::Reject(RowError::RepeatedId));
}

#[test]
fn an_updated_question_may_not_collide_with_another_card() {
    let other = ExistingCard {
        id: 2,
        public_id: OTHER_ID.into(),
        question: "Hol van?".into(),
        ..existing()
    };
    let plan = plan(&[existing(), other], &format!("id;question\n{ID};HOL VAN"));

    assert_eq!(plan.rows[0].action, Action::Reject(RowError::QuestionTaken));
}

#[test]
fn an_export_reimports_without_changes() {
    let card = ExistingCard {
        question: "Mi az; hogy \"idézet\"?\nMásodik sor | vége".into(),
        answer: "=1+1, \"pontosan\"".into(),
        ..existing()
    };
    let csv = csv_io::export(&[ExportedCard {
        public_id: card.public_id.clone(),
        question: card.question.clone(),
        answer: card.answer.clone(),
        tags: card.tags.clone(),
        source_url: card.source_url.clone(),
        status: card.status,
        note: card.note.clone(),
    }])
    .unwrap();

    assert!(csv.starts_with(b"\xEF\xBB\xBFid;question;answer;tags;source_url;status;note\r\n"));

    let plan = csv_io::plan(&[card], csv_io::parse(&csv).unwrap());

    assert_eq!(plan.rows.len(), 1);
    assert_eq!(plan.rows[0].action, Action::Unchanged);
}

fn existing() -> ExistingCard {
    ExistingCard {
        id: 1,
        public_id: ID.into(),
        question: "Mi ez?".into(),
        answer: "Alma".into(),
        tags: vec!["étel".into(), "Kert; ház".into()],
        source_url: Some("https://example.com/a;b".into()),
        status: Status::Verified,
        note: Some("Két\nsor".into()),
    }
}

fn cells(text: &str) -> Vec<Cells> {
    csv_io::parse(text.as_bytes())
        .unwrap()
        .into_iter()
        .map(|row| row.cells.unwrap())
        .collect()
}

fn card_cells(question: &str, answer: &str) -> Cells {
    Cells {
        question: Some(question.into()),
        answer: Some(answer.into()),
        ..Cells::default()
    }
}

fn plan(existing: &[ExistingCard], text: &str) -> csv_io::ImportPlan {
    csv_io::plan(existing, csv_io::parse(text.as_bytes()).unwrap())
}

fn update(text: &str) -> CardChanges {
    match plan(&[existing()], text).rows.remove(0).action {
        Action::Update(1, changes) => changes,
        action => panic!("expected an update, got {action:?}"),
    }
}
