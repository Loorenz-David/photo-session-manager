use crate::{
    Error, Result,
    domain::develop::{CameraBaseline, Look, LookId, LookRevision, RecipeLayers, SessionDevelop},
    mechanisms::{develop::validate_layers, match_look::Matched},
    ports::develop::{DevelopStore, LookRecord, MatchFit},
};

pub struct LooksService<'a> {
    store: &'a dyn DevelopStore,
}

impl<'a> LooksService<'a> {
    pub fn new(store: &'a dyn DevelopStore) -> Self {
        Self { store }
    }

    fn checked(layers: &RecipeLayers, matched: Option<&[f64]>) -> Result<()> {
        validate_layers(layers)?;
        if matched.is_some_and(|m| m.iter().any(|v| !v.is_finite())) {
            return Err(Error::InvalidData("non-finite matched coefficient".into()));
        }
        Ok(())
    }

    pub fn create(
        &self,
        name: &str,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        at: i64,
    ) -> Result<Look> {
        Self::checked(layers, matched)?;
        self.store.create_look(name, layers, matched, at)
    }
    pub fn save(
        &self,
        id: i64,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        at: i64,
    ) -> Result<LookRevision> {
        Self::checked(layers, matched)?;
        self.store.save_look(id, layers, matched, at)
    }
    pub fn rename(&self, id: i64, name: &str) -> Result<()> {
        self.store.rename_look(id, name)
    }
    pub fn read(&self, id: i64, rev: Option<i64>) -> Result<Option<Look>> {
        self.store.look(id, rev)
    }

    pub fn put_baseline(&self, baseline: &CameraBaseline, at: i64) -> Result<CameraBaseline> {
        if baseline
            .calibration
            .matrix
            .iter()
            .flatten()
            .any(|v| !v.is_finite())
            || baseline.delta_e_mean.is_some_and(|v| !v.is_finite())
            || baseline.delta_e_max.is_some_and(|v| !v.is_finite())
        {
            return Err(Error::InvalidData("non-finite baseline number".into()));
        }
        let mut last = None;
        for p in &baseline.tone_curve {
            if !(0..=1000).contains(&p.x)
                || !(0..=1000).contains(&p.y)
                || last.is_some_and(|x| p.x <= x)
                || baseline.tone_curve.len() > 5
            {
                return Err(Error::ControlOutOfRange("tone_curve".into()));
            }
            last = Some(p.x);
        }
        self.store.put_baseline(baseline, at)
    }
    pub fn baseline(&self, key: &str, rev: Option<i64>) -> Result<Option<CameraBaseline>> {
        self.store.baseline(key, rev)
    }
    pub fn set_session_layer(
        &self,
        session_id: i64,
        layers: &RecipeLayers,
        at: i64,
    ) -> Result<SessionDevelop> {
        Self::checked(layers, None)?;
        self.store.set_session_layer(session_id, layers, at)
    }
    pub fn session_layer(&self, id: i64, rev: Option<i64>) -> Result<Option<SessionDevelop>> {
        self.store.session_layer(id, rev)
    }

    // --- NE10: Settings › Looks (master plan §4.8; book `10K` §Design 4, `10M` MC-ND17 §4) ---

    /// A look that exists and is not removed, else `NotFound`.
    pub fn live(&self, id: LookId) -> Result<LookRecord> {
        match self.store.look_record(id)? {
            Some(record) if record.removed_at.is_none() => Ok(record),
            _ => Err(Error::NotFound(format!("look {id}"))),
        }
    }

    /// Whether a look id may be named by Settings or a template shot (exists, not removed).
    pub fn usable(&self, id: LookId) -> Result<bool> {
        Ok(self
            .store
            .look_record(id)?
            .is_some_and(|record| record.removed_at.is_none()))
    }

    /// A new revision of the newest layers with this `matched` and the record of its fit
    /// (MC-ND17 §2); `matched` must be 30 finite numbers.
    pub fn save_fitted(
        &self,
        id: LookId,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        fit: Option<&MatchFit>,
        at: i64,
    ) -> Result<LookRevision> {
        Self::checked(layers, matched)?;
        if let Some(values) = matched {
            Matched::from_slice(values)?;
        }
        self.store.save_look_fitted(id, layers, matched, fit, at)
    }

    pub fn create_fitted(
        &self,
        name: &str,
        layers: &RecipeLayers,
        matched: Option<&[f64]>,
        fit: Option<&MatchFit>,
        at: i64,
    ) -> Result<Look> {
        Self::checked(layers, matched)?;
        self.store
            .create_look_fitted(name, layers, matched, fit, at)
    }

