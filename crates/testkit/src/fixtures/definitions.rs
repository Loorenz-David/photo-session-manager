//! A core-typed definition set modelled on the shop's 68 product metafield definitions
//! (`claude_design/reference/SHOPIFY_PRODUCT_METAFIELDS.md`, read 2026-10-24), each already in its
//! core type (MC-13 type map applied by hand; the adapter's own mapping arrives in P12). Six
//! `test.*` definitions cover the core types the shop has no definition of.

use psm_core::domain::attribute::{AttributeGroup, CoreType, Definition};
use serde_json::{Value, json};

pub const INTEGRATION: &str = "shopify";

const SEVERITY: &[&str] = &["N/A", "None", "Minor", "Moderate", "Major"];

/// Keys starting with this prefix belong to the Condition step (ch08 §Groups and presets).
pub const CONDITION_PREFIX: &str = "custom.condition_";
pub const DAMAGE_REPORT: &str = "custom.damage_report";

fn def(
    key: &str,
    label: &str,
    core_type: CoreType,
    choices: &[&str],
    validations: Value,
) -> Definition {
    let group = if key.starts_with(CONDITION_PREFIX) || key == DAMAGE_REPORT {
        AttributeGroup::Condition
    } else {
        AttributeGroup::Details
    };
    Definition {
        integration: INTEGRATION.into(),
        key: key.into(),
        label: label.into(),
        core_type,
        choices: choices.iter().map(|c| c.to_string()).collect(),
        validations,
        group,
        description: None,
        writable: core_type != CoreType::Reference,
    }
}

