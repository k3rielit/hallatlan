use laravel::http::Download;
use laravel::time::Dates;

use crate::actions;

/// A download, because the database holds every answer.
pub async fn show() -> laravel::Result<Download> {
    let archive = actions::backups::archive().await?;
    let name = laravel::now().format("hallatlan-mentes-%Y-%m-%d.zip");

    Ok(Download::new(name, archive))
}
