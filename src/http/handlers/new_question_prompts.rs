use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::actions::prompts::new_question_template;
use crate::core::cards::tag_key;
use crate::core::prompts::{Audience, KnownQuestion, NewQuestions, choose_existing};
use crate::http::handlers::cards::all_tags;
use crate::models::Card;

const DEFAULT_COUNT: u32 = 20;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
enum AudienceChoice {
    #[default]
    Family,
    Adult,
}

impl From<AudienceChoice> for Audience {
    fn from(choice: AudienceChoice) -> Self {
        match choice {
            AudienceChoice::Family => Self::Family,
            AudienceChoice::Adult => Self::Adult,
        }
    }
}

#[laravel::query]
pub struct NewQuestionOptions {
    #[validate(between(1, 100))]
    count: Option<u32>,
    #[serde(default)]
    #[validate(max_items(20), each(max_length(50)))]
    tags: Vec<String>,
    audience: Option<AudienceChoice>,
}

pub async fn show(Query(options): Query<NewQuestionOptions>) -> laravel::Result<Page> {
    let count = options.count.unwrap_or(DEFAULT_COUNT);
    let audience = options.audience.unwrap_or_default();
    let chosen_tags = options.tags;
    let keys: Vec<_> = chosen_tags.iter().map(|tag| tag_key(tag)).collect();

    let known: Vec<_> = Card::query()
        .with(Card::tags)
        .order_by(Card::id.desc())
        .get()
        .await?
        .into_iter()
        .map(|card| KnownQuestion {
            shares_tag: card.tags.iter().any(|tag| keys.contains(&tag.name_key)),
            question: card.question,
        })
        .collect();
    let total = known.len();
    let existing = choose_existing(known);
    let template = new_question_template().await;
    let prompt = NewQuestions {
        count,
        tags: &chosen_tags,
        audience: audience.into(),
        existing: &existing,
    }
    .prompt(&template);

    Ok(inertia::render(
        "Prompts/NewQuestions",
        props! {
            prompt,
            count,
            audience,
            chosen_tags,
            total,
            listed => existing.len(),
            tags => all_tags().await?,
        },
    ))
}
