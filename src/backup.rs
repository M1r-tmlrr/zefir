
use crate::services::Start;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Default, Serialize, Deserialize)]
pub struct Backup {
    pub services: BTreeMap<String, Start>,
    pub regs: BTreeMap<String, Option<u32>>,
    #[serde(default)]
    pub strs: BTreeMap<String, Option<String>>,
    pub tasks: BTreeMap<String, bool>,
    pub startup: BTreeMap<String, bool>,
}

pub fn dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("Zefir")
}

fn file() -> PathBuf {
    dir().join("yedek.json")
}

impl Backup {
    pub fn load() -> Self {
        std::fs::read(file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = std::fs::create_dir_all(dir());
        if let Ok(b) = serde_json::to_vec_pretty(self) {
            let _ = std::fs::write(file(), b);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.services.is_empty() && self.regs.is_empty() && self.strs.is_empty() && self.tasks.is_empty() && self.startup.is_empty()
    }

    pub fn len(&self) -> usize {
        self.services.len() + self.regs.len() + self.strs.len() + self.tasks.len() + self.startup.len()
    }
}
