use laravel::http::Download;
use laravel::prelude::*;
use laravel::storage;

use crate::actions::print_runs;
use crate::actions::printing::PrintSides;
use crate::models::PrintRun;

/// Always a download, because the backs show the answers.
pub async fn show(run: PrintRun, Params((_, sides)): Params<(i64, PrintSides)>) -> laravel::Result<Download> {
    let path = print_runs::path(run.id, sides);

    if storage::missing(&path).await? {
        laravel::abort!(404);
    }

    Ok(Download::new(
        sides.file_name(&format!("kartyak-{}", run.id)),
        storage::get(&path).await?,
    ))
}
