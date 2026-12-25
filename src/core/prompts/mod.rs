//! Prompts the user copies into an AI chat. They hold questions, never answers.

pub const MAX_EXISTING_QUESTIONS: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audience {
    Family,
    Adult,
}

impl Audience {
    fn label(self) -> &'static str {
        match self {
            Self::Family => "családi",
            Self::Adult => "felnőtt",
        }
    }
}

pub struct KnownQuestion {
    pub question: String,
    pub shares_tag: bool,
}

pub struct NewQuestions<'a> {
    pub count: u32,
    pub tags: &'a [String],
    pub audience: Audience,
    pub existing: &'a [String],
}

impl NewQuestions<'_> {
    pub fn prompt(&self, template: &str) -> String {
        let tags = if self.tags.is_empty() {
            "bármi".to_owned()
        } else {
            self.tags.join(", ")
        };
        let existing = if self.existing.is_empty() {
            "(még nincs egy sem)".to_owned()
        } else {
            let lines: Vec<_> = self.existing.iter().map(|question| format!("- {question}")).collect();

            lines.join("\n")
        };

        fill(
            template,
            &[
                ("count", &self.count.to_string()),
                ("tags", &tags),
                ("audience", self.audience.label()),
                ("existing_questions", &existing),
            ],
        )
    }
}

/// Expects the newest question first. Questions sharing a chosen tag come before all others, because they are the
/// likeliest to be repeated. Each one is put on a single line.
pub fn choose_existing(known: Vec<KnownQuestion>) -> Vec<String> {
    let (related, others): (Vec<_>, Vec<_>) = known.into_iter().partition(|known| known.shares_tag);

    related
        .into_iter()
        .chain(others)
        .take(MAX_EXISTING_QUESTIONS)
        .map(|known| known.question.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect()
}

/// Goes through the template once, so that braces inside a question are never taken for a placeholder.
fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut filled = String::with_capacity(template.len());
    let mut rest = template;

    while let Some(start) = rest.find('{') {
        filled.push_str(&rest[..start]);
        rest = &rest[start..];

        let value = values.iter().find_map(|(name, value)| {
            let after = rest[1..].strip_prefix(name)?.strip_prefix('}')?;

            Some((*value, after))
        });

        match value {
            Some((value, after)) => {
                filled.push_str(value);
                rest = after;
            }
            None => {
                filled.push('{');
                rest = &rest[1..];
            }
        }
    }

    filled.push_str(rest);

    filled
}