/// The shop's 68 definitions in core types, then the six `test.*` ones.
pub fn shop_definitions() -> Vec<Definition> {
    use CoreType as T;
    let none = || json!({});
    let units = || {
        json!({"units": ["cm", "mm", "in"],
        "unit_names": {"cm": "cm", "mm": "mm", "in": "in"},
        "unit_lengths_dmm": {"cm": 100, "mm": 10, "in": 254}})
    };
    let severity = |key: &str, label: &str| def(key, label, T::Choice, SEVERITY, json!({}));
    vec![
        def("custom.color_furniture", "Color", T::Text, &[], none()),
        def(
            "custom.compare_at_price",
            "compare.at.price",
            T::Text,
            &[],
            none(),
        ),
        def(
            "custom.condition_report",
            "Condition report",
            T::Textarea,
            &[],
            none(),
        ),
        def(
            "custom.condition_report_description",
            "Condition Report Description",
            T::Textarea,
            &[],
            none(),
        ),
        severity("custom.condition_cracks", "Condition.Cracks"),
        severity("custom.condition_dents_chips", "Condition.Dents/Chips"),
        severity("custom.condition_function", "Condition.Function"),
        severity("custom.condition_missing_parts", "Condition.Missing Parts"),
        severity("custom.condition_mold", "Condition.Mold"),
        severity("custom.condition_odor", "Condition.Odor"),
        severity("custom.condition_scratch", "Condition.Scratch"),
        severity("custom.condition_stability", "Condition.Stability"),
        severity(
            "custom.condition_stains_discoloration",
            "Condition.Stains/Discoloration",
        ),
        severity("custom.condition_upholstery", "Condition.Upholstery"),
        severity("custom.condition_veneer_damage", "Condition.Veneer Damage"),
        severity("custom.condition_water_damage", "Condition.Water Damage"),
        def(
            "custom.contains_key",
            "Contains Key",
            T::Choice,
            &["Yes (1 pcs)", "Yes (2 pcs)", "No"],
            none(),
        ),
        def(
            "custom.country",
            "Country",
            T::Choice,
            &[
                "Denmark",
                "Sweden",
                "Germany",
                "Norway",
                "Finland",
                "United Kingdom",
                "Hungary",
                "Italy",
                "Netherland",
                "Other",
            ],
            none(),
        ),
        def(
            "custom.damage_details",
            "Damage details",
            T::MultiChoice,
            &[
                "Surface has been refinished",
                "Completely restored",
                "Partially restored",
                "Light wear consistent with age and use",
                "Patina consistent with age and use",
                "Heavy signs of use",
                "Reupholstered",
                "Requires reupholstery",
                "Rewired and/or new electrical components",
                "Requires rewiring and/or new electrical parts",
            ],
            none(),
        ),
        def(
            DAMAGE_REPORT,
            "Damage report",
            T::MediaList,
            &[],
            json!({"file_type_options": ["Image"]}),
        ),
        def("custom.totaldepth", "Depth", T::Text, &[], none()),
        def(
            "custom.depth_dimension",
            "Depth Dimension",
            T::Dimension,
            &[],
            units(),
        ),
        def("custom.designer", "Designer", T::Text, &[], none()),
        def(
            "custom.detailed_condition",
            "Detailed condition",
            T::Choice,
            &[
                "Excellent - This vintage piece is in near original condition. It may show minimal traces of use and have slight restorations.",
                "Very Good - This vintage item has no defects, but it may show slight traces of use.",
                "Good - This vintage item may have some wear such as scratches and other signs of ageing",
                "Worn - This vintage item has visible damages, defects, or small missing parts. It may be in need of restoration.",
            ],
            none(),
        ),
        def("custom.dimensionss", "Dimension", T::Textarea, &[], none()),
        def(
            "custom.etsy_description",
            "Etsy description",
            T::Textarea,
            &[],
            none(),
        ),
        def(
            "custom.extension_dimension",
            "Extension Dimension",
            T::Dimension,
            &[],
            units(),
        ),
        def(
            "custom.extension_quantity",
            "Extension Quantity",
            T::Choice,
            &["1", "2", "3", "4", "5", "6", "7", "8"],
            none(),
        ),
        def(
            "custom.extension_type",
            "Extension Type",
            T::Choice,
            &["Inside Extension", "Outside Extension"],
            none(),
        ),
        def(
            "custom.extensions_quantity",
            "Extensions Quantity",
            T::Integer,
            &[],
            none(),
        ),
        def("custom.totalheight", "Height", T::Text, &[], none()),
        def(
            "custom.height_dimension",
            "Height Dimension",
            T::Dimension,
            &[],
            units(),
        ),
        def(
            "custom.inspection_report",
            "Inspection Report",
            T::Reference,
            &[],
            none(),
        ),
        def("custom.link", "Link", T::Url, &[], none()),
        def(
            "custom.location",
            "Location",
            T::Choice,
            &["Västberga Warehouse", "Västberga store"],
            none(),
        ),
        def("custom.manufacturer", "Manufacturer", T::Text, &[], none()),
        def("custom.mark_stamp", "Mark / Stamp", T::Text, &[], none()),
        def("custom.price_st", "Price/st", T::Text, &[], none()),
        def(
            "custom.quantity",
            "Quantity",
            T::Choice,
            &["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
            none(),
        ),
        def(
            "custom.reserved",
            "reserved",
            T::MultiChoice,
            &["Reserved", "Non-reserved"],
            none(),
        ),
        def(
            "custom.restoration",
            "Restoration",
            T::RichText,
            &[],
            none(),
        ),
        def(
            "custom.seatheightchairs",
            "Seatheight",
            T::Text,
            &[],
            none(),
        ),
        def("custom.shape", "Shape", T::Text, &[], none()),
        def(
            "custom.utstallning",
            "Utstallning",
            T::Textarea,
            &[],
            none(),
        ),
        def(
            "custom.video_and_condition",
            "video and condition",
            T::Reference,
            &[],
            none(),
        ),
        def(
            "custom.weight_definition",
            "Weight definition",
            T::Choice,
            &["1-20 kg", "21-40 kg", "41-60 kg", "61+ kg"],
            none(),
        ),
        def("custom.totalwidth", "Width", T::Text, &[], none()),
        def(
            "custom.width_dimension",
            "Width Dimension",
            T::Dimension,
            &[],
            units(),
        ),
        def(
            "custom.wood_type",
            "Wood type",
            T::MultiChoice,
            &[
                "Teak",
                "Dark Teak",
                "Oak",
                "Dark Oak",
                "Santos Rosewood",
                "Mahogany",
                "Walnut",
                "Cherry",
                "Beech",
                "Birch",
                "Elm",
                "Pine",
                "Chrome/Steel",
            ],
            none(),
        ),
        def(
            "custom.years",
            "Years",
            T::Choice,
            &[
                "Early 20th century furniture",
                "1950-1960s",
                "1960-1970s",
                "1970-1980s",
                "1980-1990s",
                "1990-2000s",
                "2000s+",
            ],
            none(),
        ),
        def(
            "app.item_location",
            "Item Location",
            T::Choice,
            &[
                "H1", "H2", "H3", "O1", "O2", "K1", "K2", "R11", "R12", "R13", "R14", "R15", "R21",
                "R22", "R23", "R24", "R25", "R31", "R32", "R33", "R34", "R35", "E11", "E12", "E21",
                "R26", "LC0", "LC1", "LC2", "LC3", "LC4", "LC5", "LC6", "LC7", "LC8", "LC9",
                "LC10", "LC12", "LC13", "ZF",
            ],
            none(),
        ),
        def(
            "globo--filter--product_recommendation.bought_together_products",
            "Bought together products",
            T::Reference,
            &[],
            none(),
        ),
        def(
            "globo--filter--product_recommendation.complementary_products",
            "Complementary products",
            T::Reference,
            &[],
            none(),
        ),
        def(
            "globo--filter--product_recommendation.related_products",
            "Related products",
            T::Reference,
            &[],
            none(),
        ),
        def(
            "reviews.rating",
            "Product rating",
            T::Rating,
            &[],
            json!({"min": "1", "max": "5"}),
        ),
        def(
            "reviews.rating_count",
            "Product rating count",
            T::Integer,
            &[],
            json!({"min": 0}),
        ),
        def("shopify.back-type", "Back type", T::Reference, &[], none()),
        def(
            "shopify.backrest-type",
            "Backrest type",
            T::Reference,
            &[],
            none(),
        ),
        def(
            "shopify.chair-features",
            "Chair features",
            T::Reference,
            &[],
            none(),
        ),
        def("shopify.color-pattern", "Color", T::Reference, &[], none()),
        def(
            "shopify.lumber-wood-type",
            "Lumber/Wood type",
            T::Reference,
            &[],
            none(),
        ),
        def("shopify.seat-type", "Seat type", T::Reference, &[], none()),
        def(
            "shopify.upholstery-material",
            "Upholstery material",
            T::Reference,
            &[],
            none(),
        ),
        def(
            "shopify.washing-method",
            "Washing method",
            T::Reference,
            &[],
            none(),
        ),
        def(
            "shopify--discovery--product_recommendation.complementary_products",
            "Complementary products",
            T::Reference,
            &[],
            none(),
        ),
        def(
            "shopify--discovery--product_recommendation.related_products",
            "Related products",
            T::Reference,
            &[],
            none(),
        ),
        def(
            "shopify--discovery--product_recommendation.related_products_display",
            "Related products settings",
            T::Choice,
            &["ahead", "only manual"],
            none(),
        ),
        def(
            "shopify--discovery--product_search_boost.queries",
            "Search product boosts",
            T::Tags,
            &[],
            json!({"max": 100, "list.max": 10}),
        ),
        def("test.price", "Price", T::Decimal, &[], none()),
        def("test.value", "Value", T::Money, &[], none()),
        def(
            "test.weight",
            "Weight",
            T::Weight,
            &[],
            json!({"units": ["kg", "g", "lb"]}),
        ),
        def("test.is_signed", "Signed", T::Boolean, &[], none()),
        def("test.acquired_on", "Acquired on", T::Date, &[], none()),
        def("test.accent_color", "Accent color", T::Color, &[], none()),
    ]
}
