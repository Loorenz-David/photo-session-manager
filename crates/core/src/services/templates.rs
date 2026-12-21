use crate::{
    Error, Result,
    domain::{
        composition::Shape,
        template::{Presets, Template, TemplateSummary},
    },
    mechanisms::template::type_key,
    ports::{clock::Clock, images::Imaging, store::Store},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// UCl VW.5: what a template write names, to resolve the item type it changes: a type
/// template, one of its containers, a rule (set) of it, or a rule's added shot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateRef {
    Template(i64),
    Container(i64),
    Rule(i64),
    Shot(i64),
}

pub struct TemplatesService<'a> {
    store: &'a dyn Store,
    clock: &'a dyn Clock,
    imaging: &'a dyn Imaging,
    folder: PathBuf,
}

impl<'a> TemplatesService<'a> {
    pub fn new(
        store: &'a dyn Store,
        clock: &'a dyn Clock,
        imaging: &'a dyn Imaging,
        folder: PathBuf,
    ) -> Self {
        Self {
            store,
            clock,
            imaging,
            folder,
        }
    }
    fn present(&self, mut template: Template) -> Template {
        for c in &mut template.containers {
            c.example_path = c.example_file.as_ref().map(|name| {
                self.folder
                    .join(template.id.to_string())
                    .join(name)
                    .to_string_lossy()
                    .into_owned()
            });
        }
        template
    }
    pub fn list(&self) -> Result<Vec<TemplateSummary>> {
        self.store.template_list()
    }
    pub fn get(&self, item_type: &str) -> Result<Option<Template>> {
        self.store
            .template_get(&type_key(item_type))
            .map(|v| v.map(|t| self.present(t)))
    }
    pub fn create(&self, item_type: &str) -> Result<Template> {
        let trimmed = item_type.trim();
        if trimmed.is_empty() {
            return Err(Error::InvalidValue("item type is empty".into()));
        }
        self.store
            .template_create(trimmed, &type_key(trimmed), self.clock.now_ms())
            .map(|t| self.present(t))
    }
    pub fn delete(&self, template_id: i64) -> Result<()> {
        self.store.template_delete(template_id)?;
        let folder = self.folder.join(template_id.to_string());
        if folder.exists() {
            fs::remove_dir_all(folder)?;
        }
        Ok(())
    }
    pub(crate) fn copy_example(&self, template_id: i64, source: &Path) -> Result<String> {
        let file = format!("{}.jpg", uuid::Uuid::new_v4());
        let dest = self.folder.join(template_id.to_string()).join(&file);
        match self.imaging.thumbnail(source, &dest, 1600) {
            Ok(true) => Ok(file),
            Ok(false) => Err(Error::TemplateImageUnreadable),
            Err(error) => {
                let _ = fs::remove_file(dest);
                Err(error)
            }
        }
    }
    pub fn container_add(&self, template_id: i64, source: Option<&Path>) -> Result<Template> {
        self.store.template_get_by_id(template_id)?;
        let file = source
            .map(|s| self.copy_example(template_id, s))
            .transpose()?;
        match self
            .store
            .template_container_add(template_id, file.as_deref(), self.clock.now_ms())
        {
            Ok(t) => Ok(self.present(t)),
            Err(error) => {
                if let Some(file) = file {
                    let _ = fs::remove_file(self.folder.join(template_id.to_string()).join(file));
                }
                Err(error)
            }
        }
    }
    pub fn container_example_set(&self, container_id: i64, source: &Path) -> Result<Template> {
        let (template_id, _) = self.locate(container_id)?;
        let file = self.copy_example(template_id, source)?;
        match self
            .store
            .template_container_example_set(container_id, &file, self.clock.now_ms())
        {
            Ok((t, old)) => {
                if let Some(old) = old {
                    fs::remove_file(self.folder.join(template_id.to_string()).join(old))?;
                }
                Ok(self.present(t))
            }
            Err(error) => {
                let _ = fs::remove_file(self.folder.join(template_id.to_string()).join(file));
                Err(error)
            }
        }
    }
    pub fn container_remove(&self, container_id: i64) -> Result<Template> {
        let (template_id, _) = self.locate(container_id)?;
        let (t, old) = self
            .store
            .template_container_remove(container_id, self.clock.now_ms())?;
        // OP4 (CR20): the sets' own copies of the shot go with it.
        for old in old {
            let path = self.folder.join(template_id.to_string()).join(old);
            if path.exists() {
                fs::remove_file(path)?;
            }
        }
        Ok(self.present(t))
    }
    fn locate(&self, container_id: i64) -> Result<(i64, Template)> {
        for summary in self.list()? {
            let t = self.store.template_get_by_id(summary.id)?;
            if t.containers.iter().any(|c| c.id == container_id) {
                return Ok((summary.id, t));
            }
        }
        Err(Error::NotFound("container".into()))
    }
    /// UCl VW.5: the item type (`shooting_templates.item_type`) of the template `of` belongs
    /// to; `None` when there is no such template, container, rule or shot.
    pub fn item_type_of(&self, of: TemplateRef) -> Result<Option<String>> {
        let owner = |op: &dyn Fn(&dyn crate::ports::store::StoreTx) -> Result<Option<i64>>| {
            let mut out = None;
            self.store.transaction(&mut |tx| {
                out = op(tx)?;
                Ok(())
            })?;
            Ok::<_, Error>(out)
        };
        let template_id = match of {
            TemplateRef::Template(id) => Some(id),
            TemplateRef::Container(id) => match self.locate(id) {
                Ok((template_id, _)) => Some(template_id),
                Err(Error::NotFound(_)) => None,
                Err(error) => return Err(error),
            },
            TemplateRef::Rule(id) => owner(&|tx| tx.template_rule_owner(id))?,
            TemplateRef::Shot(id) => owner(&|tx| match tx.template_rule_shot_owner(id)? {
                Some(rule) => tx.template_rule_owner(rule),
                None => Ok(None),
            })?,
        };
        let Some(template_id) = template_id else {
            return Ok(None);
        };
        match self.store.template_get_by_id(template_id) {
            Ok(template) => Ok(Some(template.item_type)),
            Err(Error::NotFound(_)) => Ok(None),
            Err(error) => Err(error),
        }
    }
    pub fn containers_reorder(&self, template_id: i64, ids: &[i64]) -> Result<Template> {
        self.store
            .template_order_set(template_id, ids, false, self.clock.now_ms())
            .map(|t| self.present(t))
    }
    pub fn shooting_order_set(&self, template_id: i64, ids: &[i64]) -> Result<Template> {
        self.store
            .template_order_set(template_id, ids, true, self.clock.now_ms())
            .map(|t| self.present(t))
    }
    pub fn container_presets_set(&self, container_id: i64, presets: Presets) -> Result<Template> {
        if presets.zoom > 80
            || presets.shape == Some(Shape::Free)
            || presets.frame_position.x > 100
            || presets.frame_position.y > 100
        {
            return Err(Error::InvalidValue("preset is out of range".into()));
        }
        self.store
            .template_container_presets_set(container_id, &presets, self.clock.now_ms())
            .map(|t| self.present(t))
    }
    /// NE6 (MC-ND9 §1, projection L7): the look the container's shot names (`None` = Settings'
    /// main look); its other presets stay. Later arrivals only (10G §7).
    pub fn container_look_set(
        &self,
        container_id: i64,
        look: Option<crate::domain::develop::LookId>,
    ) -> Result<Template> {
        self.store
            .template_container_look_set(container_id, look, self.clock.now_ms())
            .map(|t| self.present(t))
    }
    /// SC3 (10L §Domain model, SR12): the container's shot clean-up (`None` = all on, no margins);
    /// its other presets stay. A margin above 0.5 is refused (`InvalidData`, MC-SR13 §1).
    pub fn container_cleanup_set(
        &self,
        container_id: i64,
        cleanup: Option<crate::domain::studio::CleanupPreset>,
    ) -> Result<Template> {
        let cleanup = cleanup.map(|preset| preset.checked()).transpose()?;
        let mut saved = None;
        self.store.transaction(&mut |tx| {
            let template =
                tx.template_cleanup_write(container_id, cleanup.as_ref(), self.clock.now_ms())?;
            for photo_id in tx.photos_bound_to_container(container_id)? {
                crate::services::composition::check_allowance(tx, photo_id)?;
            }
            saved = Some(template);
            Ok(())
        })?;
        Ok(self.present(saved.expect("template saved")))
    }
    /// Names and describes a container; blank text (after trimming) clears it.
    pub fn container_label_set(
        &self,
        container_id: i64,
        name: &str,
        description: &str,
    ) -> Result<Template> {
        let clean = |text: &str| {
            Some(text.trim())
                .filter(|t| !t.is_empty())
                .map(str::to_owned)
        };
        let (name, description) = (clean(name), clean(description));
        if name.as_ref().is_some_and(|n| n.chars().count() > 60)
            || description
                .as_ref()
                .is_some_and(|d| d.chars().count() > 1000)
        {
            return Err(Error::InvalidValue(
                "name or description is too long".into(),
            ));
        }
        self.store
            .template_container_label_set(
                container_id,
                name.as_deref(),
                description.as_deref(),
                self.clock.now_ms(),
            )
            .map(|t| self.present(t))
    }
}
