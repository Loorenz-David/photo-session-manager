//! PM1–PM4 (corrections master plan §5, changelog A35 (5)): how a stored text names a photo. Every
//! mention of a photo in a text research or the writer stores is the token `[[photo:<id>]]`; the
//! models are given the photos' PN1 labels and asked to write `[photo <label>]`, which
//! [`map_mentions`] turns into the token when the unit commits. The UI shows a token as a chip with
//! the photo's current number (PM5); nothing stored names a photo by a position, a call index or a
//! bare id.

/// PM2: the sentence every stage that lists photos (and Decide and the writer) adds to its
/// instructions.
pub const MENTION_RULE: &str =
    "Refer to a photo only as [photo <label>], with the label given in `photos`.";

/// What a bracketed label that is not in the call's table becomes (PM3).
const UNKNOWN: &str = "a photo";

/// PM1: the stored form of a mention of `photo_id`.
pub fn token(photo_id: i64) -> String {
    format!("[[photo:{photo_id}]]")
}

/// The label of a `[photo <label>]` mention starting at `text[at..]` (which starts with `[`), and
/// the length of the whole mention: the word `photo` in any case, exactly one space, one or more
/// ASCII letters or digits, `]`.
fn mention_at(text: &str, at: usize) -> Option<(&str, usize)> {
    let rest = &text[at..];
    let word = rest.get(1..6)?;
    if !word.eq_ignore_ascii_case("photo") || rest.as_bytes().get(6) != Some(&b' ') {
        return None;
    }
    let label_len = rest[7..]
        .bytes()
        .take_while(u8::is_ascii_alphanumeric)
        .count();
    if label_len == 0 || rest.as_bytes().get(7 + label_len) != Some(&b']') {
        return None;
    }
    Some((&rest[7..7 + label_len], 7 + label_len + 1))
}

/// PM3: each `[photo <label>]` of `text` becomes the token of the table's photo for that label
/// (labels compared without case); a bracketed label not in the table becomes the words "a
/// photo". Text outside brackets, and existing tokens, are left as they are.
pub fn map_mentions(text: &str, table: &[(String, i64)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    let mut at = 0;
    while let Some(found) = text[at..].find('[') {
        let start = at + found;
        match mention_at(text, start) {
            Some((label, len)) => {
                out.push_str(&text[copied..start]);
                match table.iter().find(|(l, _)| l.eq_ignore_ascii_case(label)) {
                    Some((_, id)) => out.push_str(&token(*id)),
                    None => out.push_str(UNKNOWN),
                }
                at = start + len;
                copied = at;
            }
            None => at = start + 1,
        }
    }
    out.push_str(&text[copied..]);
    out
}

/// PM2: a stored text as a model is given it: each token becomes `[photo <label>]` with the
/// photo's PN1 label in `labels` (`(photo id, label)`), or the words "a photo" when the photo has
/// no label now. The writer reads the product note this way.
pub fn for_model(text: &str, labels: &[(i64, String)]) -> String {
    const OPEN: &str = "[[photo:";
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    let mut at = 0;
    while let Some(found) = text[at..].find(OPEN) {
        let start = at + found;
        let digits_at = start + OPEN.len();
        let digits = text[digits_at..]
            .bytes()
            .take_while(u8::is_ascii_digit)
            .count();
        let closed = text[digits_at + digits..].starts_with("]]");
        match text[digits_at..digits_at + digits].parse::<i64>() {
            Ok(id) if closed => {
                out.push_str(&text[copied..start]);
                match labels.iter().find(|(p, _)| *p == id) {
                    Some((_, label)) => out.push_str(&format!("[photo {label}]")),
                    None => out.push_str(UNKNOWN),
                }
                at = digits_at + digits + 2;
                copied = at;
            }
            _ => at = digits_at,
        }
    }
    out.push_str(&text[copied..]);
    out
}

/// PM4: a step text written before the tokens existed. `photo <id>` (the only form the earlier
/// code wrote: the word `photo` on its own, one space, the id) becomes the token when `<id>` is one
/// of the step's `photo_ids`; everything else is left as it is.
pub fn legacy_step_text(text: &str, photo_ids: &[i64]) -> String {
    const WORD: &str = "photo ";
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    let mut at = 0;
    while let Some(found) = text[at..].find(WORD) {
        let start = at + found;
        let after = start + WORD.len();
        let digits = text[after..].bytes().take_while(u8::is_ascii_digit).count();
        let word_start = start == 0
            || !text[..start]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric() || c == '_');
        let id = text[after..after + digits].parse::<i64>().ok();
        let ends = !text[after + digits..]
            .chars()
            .next()
            .is_some_and(|c| c.is_alphanumeric());
        match id {
            Some(id) if word_start && ends && photo_ids.contains(&id) => {
                out.push_str(&text[copied..start]);
                out.push_str(&token(id));
                at = after + digits;
                copied = at;
            }
            _ => at = after,
        }
    }
    out.push_str(&text[copied..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> Vec<(String, i64)> {
        vec![("2".to_owned(), 10), ("C1".to_owned(), 31)]
    }

    #[test]
    fn cr3_c5b_map_mentions_turns_labels_into_tokens() {
        let cases = [
            (
                "[photo 2] shows two leaves",
                "[[photo:10]] shows two leaves",
            ),
            ("[Photo C1] and [photo 2]", "[[photo:31]] and [[photo:10]]"),
            ("see [photo 9]", "see a photo"),
            ("photo 2 shows", "photo 2 shows"),
            ("[[photo:10]] ok", "[[photo:10]] ok"),
        ];
        for (text, expected) in cases {
            assert_eq!(map_mentions(text, &table()), expected, "{text}");
        }
    }

    #[test]
    fn cr3_c5b_map_mentions_needs_brackets_and_one_space() {
        assert_eq!(
            map_mentions("[photo  2] [photo2] [photo 2", &table()),
            "[photo  2] [photo2] [photo 2"
        );
        assert_eq!(
            map_mentions("[photo c1]: ok ✓", &table()),
            "[[photo:31]]: ok ✓"
        );
    }

    #[test]
    fn cr3_c5c_legacy_step_text_turns_old_ids_into_tokens() {
        assert_eq!(
            legacy_step_text("Read the marking on photo 1234", &[1234]),
            "Read the marking on [[photo:1234]]"
        );
        assert_eq!(
            legacy_step_text("photo 99: removed", &[1234]),
            "photo 99: removed"
        );
    }

    #[test]
    fn cr3_c5c_legacy_step_text_reads_whole_words_and_ids_only() {
        assert_eq!(
            legacy_step_text("photo 12: removed", &[12]),
            "[[photo:12]]: removed"
        );
        assert_eq!(
            legacy_step_text("photo 123 and photo 12", &[12]),
            "photo 123 and [[photo:12]]"
        );
        assert_eq!(legacy_step_text("xphoto 12", &[12]), "xphoto 12");
    }

    #[test]
    fn cr3_c6f_for_model_gives_tokens_back_as_labels() {
        let labels = vec![(30, "C2".to_owned())];
        assert_eq!(
            for_model("[[photo:30]] shows a scratch; [[photo:9]] too", &labels),
            "[photo C2] shows a scratch; a photo too"
        );
        assert_eq!(
            for_model("[[photo:x]] [[photo:30]", &labels),
            "[[photo:x]] [[photo:30]"
        );
    }

    #[test]
    fn cr3_c5b_token_is_the_stored_form() {
        assert_eq!(token(31), "[[photo:31]]");
    }
}
