use crate::{
    Error, Result,
    domain::develop::{CameraBaseline, Look, LookRevision, RecipeLayers, SessionDevelop},
    mechanisms::develop::validate_layers,
    ports::develop::DevelopStore,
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
}
