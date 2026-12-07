pub fn cm_label(value: &str, unit_dmm: u32) -> Option<String> {
    if unit_dmm == 0 || value.is_empty() {
        return None;
    }
    let (neg, s) = if let Some(rest) = value.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = value.strip_prefix('+') {
        (false, rest)
    } else {
        (false, value)
    };
    let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
    if whole.is_empty()
        || !whole.bytes().all(|c| c.is_ascii_digit())
        || !frac.bytes().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let digits = format!("{whole}{frac}").parse::<i128>().ok()?;
    let denom = 100_i128.checked_mul(10_i128.checked_pow(frac.len() as u32)?)?;
    let scaled = digits.checked_mul(unit_dmm as i128)?.checked_mul(10)?;
    let tenths = scaled.checked_add(denom / 2)?.checked_div(denom)?;
    let sign = if neg && tenths != 0 { "-" } else { "" };
    if tenths % 10 == 0 {
        Some(format!("{sign}{} cm", tenths / 10))
    } else {
        Some(format!("{sign}{}.{} cm", tenths / 10, tenths % 10))
    }
}
