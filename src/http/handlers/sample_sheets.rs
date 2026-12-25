use laravel::http::Download;
use laravel::prelude::*;

use crate::actions::designs;
use crate::actions::printing::{self, PrintSides};
use crate::models::{Design, PrinterProfile};

#[laravel::query]
pub struct SampleOptions {
    design: Option<i64>,
}

pub async fn show(
    printer: PrinterProfile,
    Params((_, sides)): Params<(i64, PrintSides)>,
    Query(options): Query<SampleOptions>,
) -> laravel::Result<Download> {
    let design = match options.design {
        Some(id) => Design::find_or_fail(id).await?,
        None => designs::preferred().await?,
    };
    let pdf = printing::sample_pdf(&printer, designs::renderable(&design).await?, sides).await?;

    Ok(Download::new(sides.file_name("mintalap"), pdf))
}
