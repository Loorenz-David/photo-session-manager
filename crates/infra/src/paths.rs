use psm_core::Result;
use std::{
    env, fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub root: PathBuf,
    pub home: PathBuf,
}

impl AppPaths {
    pub fn for_dir(path: impl AsRef<Path>) -> Self {
        Self {
            root: path.as_ref().to_path_buf(),
            home: PathBuf::from(env::var_os("HOME").unwrap_or_default()),
        }
    }

    pub fn from_env_or_default() -> Self {
        if let Some(path) = env::var_os("PSM_DATA_DIR") {
            return Self::for_dir(PathBuf::from(path));
        }
        let home = env::var_os("HOME").unwrap_or_default();
        Self::for_dir(
            PathBuf::from(home).join("Library/Application Support/com.loorenz.sessionmanager"),
        )
    }

    pub fn create(&self) -> Result<()> {
        for name in [
            "previews",
            "templates",
            "hooks",
            "spool",
            "spool/bad",
            "logs",
            "camera",
            "camera/fingerprints",
            "camera/staging",
            "quick",
            "derived",
            // SC1 (MC-SR7 §4): the app's copies of the wide plates, `plates/<set_id>/<plate_id>.<ext>`.
            "plates",
        ] {
            fs::create_dir_all(self.root.join(name))?;
        }
        if let Err(error) = fs::create_dir_all(self.root.join("backup")) {
            tracing::warn!(%error, "backup directory unavailable");
        }
        Ok(())
    }

    pub fn db(&self) -> PathBuf {
        self.root.join("session_manager.db")
    }
    pub fn settings(&self) -> PathBuf {
        self.root.join("settings.json")
    }
    pub fn spool(&self) -> PathBuf {
        self.root.join("spool")
    }
    pub fn hooks(&self) -> PathBuf {
        self.root.join("hooks")
    }
    /// QP2 (CR14): where the quick pictures are kept (`<data root>/quick/<exposure_id>.jpg`).
    pub fn quick(&self) -> PathBuf {
        self.root.join("quick")
    }
    /// NE20 (master plan §4.7, PC-8): the default app-owned capture root,
    /// `<home>/Pictures/Session Manager/Capture` (created on first use, never here).
    pub fn default_capture_root(&self) -> PathBuf {
        self.home.join("Pictures/Session Manager/Capture")
    }
    /// NE20 (plan A6): the Capture One capture root as last inspected successfully, one line
    /// (`<data root>/capture_one_root`); read without asking Capture One.
    pub fn capture_one_root_file(&self) -> PathBuf {
        self.root.join("capture_one_root")
    }
    /// SC1 (master plan §4.5): where the plates are kept (`<data root>/plates`).
    pub fn plates(&self) -> PathBuf {
        self.root.join("plates")
    }
}
