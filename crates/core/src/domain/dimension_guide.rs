//! The local guide shared by dimension illustrations and measuring orders.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuideDimension {
    pub id: i64,
    pub item_type: String,
    pub position: i64,
    pub attribute_key: String,
    pub label: Option<String>,
    pub hint: Option<String>,
    pub required: bool,
    #[serde(default)]
    pub field_missing: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuideView {
    pub id: i64,
    pub item_type: String,
    pub position: i64,
    pub name: String,
    pub container_id: Option<i64>,
    pub detail_of: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuideLine {
    pub id: i64,
    pub view_id: i64,
    pub dimension_id: i64,
    pub position: i64,
    pub spec: GuideLineSpec,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GuideLineSpec {
    #[serde(flatten)]
    pub rule: LineRule,
    pub side: LineSide,
    #[serde(default)]
    pub row: u32,
    #[serde(default)]
    pub direction: LineDirection,
    #[serde(default)]
    pub flip: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placement: Option<LinePlacement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub across_height: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sum_of: Vec<i64>,
}

impl<'de> Deserialize<'de> for GuideLineSpec {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Raw {
            #[serde(flatten)]
            rule: LineRule,
            side: LineSide,
            #[serde(default)]
            row: u32,
            direction: Option<LineDirection>,
            #[serde(default)]
            flip: bool,
            placement: Option<LinePlacement>,
            across_height: Option<f64>,
            #[serde(default)]
            sum_of: Vec<i64>,
        }
        let raw = Raw::deserialize(deserializer)?;
        let direction = raw.direction.unwrap_or(match &raw.rule {
            LineRule::Spots {
                a: SpotEnd::Named(_),
                b: SpotEnd::Named(_),
            } => LineDirection::Aligned,
            _ => LineDirection::Straight,
        });
        Ok(Self {
            rule: raw.rule,
            side: raw.side,
            row: raw.row,
            direction,
            flip: raw.flip,
            placement: raw.placement,
            across_height: raw.across_height,
            sum_of: raw.sum_of,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "rule", rename_all = "snake_case")]
pub enum LineRule {
    Extent,
    Gap {
        at: f64,
        pick: GapPick,
    },
    Spots {
        a: SpotEnd,
        b: SpotEnd,
    },
    /// LC6 (a): one segment per entry of a `decimal_list` field, named `part`, with the sum
    /// drawn as one more line when `total` is on.
    Parts {
        part: String,
        total: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum GapPick {
    Outermost,
    Widest,
    Nth(u32),
}
impl Serialize for GapPick {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Outermost => serializer.serialize_str("outermost"),
            Self::Widest => serializer.serialize_str("widest"),
            Self::Nth(n) => serde_json::json!({"nth": n}).serialize(serializer),
        }
    }
}
impl<'de> Deserialize<'de> for GapPick {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        match value {
            serde_json::Value::String(value) if value == "outermost" => Ok(Self::Outermost),
            serde_json::Value::String(value) if value == "widest" => Ok(Self::Widest),
            serde_json::Value::Object(object) if object.len() == 1 => object
                .get("nth")
                .and_then(serde_json::Value::as_u64)
                .filter(|n| *n > 0 && *n <= u32::MAX as u64)
                .map(|n| Self::Nth(n as u32))
                .ok_or_else(|| serde::de::Error::custom("invalid gap pick")),
            _ => Err(serde::de::Error::custom("invalid gap pick")),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum SpotEnd {
    Named(String),
    Floor,
}
impl Serialize for SpotEnd {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Floor => serializer.serialize_str("floor"),
            Self::Named(name) => serde_json::json!({"spot": name}).serialize(serializer),
        }
    }
}
impl<'de> Deserialize<'de> for SpotEnd {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        match value {
            serde_json::Value::String(value) if value == "floor" => Ok(Self::Floor),
            serde_json::Value::Object(object) if object.len() == 1 => object
                .get("spot")
                .and_then(serde_json::Value::as_str)
                .map(|name| Self::Named(name.to_owned()))
                .ok_or_else(|| serde::de::Error::custom("invalid spot")),
            _ => Err(serde::de::Error::custom("invalid spot")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineSide {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineDirection {
    #[default]
    Straight,
    Aligned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinePlacement {
    Outside,
    Across,
}
pub const DEFAULT_ACROSS_HEIGHT: f64 = 0.5;

impl GuideLineSpec {
    pub fn is_sum(&self) -> bool {
        !self.sum_of.is_empty()
    }
    pub fn placement(&self) -> LinePlacement {
        self.placement
            .unwrap_or(if matches!(self.rule, LineRule::Gap { .. }) {
                LinePlacement::Across
            } else {
                LinePlacement::Outside
            })
    }
    pub fn across_height(&self) -> f64 {
        self.across_height.unwrap_or(DEFAULT_ACROSS_HEIGHT)
    }
    pub fn extent(side: LineSide) -> Self {
        Self {
            rule: LineRule::Extent,
            side,
            row: 0,
            direction: LineDirection::Straight,
            flip: false,
            placement: None,
            across_height: None,
            sum_of: Vec::new(),
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if matches!(self.rule, LineRule::Parts { total: true, .. }) {
            return Err("the total is now a sum line".into());
        }
        if self.is_sum() && matches!(self.rule, LineRule::Parts { .. }) {
            return Err("a sum line cannot be repeated parts".into());
        }
        if self
            .sum_of
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len()
            != self.sum_of.len()
        {
            return Err("a dimension is in the sum once".into());
        }
        if let Some(h) = self.across_height
            && (!h.is_finite() || h <= 0.0 || h >= 1.0)
        {
            return Err("the height in the opening must be between 0 and 1".into());
        }
        if matches!(self.rule, LineRule::Extent | LineRule::Parts { .. })
            && self.placement() == LinePlacement::Across
        {
            return Err("extent and repeated parts lines are drawn outside".into());
        }
        match &self.rule {
            LineRule::Extent => {
                if self.direction == LineDirection::Aligned {
                    return Err("aligned requires two named spots".into());
                }
            }
            LineRule::Gap { at, pick } => {
                if !at.is_finite() || *at <= 0.0 || *at >= 1.0 {
                    return Err("at must be between 0 and 1".into());
                }
                if matches!(pick, GapPick::Nth(0)) {
                    return Err("nth must be at least 1".into());
                }
                if self.direction == LineDirection::Aligned {
                    return Err("aligned requires two named spots".into());
                }
            }
            LineRule::Spots { a, b } => {
                if matches!((a, b), (SpotEnd::Floor, SpotEnd::Floor)) {
                    return Err("two floor ends".into());
                }
                if self.direction == LineDirection::Aligned
                    && (matches!(a, SpotEnd::Floor) || matches!(b, SpotEnd::Floor))
                {
                    return Err("aligned requires two named spots".into());
                }
                for end in [a, b] {
                    if let SpotEnd::Named(name) = end
                        && name.trim().is_empty()
                    {
                        return Err("spot is empty".into());
                    }
                }
            }
            LineRule::Parts { part, .. } => {
                let part = part.trim();
                if part.is_empty() {
                    return Err("a part needs a name".into());
                }
                if part.chars().count() > 40 {
                    return Err("a part name is at most 40 characters".into());
                }
                if self.direction != LineDirection::Straight {
                    return Err("repeated parts are straight".into());
                }
            }
        }
        Ok(())
    }

    /// LC6 (a): the spec as stored (a part name trimmed).
    pub fn trimmed(mut self) -> Self {
        if self.placement
            == Some(if matches!(self.rule, LineRule::Gap { .. }) {
                LinePlacement::Across
            } else {
                LinePlacement::Outside
            })
        {
            self.placement = None;
        }
        if !matches!(self.rule, LineRule::Gap { .. })
            || self.placement() != LinePlacement::Across
            || self.across_height == Some(DEFAULT_ACROSS_HEIGHT)
        {
            self.across_height = None;
        }
        if matches!(self.rule, LineRule::Parts { .. }) {
            self.placement = None;
            self.across_height = None;
        }
        if let LineRule::Parts { part, .. } = &mut self.rule {
            *part = part.trim().to_owned();
        }
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceDrawing {
    pub view_id: i64,
    pub drawing_sha: String,
    pub geometry: String,
    pub kept_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DimensionGuide {
    pub item_type: String,
    pub dimensions: Vec<GuideDimension>,
    pub views: Vec<GuideView>,
    pub lines: Vec<GuideLine>,
    pub references: Vec<ReferenceDrawing>,
}
impl DimensionGuide {
    pub fn empty(item_type: &str) -> Self {
        Self {
            item_type: item_type.into(),
            dimensions: Vec::new(),
            views: Vec::new(),
            lines: Vec::new(),
            references: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EligibleDimensionField {
    pub key: String,
    pub label: String,
    pub unit_names: serde_json::Value,
    /// LC3 (a): `dimension`, `decimal` or `decimal_list`.
    pub core_type: crate::domain::attribute::CoreType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuideEntity {
    Dimension,
    View,
    Line,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuideMark {
    Original,
    Changed,
    Added,
    LeftOut,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuideSetChange {
    pub set_id: i64,
    pub entity: GuideEntity,
    pub target_id: i64,
    pub left_out: bool,
    pub container_id: Option<i64>,
    pub spec: Option<GuideLineSpec>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuideSetDiff {
    pub set_id: i64,
    pub changes: Vec<GuideSetChange>,
    pub dimensions: Vec<GuideDimension>,
    pub views: Vec<GuideView>,
    pub lines: Vec<GuideLine>,
}

impl GuideSetDiff {
    pub fn empty(set_id: i64) -> Self {
        Self {
            set_id,
            changes: vec![],
            dimensions: vec![],
            views: vec![],
            lines: vec![],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuideSetView {
    pub set_id: i64,
    pub set_name: String,
    pub guide: DimensionGuide,
    pub marks: Vec<(GuideEntity, i64, GuideMark)>,
    pub left_out: DimensionGuide,
}

/// GS.9 (§4.6 `dimension_guide_shots`): one shot a view can be drawn from, as the shot picker
/// shows it: its number, its name and the example photo of its group (a set's own photo where
/// the set replaced the Original's).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuideShot {
    pub container_id: i64,
    pub shoot_no: i64,
    pub name: Option<String>,
    pub example_path: Option<String>,
}

/// GS.9: the shots of the Original (`set_id` `None`) or of one template set (its effective
/// shots, left-out ones not listed).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuideShotGroup {
    pub set_id: Option<i64>,
    pub name: String,
    pub shots: Vec<GuideShot>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn cr36_c6a_old_specs_read_defaults() {
        for (value, placement) in [
            (
                json!({"rule":"gap","at":0.1,"pick":"outermost","side":"bottom","row":0}),
                LinePlacement::Across,
            ),
            (
                json!({"rule":"extent","side":"top","row":0}),
                LinePlacement::Outside,
            ),
            (
                json!({"rule":"spots","a":{"spot":"x"},"b":"floor","side":"left","row":0}),
                LinePlacement::Outside,
            ),
        ] {
            let spec: GuideLineSpec = serde_json::from_value(value).unwrap();
            assert_eq!(spec.placement(), placement);
            assert_eq!(spec.across_height(), 0.5);
            let written = serde_json::to_value(spec).unwrap();
            for key in ["placement", "across_height", "sum_of"] {
                assert!(written.get(key).is_none());
            }
        }
    }
    #[test]
    fn cr36_c6b_chosen_values_kept() {
        for (value, expected) in [
            (
                json!({"rule":"gap","at":0.1,"pick":"outermost","side":"bottom","placement":"outside"}),
                LinePlacement::Outside,
            ),
            (
                json!({"rule":"spots","a":{"spot":"x"},"b":"floor","side":"left","placement":"across"}),
                LinePlacement::Across,
            ),
            (
                json!({"rule":"gap","at":0.1,"pick":"outermost","side":"bottom","across_height":0.3}),
                LinePlacement::Across,
            ),
        ] {
            let spec: GuideLineSpec = serde_json::from_value(value.clone()).unwrap();
            assert_eq!(spec.placement(), expected);
            if value.get("across_height").is_some() {
                assert_eq!(spec.across_height(), 0.3);
            }
            let written = serde_json::to_value(spec).unwrap();
            for key in ["placement", "across_height"] {
                assert_eq!(written.get(key), value.get(key));
            }
        }
    }
    #[test]
    fn cr36_c6c_trimmed_defaults_absent() {
        for (value, expected) in [
            (
                json!({"rule":"gap","at":0.1,"pick":"outermost","side":"bottom","placement":"across","across_height":0.5}),
                json!({}),
            ),
            (
                json!({"rule":"extent","side":"top","placement":"outside"}),
                json!({}),
            ),
            (
                json!({"rule":"gap","at":0.1,"pick":"outermost","side":"bottom","placement":"outside","across_height":0.3}),
                json!({"placement":"outside"}),
            ),
        ] {
            let spec: GuideLineSpec = serde_json::from_value(value).unwrap();
            let written = serde_json::to_value(spec.trimmed()).unwrap();
            assert_eq!(written.get("placement"), expected.get("placement"));
            assert_eq!(written.get("across_height"), expected.get("across_height"));
        }
    }
    #[test]
    fn cr36_c6d_invalid_placement_and_height() {
        for (value, error) in [
            (
                json!({"rule":"gap","at":0.1,"pick":"outermost","side":"bottom","across_height":0}),
                "the height in the opening must be between 0 and 1",
            ),
            (
                json!({"rule":"gap","at":0.1,"pick":"outermost","side":"bottom","across_height":1}),
                "the height in the opening must be between 0 and 1",
            ),
            (
                json!({"rule":"extent","side":"top","placement":"across"}),
                "extent and repeated parts lines are drawn outside",
            ),
            (
                json!({"rule":"parts","part":"leaf","total":false,"side":"top","placement":"across"}),
                "extent and repeated parts lines are drawn outside",
            ),
        ] {
            let spec: GuideLineSpec = serde_json::from_value(value).unwrap();
            assert_eq!(spec.validate(), Err(error.into()));
        }
    }

    #[test]
    fn dimension_guide_line_spec_validation() {
        for value in [
            json!({"rule":"extent","side":"bottom","direction":"aligned"}),
            json!({"rule":"gap","at":1.5,"pick":"outermost","side":"bottom"}),
            json!({"rule":"gap","at":0.1,"pick":{"nth":0},"side":"bottom"}),
            json!({"rule":"spots","a":"floor","b":"floor","side":"right"}),
        ] {
            let parsed = serde_json::from_value::<GuideLineSpec>(value);
            assert!(parsed.is_err() || parsed.unwrap().validate().is_err());
        }
        let valid: GuideLineSpec = serde_json::from_value(
            json!({"rule":"spots","a":{"spot":"left"},"b":{"spot":"right"},"side":"bottom"}),
        )
        .unwrap();
        assert_eq!(valid.direction, LineDirection::Aligned);
        assert!(valid.validate().is_ok());
    }
}
