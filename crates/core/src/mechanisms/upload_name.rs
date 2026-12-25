use crate::domain::{composition::OutputSlot, publish::UploadFormat};

/// The upload stem of one output (07A MC-11, 07B MC-21, 10D MC-29 §Upload filename):
/// `<folder_key>-<first 12 hex of uid>` (the stored folder key as is, the hex lowercase), then
/// `-L` / `-R` for a split half, then `-r<n>` when the link's revision `n ≥ 1`. The filename is
/// the stem plus `.jpg`.
pub fn stem(folder_key: &str, uid: &str, slot: OutputSlot, revision: i64) -> String {
    let hex: String = uid
        .chars()
        .filter(|c| *c != '-')
        .take(12)
        .collect::<String>()
        .to_lowercase();
    let half = match slot {
        OutputSlot::Single => "",
        OutputSlot::Left => "-L",
        OutputSlot::Right => "-R",
    };
    let suffix = if revision >= 1 {
        format!("-r{revision}")
    } else {
        String::new()
    };
    format!("{folder_key}-{hex}{half}{suffix}")
}

/// Match the upload name with or without Shopify's UUID uniquifier (MC-11), ignoring case (names
/// uploaded before 10D were lowercased by the adapter; folder keys are unique ignoring case).
pub fn matches(stem: &str, name: &str) -> bool {
    matches_as(stem, UploadFormat::Jpeg, name)
}

/// `matches` for a file uploaded as `format` (ID4, PB.4): `<stem>.<extension>` or
/// `<stem>_<uuid v4>.<extension>`, ignoring case; another extension never matches.
pub fn matches_as(stem: &str, format: UploadFormat, name: &str) -> bool {
    let (stem, name) = (stem.to_lowercase(), name.to_lowercase());
    let extension = format!(".{}", format.extension());
    if name == format!("{stem}{extension}") {
        return true;
    }
    let Some(suffix) = name
        .strip_prefix(&format!("{stem}_"))
        .and_then(|s| s.strip_suffix(extension.as_str()))
    else {
        return false;
    };
    uuid::Uuid::parse_str(suffix).is_ok_and(|id| id.get_version_num() == 4)
}

/// The upload stem of one dimension drawing (ID4, PB.4; 08D §10): `<sku>-dim-<NN>-<first 12 hex
/// of the delivered file's SHA-256>`, `NN` = the view's 0-based guide position + 1, two digits at
/// least. A new version of a drawing (another SHA) is another file. The stem is the same whatever
/// the file's format (MC-DI13); the ending follows the format.
pub fn illustration_stem(sku: &str, view_position: usize, webp_sha: &str) -> String {
    let hex: String = webp_sha.chars().take(12).collect::<String>().to_lowercase();
    format!("{sku}-dim-{:02}-{hex}", view_position + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ID4·C3(c): the stem matches its WebP name, plain or uniquified, and never a `.jpg`.
    #[test]
    fn id4_c3c_matches_the_webp_extension() {
        let stem = "S1-dim-01-abcdef012345";
        assert!(matches_as(
            stem,
            UploadFormat::Webp,
            "s1-dim-01-abcdef012345.webp"
        ));
        assert!(matches_as(
            stem,
            UploadFormat::Webp,
            "s1-dim-01-abcdef012345_7c9e6679-7425-40de-944b-e07fc1f90ae7.webp"
        ));
        assert!(!matches_as(
            stem,
            UploadFormat::Webp,
            "s1-dim-01-abcdef012345.jpg"
        ));
    }

    /// DS5 (MC-DI13): a PNG drawing's stem matches `<stem>.png`, plain or uniquified, and never
    /// the same stem's WebP or JPEG; a WebP stem never matches a PNG.
    #[test]
    fn ds5_matches_as_png() {
        let stem = "VF-2310-dim-02-abcdef012345";
        assert!(matches_as(
            stem,
            UploadFormat::Png,
            "vf-2310-dim-02-abcdef012345.png"
        ));
        assert!(matches_as(
            stem,
            UploadFormat::Png,
            "VF-2310-dim-02-abcdef012345_7c9e6679-7425-40de-944b-e07fc1f90ae7.png"
        ));
        assert!(!matches_as(
            stem,
            UploadFormat::Png,
            "vf-2310-dim-02-abcdef012345.webp"
        ));
        assert!(!matches_as(
            stem,
            UploadFormat::Png,
            "vf-2310-dim-02-abcdef012345.jpg"
        ));
        assert!(!matches_as(
            stem,
            UploadFormat::Webp,
            "vf-2310-dim-02-abcdef012345.png"
        ));
    }

    /// ID4·C3(d): `<sku>-dim-<NN>-<12 hex>`.
    #[test]
    fn id4_c3d_illustration_stem() {
        assert_eq!(
            illustration_stem("VF-2310", 0, "abcdef0123456789aabbccddeeff"),
            "VF-2310-dim-01-abcdef012345"
        );
    }
}
