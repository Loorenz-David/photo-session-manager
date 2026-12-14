//! House SKU prefixes by item type (05B MC-22 amended, E38).

pub const HOUSE_SKU_PREFIXES: [(&str, &str); 27] = [
    ("Armchairs", "Ach"),
    ("Bar Cabinets", "Bc"),
    ("Bedside Tables", "Bst"),
    ("Bookshelves", "Bsh"),
    ("Carpets", "Cpt"),
    ("Chest of Drawers", "Chd"),
    ("Coffee Tables", "Ct"),
    ("Dining Chairs", "Ch"),
    ("Dining Tables", "T"),
    ("Easy Chairs", "Esc"),
    ("Hall Tables", "Ht"),
    ("Highboards", "Hb"),
    ("Lamps", "Lp"),
    ("Mirrors", "M"),
    ("Nest Of Tables", "Nt"),
    ("Porcelain", "Prc"),
    ("Posters", "Pst"),
    ("Seating Benches", "Stb"),
    ("Secretary Cabinets", "Sct"),
    ("Shelving Units", "Shu"),
    ("Sideboards", "Sd"),
    ("Side Tables", "Sdt"),
    ("Sofas", "Sf"),
    ("Stools", "Sto"),
    ("Storage Cabinets", "Stc"),
    ("Wardrobes", "Wdb"),
    ("Writing Desks", "Wd"),
];

pub const CANDIDATES: u64 = 50;

pub fn house_prefix(item_type: &str) -> Option<&'static str> {
    let name = item_type.trim().to_lowercase();
    HOUSE_SKU_PREFIXES
        .iter()
        .find(|(t, _)| t.to_lowercase() == name)
        .map(|(_, p)| *p)
}

pub fn day_code(day: chrono::NaiveDate) -> String {
    day.format("%d%m%y").to_string()
}

pub fn house_sku(prefix: &str, n: u64, day: &str) -> String {
    format!("{prefix}{n}-{day}")
}

pub fn house_number(sku: &str, prefix: &str, day: &str) -> Option<u64> {
    let sku = sku.trim();
    let head = sku.get(..prefix.len())?;
    if !head.eq_ignore_ascii_case(prefix) {
        return None;
    }
    let rest = sku.get(prefix.len()..)?.strip_suffix(day)?;
    let digits = rest.strip_suffix('-').unwrap_or(rest);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c1_prefixes() {
        assert_eq!(HOUSE_SKU_PREFIXES.len(), 27);
        for (name, prefix) in [
            ("Armchairs", "Ach"),
            ("Bar Cabinets", "Bc"),
            ("Bedside Tables", "Bst"),
            ("Bookshelves", "Bsh"),
            ("Carpets", "Cpt"),
            ("Chest of Drawers", "Chd"),
            ("Coffee Tables", "Ct"),
            ("Dining Chairs", "Ch"),
            ("Dining Tables", "T"),
            ("Easy Chairs", "Esc"),
            ("Hall Tables", "Ht"),
            ("Highboards", "Hb"),
            ("Lamps", "Lp"),
            ("Mirrors", "M"),
            ("Nest Of Tables", "Nt"),
            ("Porcelain", "Prc"),
            ("Posters", "Pst"),
            ("Seating Benches", "Stb"),
            ("Secretary Cabinets", "Sct"),
            ("Shelving Units", "Shu"),
            ("Sideboards", "Sd"),
            ("Side Tables", "Sdt"),
            ("Sofas", "Sf"),
            ("Stools", "Sto"),
            ("Storage Cabinets", "Stc"),
            ("Wardrobes", "Wdb"),
            ("Writing Desks", "Wd"),
        ] {
            assert_eq!(house_prefix(name), Some(prefix), "{name}");
        }
        assert_eq!(house_prefix("  dining chairs "), Some("Ch"));
        assert_eq!(house_prefix("SIDE TABLES"), Some("Sdt"));
        assert_eq!(house_prefix("Nest of Tables"), Some("Nt"));
        for name in ["", "Chair", "Dining Chair", "Side Table", "Lamp"] {
            assert_eq!(house_prefix(name), None);
        }
    }

    #[test]
    fn c2_day_and_format() {
        assert_eq!(
            day_code(chrono::NaiveDate::from_ymd_opt(2026, 12, 14).unwrap()),
            "141226"
        );
        assert_eq!(
            day_code(chrono::NaiveDate::from_ymd_opt(2027, 1, 5).unwrap()),
            "050127"
        );
        assert_eq!(house_sku("Ch", 3, "141226"), "Ch3-141226");
        assert_eq!(house_sku("T", 12, "050127"), "T12-050127");
    }

    #[test]
    fn c3_number() {
        for (sku, want) in [
            ("Ch3-141226", Some(3)),
            ("cH12-141226", Some(12)),
            ("Ch7141226", Some(7)),
            ("Ch03-141226", Some(3)),
            (" Ch4-141226 ", Some(4)),
        ] {
            assert_eq!(house_number(sku, "Ch", "141226"), want);
        }
        assert_eq!(house_number("Chd1-141226", "Ch", "141226"), None);
        assert_eq!(house_number("Sdt3-141226", "Sd", "141226"), None);
        for sku in [
            "Ch3-131226",
            "Ch-141226",
            "Ch141226",
            "Ch3-141226x",
            "Ch3--141226",
            "XCh3-141226",
            "Ch99999999999999999999-141226",
        ] {
            assert_eq!(house_number(sku, "Ch", "141226"), None);
        }
    }
}
