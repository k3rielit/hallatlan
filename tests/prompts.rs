use app::actions;
use app::core::cards::{NewCard, Status};
use app::core::prompts::{Audience, KnownQuestion, MAX_EXISTING_QUESTIONS, NewQuestions, choose_existing};
use app::models::{Card, CardStatus};
use laravel::storage;
use laravel::testing::prelude::*;

const SECRET: &str = "XYZZY";

#[test]
fn braces_in_a_question_are_not_placeholders() {
    let existing = ["Mi az a {count}?".to_owned()];
    let prompt = NewQuestions {
        count: 5,
        tags: &["állatok".into(), "sport".into()],
        audience: Audience::Adult,
        existing: &existing,
    }
    .prompt("{count} db, {tags}, {audience}, {other}:\n{existing_questions}");

    assert_eq!(prompt, "5 db, állatok, sport, felnőtt, {other}:\n- Mi az a {count}?");
}

#[test]
fn related_questions_come_first_and_the_list_is_limited() {
    let known = (0..400).map(|number| KnownQuestion {
        question: format!("Kérdés\n {number}?"),
        shares_tag: number % 100 == 99,
    });
    let chosen = choose_existing(known.collect());

    assert_eq!(chosen.len(), MAX_EXISTING_QUESTIONS);
    assert_eq!(
        chosen[..5],
        ["Kérdés 99?", "Kérdés 199?", "Kérdés 299?", "Kérdés 399?", "Kérdés 0?"]
    );
}

#[laravel::test]
async fn the_new_question_prompt_lists_questions_without_answers(app: Application) -> laravel::Result<()> {
    add("Mi ez?", "állatok").await?;
    add("Hol van?", "földrajz").await?;

    let page = app
        .get("/prompts/new-questions?count=12&tags[]=Állatok&audience=adult")
        .await;

    page.assert_ok().assert_dont_see(SECRET);
    page.assert_inertia()
        .component("Prompts/NewQuestions")
        .equals("listed", 2)
        .equals("total", 2)
        .satisfies("prompt", |prompt: String| {
            prompt.starts_with("Írj 12 kérdés-válasz párt")
                && prompt.contains("Témák: Állatok\nKözönség: felnőtt")
                && prompt.contains("- Mi ez?\n- Hol van?")
        });

    // A bad value in the address falls back to the default.
    app.get("/prompts/new-questions?count=0")
        .await
        .assert_inertia()
        .equals("count", 20);

    Ok(())
}

#[laravel::test]
async fn a_checked_csv_updates_only_what_the_ai_filled_in(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    for number in 1..=3 {
        add(&format!("Kérdés {number}?"), "állatok").await?;
    }

    app.get("/prompts/fact-check")
        .await
        .assert_dont_see(SECRET)
        .assert_inertia()
        .equals("matching", 3);

    let export = app
        .get("/card-export?status=unchecked&limit=2")
        .await
        .text()
        .to_string();
    assert_eq!(export.matches(SECRET).count(), 2);

    let checked = export
        .replacen(";;unchecked;", ";https://example.com/a;verified;Igaz", 1)
        .replacen(";;unchecked;", ";https://example.com/b;rejected;Téves", 1);
    let created = app.post("/imports").json(json!({ "text": checked })).await;
    let location = created.assert_redirect().header("location").unwrap().to_owned();
    let preview = app.get(&location).await;
    preview
        .assert_inertia()
        .has_count("rows", 2)
        .equals("rows.0.kind", "update");
    let fingerprint = actions::imports::plan(app::core::csv_io::parse(checked.as_bytes())?)
        .await?
        .fingerprint();

    app.post(format!("{location}/commit"))
        .json(json!({ "fingerprint": fingerprint, "accepted": [] }))
        .await
        .assert_redirect_to("/cards");

    let cards = Card::query().order_by(Card::id).get().await?;
    let statuses: Vec<_> = cards.iter().map(|card| card.status).collect();
    assert_eq!(
        statuses,
        [CardStatus::Verified, CardStatus::Rejected, CardStatus::Unchecked]
    );
    assert_eq!(cards[0].note.as_deref(), Some("Igaz"));
    assert!(cards.iter().all(|card| card.answer.starts_with(SECRET)));

    Ok(())
}

#[laravel::test]
async fn selected_cards_can_be_exported(app: Application) -> laravel::Result<()> {
    let first = add("Mi ez?", "állatok").await?;
    add("Hol van?", "földrajz").await?;

    let export = app
        .get(format!("/card-export?cards[]={}", first.public_id))
        .await
        .text()
        .to_string();

    assert!(export.contains("Mi ez?") && !export.contains("Hol van?"));

    Ok(())
}

async fn add(question: &str, tag: &str) -> laravel::Result<Card> {
    actions::cards::create(NewCard {
        question: question.into(),
        answer: format!("{SECRET} {question}"),
        tags: vec![tag.into()],
        source_url: None,
        status: Status::Unchecked,
        note: None,
    })
    .await
}
