//! CR11 CP (book 10G §12 rule 6): the side-by-side comparison, an editor aid. A card (a shot in a
//! set of one template) shows beside it a shot of another item type's template, as that shot's
//! set has it. Stored per card per set in `template_comparisons`; read only here (CP4): sessions,
//! placement, the current shot and the phone never see it. Reading or writing a comparison never
//! writes either template.

use std::path::PathBuf;

use crate::{
    Error, Result,
    domain::template::{CardRef, ComparisonView, Container, Template},
    mechanisms::template::{effective, entry_container, sequences},
    ports::{
        clock::Clock,
        store::{Store, StoreTx},
    },
};

pub struct TemplateComparisonsService<'a> {
    store: &'a dyn Store,
    clock: &'a dyn Clock,
    folder: PathBuf,
}

/// A card that resolves: its template, its set's name and its shot as the set has it.
struct Resolved {
    template: Template,
    set_name: String,
    shot: Container,
}

/// Why a card does not resolve (the refusal `comparison_set` gives).
enum Missing {
    Template,
    Rule,
    Container,
}

impl Missing {
    fn error(self) -> Error {
        Error::NotFound(
            match self {
                Self::Template => "template",
                Self::Rule => "rule",
                Self::Container => "container",
            }
            .into(),
        )
    }
}

impl<'a> TemplateComparisonsService<'a> {
    pub fn new(store: &'a dyn Store, clock: &'a dyn Clock, folder: PathBuf) -> Self {
        Self {
            store,
            clock,
            folder,
        }
    }

    /// One store transaction; its value.
    fn run<T>(&self, mut op: impl FnMut(&mut dyn StoreTx) -> Result<T>) -> Result<T> {
        let mut out = None;
        self.store.transaction(&mut |tx| {
            out = Some(op(tx)?);
            Ok(())
        })?;
        out.ok_or_else(|| Error::InvalidData("comparisons transaction gave nothing".into()))
    }

    /// `example_path` presented as `TemplatesService` does (the template's folder).
    fn present(&self, template_id: i64, mut container: Container) -> Container {
        container.example_path = container.example_file.as_ref().map(|file| {
            self.folder
                .join(template_id.to_string())
                .join(file)
                .to_string_lossy()
                .into_owned()
        });
        container
    }

    /// CP2: the card's shot in its set: the Original's container, or the set's shot with its
    /// effective presets (a left-out shot included, numbered `0`).
    fn resolve(
        &self,
        tx: &dyn StoreTx,
        card: &CardRef,
    ) -> Result<std::result::Result<Resolved, Missing>> {
        let template = match tx.template_by_id(card.template_id) {
            Ok(t) => t,
            Err(Error::NotFound(_)) => return Ok(Err(Missing::Template)),
            Err(e) => return Err(e),
        };
        let Some(rule_id) = card.rule_id else {
            let Some(shot) = template
                .containers
                .iter()
                .find(|c| c.id == card.container_id)
                .cloned()
            else {
                return Ok(Err(Missing::Container));
            };
            return Ok(Ok(Resolved {
                shot: self.present(template.id, shot),
                set_name: "Original".into(),
                template,
            }));
        };
        let Some(rule) = tx
            .template_rules(template.id)?
            .into_iter()
            .find(|r| r.id == rule_id)
        else {
            return Ok(Err(Missing::Rule));
        };
        let (finals, _) = sequences(&template, &rule);
        let Some(entry) = finals.iter().find(|e| e.id() == card.container_id) else {
            return Ok(Err(Missing::Container));
        };
        let shot = effective(&template, Some(&rule))
            .containers
            .into_iter()
            .find(|c| c.id == card.container_id)
            .unwrap_or_else(|| entry_container(*entry, &rule));
        // The set's name as the editor reads it: its own name, else the name written from its
        // conditions ("New set" when none was complete; older rows hold "New rule").
        let set_name = rule.name.clone().unwrap_or_else(|| {
            if rule.auto_name.is_empty() || rule.auto_name == "New rule" {
                "New set".into()
            } else {
                rule.auto_name.clone()
            }
        });
        Ok(Ok(Resolved {
            shot: self.present(template.id, shot),
            set_name,
            template,
        }))
    }

    /// CP2: the template's comparisons whose card and compared shot both resolve, in
    /// `(rule_id, container_id)` order.
    fn view(&self, tx: &dyn StoreTx, template_id: i64) -> Result<Vec<ComparisonView>> {
        let mut out = Vec::new();
        for (card, other) in tx.template_comparisons(template_id)? {
            if self.resolve(tx, &card)?.is_err() {
                continue;
            }
            let Ok(resolved) = self.resolve(tx, &other)? else {
                continue;
            };
            out.push(ComparisonView {
                card,
                other,
                other_item_type: resolved.template.item_type,
                other_set_name: resolved.set_name,
                other_shot: resolved.shot,
            });
        }
        Ok(out)
    }

    pub fn comparisons(&self, template_id: i64) -> Result<Vec<ComparisonView>> {
        self.run(|tx| self.view(tx, template_id))
    }

    /// CP1, CP2: stores `other` as the card's comparison (replacing the one it had in that set).
    pub fn comparison_set(&self, card: CardRef, other: CardRef) -> Result<Vec<ComparisonView>> {
        let now = self.clock.now_ms();
        self.run(|tx| {
            self.resolve(tx, &card)?.map_err(Missing::error)?;
            self.resolve(tx, &other)?.map_err(Missing::error)?;
            if other.template_id == card.template_id {
                return Err(Error::InvalidValue(
                    "compare with a shot of another item type".into(),
                ));
            }
            tx.template_comparison_put(&card, &other, now)?;
            self.view(tx, card.template_id)
        })
    }

    /// CP2: removes the card's comparison in that set (none → nothing).
    pub fn comparison_remove(&self, card: CardRef) -> Result<Vec<ComparisonView>> {
        self.run(|tx| {
            tx.template_comparison_delete(&card)?;
            self.view(tx, card.template_id)
        })
    }
}
