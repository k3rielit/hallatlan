use std::collections::HashSet;

use laravel::db;

use crate::actions::cards;
use crate::core::csv_io::{self, Action, ImportPlan, ParsedRow};
use crate::models::Card;

pub enum Outcome {
    Committed {
        created: usize,
        updated: usize,
    },
    /// Cards changed after the preview, so nothing was written.
    PlanChanged,
}

pub async fn plan(rows: Vec<ParsedRow>) -> laravel::Result<ImportPlan> {
    Ok(csv_io::plan(&cards::known().await?, rows))
}

/// Plans again inside the transaction, and writes only if the result is what the user approved.
pub async fn commit(rows: Vec<ParsedRow>, fingerprint: &str, accepted: &HashSet<usize>) -> laravel::Result<Outcome> {
    db::transaction(async move |_| {
        let plan = plan(rows).await?;

        if plan.fingerprint() != fingerprint {
            return Ok(Outcome::PlanChanged);
        }

        let mut created = 0;
        let mut updated = 0;

        for row in plan.rows {
            match row.action {
                Action::Create(card) => {
                    cards::create(card).await?;
                    created += 1;
                }
                Action::Ask(card, _) if accepted.contains(&row.number) => {
                    cards::create(card).await?;
                    created += 1;
                }
                Action::Update(id, changes) => {
                    cards::update(Card::find_or_fail(id).await?, changes).await?;
                    updated += 1;
                }
                Action::Ask(..) | Action::Skip | Action::Unchanged | Action::Reject(_) => {}
            }
        }

        Ok(Outcome::Committed { created, updated })
    })
    .await
}
