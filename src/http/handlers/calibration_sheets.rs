use laravel::http::Download;
use laravel::prelude::*;

use crate::actions::printing::{self, PrintSides};
use crate::models::PrinterProfile;

pub async fn show(printer: PrinterProfile, Params((_, sides)): Params<(i64, PrintSides)>) -> laravel::Result<Download> {
    let pdf = printing::calibration_pdf(&printer, sides).await?;

    Ok(Download::new(sides.file_name("kalibracio"), pdf))
}
