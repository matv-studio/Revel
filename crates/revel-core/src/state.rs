//! État persistant de l'application (sites récents, hébergements, réglages).
//! Aucun secret ici : les mots de passe sont dans le trousseau du système.

use revel_protocol::{AppSettings, HostingProfile, RecentSite};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const FILE: &str = "revel-state.json";

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    #[serde(skip)]
    path: PathBuf,
    #[serde(default)]
    pub settings: AppSettings,
    #[serde(default)]
    pub recents: Vec<RecentSite>,
    /// Chemin du site -> hébergements.
    #[serde(default)]
    pub profiles: BTreeMap<String, Vec<HostingProfile>>,
    /// Identifiant du compte GitHub connecté (le jeton est dans le trousseau).
    #[serde(default)]
    pub github_login: Option<String>,
    /// Langues de traduction livrées avec l'application et retirées par l'utilisateur (D-36).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub translate_off: Vec<String>,
    /// Chemin du site -> hébergement -> dernière publication (5.1).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub published: BTreeMap<String, BTreeMap<String, PublishRecord>>,
    /// Site de démonstration déjà créé, ou à ne pas créer (Revel déjà utilisé, D-215).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub demo_done: bool,
}

/// Dernière publication sur un hébergement : date, adresse, empreinte de ce qui a été publié.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PublishRecord {
    /// Millisecondes depuis 1970.
    pub at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    pub snapshot: revel_project::Snapshot,
}

impl State {
    /// Dossier de l'état (vignettes des sites à côté).
    pub fn dir(&self) -> Option<&Path> {
        self.path.parent().filter(|d| !d.as_os_str().is_empty())
    }

    /// État relu. Un fichier illisible n'est jamais remplacé en silence (D-221) : il est d'abord
    /// copié à côté (`revel-state.json.illisible-<date>`), puis chaque partie lisible est reprise
    /// une à une (sites, hébergements, compte, réglages) ; seules les parties illisibles repartent
    /// de zéro.
    pub fn load(dir: &Path) -> Self {
        let path = dir.join(FILE);
        let mut s = match std::fs::read_to_string(&path) {
            Ok(t) => match serde_json::from_str::<State>(&t) {
                Ok(s) => s,
                Err(_) => {
                    let keep = path.with_extension(format!(
                        "json.illisible-{}",
                        chrono::Utc::now().format("%Y%m%d-%H%M%S")
                    ));
                    let _ = std::fs::copy(&path, &keep);
                    Self::salvage(&t)
                }
            },
            Err(_) => State::default(),
        };
        s.path = path;
        s.settings = std::mem::take(&mut s.settings).upgraded();
        s
    }

    /// Parties lisibles d'un état abîmé ou d'une autre version : champ par champ, et pour les
    /// listes, élément par élément.
    fn salvage(text: &str) -> Self {
        let mut s = State::default();
        let Ok(serde_json::Value::Object(v)) = serde_json::from_str::<serde_json::Value>(text)
        else {
            return s;
        };
        fn field<T: serde::de::DeserializeOwned>(
            v: &serde_json::Map<String, serde_json::Value>,
            k: &str,
        ) -> Option<T> {
            v.get(k)
                .cloned()
                .and_then(|x| serde_json::from_value(x).ok())
        }
        fn items<T: serde::de::DeserializeOwned>(x: &serde_json::Value) -> Vec<T> {
            x.as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|i| serde_json::from_value(i.clone()).ok())
                        .collect()
                })
                .unwrap_or_default()
        }
        if let Some(x) = field(&v, "settings") {
            s.settings = x;
        }
        if let Some(r) = v.get("recents") {
            s.recents = items(r);
        }
        if let Some(serde_json::Value::Object(m)) = v.get("profiles") {
            s.profiles = m.iter().map(|(k, x)| (k.clone(), items(x))).collect();
        }
        s.github_login = field(&v, "github_login").unwrap_or_default();
        s.translate_off = field(&v, "translate_off").unwrap_or_default();
        s.published = field(&v, "published").unwrap_or_default();
        s.demo_done = field(&v, "demo_done").unwrap_or_default();
        s
    }

    pub fn save(&self) {
        if self.path.as_os_str().is_empty() {
            return;
        }
        if let Some(d) = self.path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if let Ok(t) = serde_json::to_string_pretty(self) {
            let tmp = self.path.with_extension("json.tmp");
            if std::fs::write(&tmp, t).is_ok() {
                let _ = std::fs::rename(&tmp, &self.path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// État d'une autre version (un hébergement inconnu, un réglage d'un autre type) : copie
    /// gardée à côté, sites et hébergements lisibles repris, compte gardé.
    #[test]
    fn etat_illisible_repris_et_garde() {
        let d = tempfile::tempdir().unwrap();
        let text = r#"{
          "settings": {"theme": 42},
          "recents": [{"path": "/sites/a", "name": "A", "opened_at": "2026-12-01T10:00:00Z"}, {"oops": true}],
          "profiles": {"/sites/a": [{"id": "h1", "name": "GitHub", "environment": "production",
              "target": {"kind": "github_pages", "repo": "o/a", "branch": "main"}},
              {"id": "h2", "name": "?", "environment": "production", "target": {"kind": "inconnu"}}]},
          "github_login": "octo"
        }"#;
        std::fs::write(d.path().join(FILE), text).unwrap();
        let s = State::load(d.path());
        assert_eq!(s.github_login.as_deref(), Some("octo"));
        let kept = std::fs::read_dir(d.path()).unwrap().flatten().any(|e| {
            e.file_name()
                .to_string_lossy()
                .starts_with("revel-state.json.illisible-")
        });
        assert!(kept, "copie du fichier illisible gardée");
        assert_eq!(
            s.profiles.get("/sites/a").map(Vec::len),
            Some(1),
            "{:?}",
            s.profiles
        );
        assert_eq!(s.recents.len(), 1);
    }
}