    /// MC-ND17 §4: `none` without `matched`; `fitted` while the newest revision's layers are those
    /// the transform was fitted on (or no fit is recorded); else `fitted_on_earlier_version`.
    pub fn matched_state(&self, look: &Look) -> Result<MatchedState> {
        if look.revision.matched.is_none() {
            return Ok(MatchedState::None);
        }
        let Some(fit) = self.store.look_fit(look.id, look.revision.rev)? else {
            return Ok(MatchedState::Fitted);
        };
        let fitted_on = self.store.look(look.id, Some(fit.fitted_on_look_rev))?;
        Ok(match fitted_on {
            Some(earlier) if earlier.revision.layers == look.revision.layers => {
                MatchedState::Fitted
            }
            _ => MatchedState::FittedOnEarlierVersion,
        })
    }

    /// NE10 Task 1: the template shots and rules naming the look, Settings' main and condition
    /// look (`settings` = `(main, condition)`), and how many photos name it.
    pub fn where_used(
        &self,
        id: LookId,
        settings: (Option<LookId>, Option<LookId>),
    ) -> Result<WhereUsed> {
        let usage = self.store.look_usage(id)?;
        let mut places: Vec<UsedPlace> = usage
            .template_shots
            .into_iter()
            .map(|label| UsedPlace {
                kind: UsedKind::TemplateShot,
                label,
            })
            .collect();
        places.extend(usage.rule_shots.into_iter().map(|label| UsedPlace {
            kind: UsedKind::RuleShot,
            label,
        }));
        for (named, label) in [
            (settings.0, "Settings: main look"),
            (settings.1, "Settings: condition look"),
        ] {
            if named == Some(id) {
                places.push(UsedPlace {
                    kind: UsedKind::Settings,
                    label: label.into(),
                });
            }
        }
        Ok(WhereUsed {
            places,
            photos: usage.photos,
        })
    }

    pub fn view(
        &self,
        record: LookRecord,
        settings: (Option<LookId>, Option<LookId>),
    ) -> Result<LookView> {
        Ok(LookView {
            matched: self.matched_state(&record.look)?,
            where_used: self.where_used(record.look.id, settings)?,
            reference_photo_id: record.reference_photo_id,
            look: record.look,
        })
    }

    /// `looks_list`: every look not removed, by id.
    pub fn list(&self, settings: (Option<LookId>, Option<LookId>)) -> Result<Vec<LookView>> {
        self.store
            .looks_listed()?
            .into_iter()
            .map(|record| self.view(record, settings))
            .collect()
    }

    /// The newest baseline of every camera (`baselines_list`).
    pub fn baselines(&self) -> Result<Vec<CameraBaseline>> {
        self.store.baselines_newest()
    }
}

/// MC-ND17 §4: the look's `matched` state as Settings › Looks shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchedState {
    None,
    Fitted,
    /// "Fitted on an earlier version of this look".
    FittedOnEarlierVersion,
}

impl MatchedState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Fitted => "fitted",
            Self::FittedOnEarlierVersion => "fitted_on_earlier_version",
        }
    }
}

/// What names a look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsedKind {
    TemplateShot,
    RuleShot,
    Settings,
}

impl UsedKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TemplateShot => "template_shot",
            Self::RuleShot => "rule_shot",
            Self::Settings => "settings",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsedPlace {
    pub kind: UsedKind,
    /// "Chair · Front", "Chair · Big ones · Front", "Settings: main look".
    pub label: String,
}

/// NE10 Task 1: where a look is used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhereUsed {
    pub places: Vec<UsedPlace>,
    /// How many photos name the look (pinned ones included).
    pub photos: i64,
}

impl WhereUsed {
    /// NE10 Task 2: a look named anywhere is not removed.
    pub fn in_use(&self) -> bool {
        !self.places.is_empty() || self.photos > 0
    }
}

/// One entry of Settings › Looks.
#[derive(Debug, Clone, PartialEq)]
pub struct LookView {
    /// The look with its newest revision.
    pub look: Look,
    pub matched: MatchedState,
    pub where_used: WhereUsed,
    pub reference_photo_id: Option<i64>,
}

/// MC-ND17 §1: the approved rendering the person chose (`Y`), decoded by the caller (`psm-infra`
/// and the app decode files; core never does, H3), with the SHA-256 of its file.
#[derive(Debug, Clone, PartialEq)]
pub struct ApprovedPicture {
    pub image: crate::mechanisms::match_look::RgbImage,
    pub sha256: String,
}
