use laravel::inertia;
use laravel::prelude::*;
use laravel::str::Ulid;

use crate::actions::imports::{Outcome, commit};
use crate::http::handlers::{cards, imports};

#[laravel::input]
#[validate(anyone)]
pub struct CommitImport {
    fingerprint: String,
    #[serde(default)]
    accepted: Vec<usize>,
}

pub async fn store(Params(import): Params<Ulid>, Valid(input): Valid<CommitImport>) -> laravel::Result<Redirect> {
    let rows = imports::read(import).await?;
    let accepted = input.accepted.into_iter().collect();

    match commit(rows, &input.fingerprint, &accepted).await? {
        Outcome::Committed { created, updated } => {
            imports::delete(import).await?;
            inertia::flash(
                "message",
                format!("Importálva: {created} új, {updated} módosított kártya."),
            )?;

            Ok(redirect!(cards::index))
        }
        Outcome::PlanChanged => {
            inertia::flash(
                "message",
                "A kártyák az előnézet óta megváltoztak. Nézd át újra, mielőtt importálsz.",
            )?;

            Ok(redirect!(imports::show, import))
        }
    }
}
