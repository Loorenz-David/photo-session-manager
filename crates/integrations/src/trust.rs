//! UCi (book 08A §7B, 08B MC-A10 amended): the owner's trusted fields and texts, read live from
//! `settings.json` (`research.trusted_keys`, `writer.trusted_keys`) at each call, as
//! `SettingsStockDefaults` reads the stock defaults.

use psm_core::{mechanisms::review::TrustedKeys, ports::trust::TrustSource};
use psm_infra::{paths::AppPaths, settings_file::Settings};
use psm_research::{config::ResearchSettings, writer::config::WriterSettings};

pub struct SettingsTrust {
    pub paths: AppPaths,
}

impl TrustSource for SettingsTrust {
    /// The trust in force now; an unreadable settings file trusts nothing.
    fn trusted(&self) -> TrustedKeys {
        match Settings::open(&self.paths) {
            Ok(file) => psm_research::trust::trusted_keys(
                &ResearchSettings::from_slot(file.research.as_ref()),
                &WriterSettings::from_slot(file.writer.as_ref()),
            ),
            Err(error) => {
                tracing::warn!(%error, "trusted fields not read; nothing trusted");
                TrustedKeys::default()
            }
        }
    }
}
