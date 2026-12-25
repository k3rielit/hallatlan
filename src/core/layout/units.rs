const MICROMETRES_PER_MILLIMETRE: i64 = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("Írj be egy számot milliméterben, legfeljebb három tizedesjeggyel, például 0,5.")]
pub struct UnitError;

/// Reads millimetres with a decimal comma or point without passing through a floating-point number.
pub fn parse_mm(text: &str) -> Result<i64, UnitError> {
    let text = text.trim();
    let (sign, digits) = match text.strip_prefix(['-', '−']) {
        Some(digits) => (-1, digits),
        None => (1, text.strip_prefix('+').unwrap_or(text)),
    };
    let (whole, fraction) = digits.split_once([',', '.']).unwrap_or((digits, "0"));

    let is_number = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());

    if !is_number(whole) || !is_number(fraction) || whole.len() > 5 || fraction.len() > 3 {
        return Err(UnitError);
    }

    let whole: i64 = whole.parse().map_err(|_| UnitError)?;
    let fraction: i64 = format!("{fraction:0<3}").parse().map_err(|_| UnitError)?;

    Ok(sign * (whole * MICROMETRES_PER_MILLIMETRE + fraction))
}

pub fn format_mm(micrometres: i64) -> String {
    let sign = if micrometres < 0 { "-" } else { "" };
    let whole = micrometres.abs() / MICROMETRES_PER_MILLIMETRE;
    let fraction = format!("{:03}", micrometres.abs() % MICROMETRES_PER_MILLIMETRE);

    match fraction.trim_end_matches('0') {
        "" => format!("{sign}{whole}"),
        fraction => format!("{sign}{whole},{fraction}"),
    }
}
