//! SigmaOS ide-manager — IDE and editor configuration.
//!
//! Manages installed IDEs/editors, default editor settings, project
//! templates, and editor extensions with JSON persistence.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum IdeError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("IDE not found: {0}")]
    IdeNotFound(String),
}

/// IDE type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum IdeType {
    VsCode,
    Vim,
    Neovim,
    Emacs,
    Jetbrains,
    Sublime,
    Atom,
    Other,
}

/// IDE/editor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ide {
    /// IDE ID.
    pub id: String,
    /// IDE type.
    pub kind: IdeType,
    /// IDE name.
    pub name: String,
    /// Executable path.
    pub path: PathBuf,
    /// Enabled.
    pub enabled: bool,
    /// Config directory.
    pub config_dir: Option<PathBuf>,
}

/// Project template.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Template {
    /// Template ID.
    pub id: String,
    /// Template name.
    pub name: String,
    /// Language.
    pub language: String,
    /// Template path.
    pub path: PathBuf,
}

/// IDE manager state.
pub struct IdeManager {
    /// IDEs.
    pub ides: HashMap<String, Ide>,
    /// Default IDE ID.
    pub default_ide: Option<String>,
    /// Project templates.
    pub templates: Vec<Template>,
    /// File associations (extension -> IDE ID).
    pub file_associations: HashMap<String, String>,
    /// State file path.
    pub state_path: PathBuf,
}

impl IdeManager {
    pub fn new(state_path: PathBuf) -> Result<Self, IdeError> {
        let mut ides = HashMap::new();
        let mut default_ide = None;
        let mut templates = Vec::new();
        let mut file_associations = HashMap::new();

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                ides: Vec<Ide>,
                default_ide: Option<String>,
                templates: Vec<Template>,
                file_associations: HashMap<String, String>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for i in p.ides {
                    ides.insert(i.id.clone(), i);
                }
                default_ide = p.default_ide;
                templates = p.templates;
                file_associations = p.file_associations;
            }
        }

        Ok(Self {
            ides,
            default_ide,
            templates,
            file_associations,
            state_path,
        })
    }

    pub fn save(&self) -> Result<(), IdeError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            ides: Vec<&'a Ide>,
            default_ide: &'a Option<String>,
            templates: &'a [Template],
            file_associations: &'a HashMap<String, String>,
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            ides: self.ides.values().collect(),
            default_ide: &self.default_ide,
            templates: &self.templates,
            file_associations: &self.file_associations,
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    pub fn add_ide(&mut self, ide: Ide) {
        self.ides.insert(ide.id.clone(), ide);
    }

    pub fn remove_ide(&mut self, id: &str) -> Result<(), IdeError> {
        self.ides
            .remove(id)
            .ok_or_else(|| IdeError::IdeNotFound(id.to_string()))?;
        if self.default_ide.as_ref() == Some(&id.to_string()) {
            self.default_ide = None;
        }
        self.file_associations.retain(|_, ide_id| ide_id != id);
        Ok(())
    }

    pub fn set_default_ide(&mut self, id: &str) -> Result<(), IdeError> {
        if !self.ides.contains_key(id) {
            return Err(IdeError::IdeNotFound(id.to_string()));
        }
        self.default_ide = Some(id.to_string());
        Ok(())
    }

    pub fn add_template(&mut self, template: Template) {
        self.templates.push(template);
    }

    pub fn remove_template(&mut self, id: &str) {
        self.templates.retain(|t| t.id != id);
    }

    pub fn set_file_association(&mut self, extension: String, ide_id: String) {
        self.file_associations.insert(extension, ide_id);
    }

    pub fn get_ide(&self, id: &str) -> Option<&Ide> {
        self.ides.get(id)
    }

    pub fn get_ide_for_extension(&self, extension: &str) -> Option<&Ide> {
        self.file_associations
            .get(extension)
            .and_then(|id| self.ides.get(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("ide-manager.json");
        let mgr = IdeManager::new(path).unwrap();
        assert_eq!(mgr.ides.len(), 0);
    }

    #[test]
    fn test_add_ide() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("ide-manager.json");
        let mut mgr = IdeManager::new(path).unwrap();
        let ide = Ide {
            id: "vscode".to_string(),
            kind: IdeType::VsCode,
            name: "VS Code".to_string(),
            path: PathBuf::from("/usr/bin/code"),
            enabled: true,
            config_dir: Some(PathBuf::from("/home/user/.config/Code")),
        };
        mgr.add_ide(ide);
        assert_eq!(mgr.ides.len(), 1);
    }

    #[test]
    fn test_set_default() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("ide-manager.json");
        let mut mgr = IdeManager::new(path).unwrap();
        mgr.add_ide(Ide {
            id: "vscode".to_string(),
            kind: IdeType::VsCode,
            name: "VS Code".to_string(),
            path: PathBuf::from("/usr/bin/code"),
            enabled: true,
            config_dir: None,
        });
        mgr.set_default_ide("vscode").unwrap();
        assert_eq!(mgr.default_ide, Some("vscode".to_string()));
    }

    #[test]
    fn test_file_association() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("ide-manager.json");
        let mut mgr = IdeManager::new(path).unwrap();
        mgr.set_file_association("rs".to_string(), "vscode".to_string());
        assert_eq!(mgr.file_associations.get("rs"), Some(&"vscode".to_string()));
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("ide-manager.json");
        let mut mgr = IdeManager::new(path.clone()).unwrap();
        mgr.add_ide(Ide {
            id: "vscode".to_string(),
            kind: IdeType::VsCode,
            name: "VS Code".to_string(),
            path: PathBuf::from("/usr/bin/code"),
            enabled: true,
            config_dir: None,
        });
        mgr.save().unwrap();
        let loaded = IdeManager::new(path).unwrap();
        assert_eq!(loaded.ides.len(), 1);
    }
}
