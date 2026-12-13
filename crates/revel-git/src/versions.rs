//! Versions d'un site (3.10, D-25) : le dossier du site est un dépôt Git ordinaire. Une version
//! est un enregistrement (commit) de tous ses fichiers ; on compare une version au site actuel,
//! fichier par fichier, et on la restaure sans réécrire l'historique (nouvelle version qui
//! reprend ses fichiers, l'état précédent étant enregistré d'abord).
//!
//! Synchronisation avec le dépôt distant (`origin`, GitHub) : récupérer les versions faites
//! ailleurs (Pages CMS), en avance rapide ou par fusion sans conflit, puis envoyer celles du site
//! (avance rapide seulement : rien n'est écrasé en ligne).
//!
//! Synchronisation automatique (D-108) : [`incoming`] regarde, sans rien télécharger, si le dépôt
//! commun a une version nouvelle ; [`receive`] la reçoit sans enregistrer de version (les
//! changements en cours du site restent en cours, fusionnés par endroit avec ceux reçus) ;
//! [`send`] envoie les versions enregistrées qui ne l'ont pas encore été.

use crate::GitError;
use crate::publish::{callbacks, proxy};
use git2::{
    BranchType, Delta, DiffOptions, FetchOptions, IndexAddOption, Oid, PushOptions, Repository,
    Signature, Sort, StatusOptions,
};
use std::path::Path;

/// Lignes ajoutées au `.gitignore` d'un site dont les versions sont activées par Revel.
pub const IGNORE: &str = ".revel/\n_site/\nnode_modules/\n.DS_Store\nThumbs.db\n";

/// État du dépôt d'un site.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    /// Branche courante (`main`).
    pub branch: String,
    /// Dernière version, `None` pour un dépôt sans version.
    pub head: Option<String>,
    /// Fichiers modifiés, ajoutés ou supprimés depuis la dernière version.
    pub changes: usize,
    /// Adresse du dépôt distant (`origin`).
    pub remote: Option<String>,
    /// Versions locales pas encore envoyées, versions en ligne pas encore récupérées (selon la
    /// dernière récupération).
    pub ahead: usize,
    pub behind: usize,
}

/// Version (enregistrement) du site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    pub id: String,
    pub message: String,
    pub author: String,
    pub email: String,
    /// Secondes depuis 1970.
    pub time: i64,
    /// Fichiers changés par rapport à la version précédente.
    pub files: usize,
    /// Version récupérée du dépôt distant mais faite ailleurs (Pages CMS, autre poste) : son
    /// auteur n'est pas celui des versions locales.
    pub merge: bool,
}

/// Nature du changement d'un fichier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Added,
    Modified,
    Deleted,
    Renamed,
}

/// Fichier changé entre une version et le site actuel (ou la version précédente).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    pub path: String,
    pub change: Change,
}

/// Ligne d'une comparaison : `+` ajoutée, `-` retirée, ` ` inchangée (contexte).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub kind: char,
    pub old: Option<u32>,
    pub new: Option<u32>,
    pub text: String,
}

/// Résultat d'une synchronisation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncReport {
    /// Versions récupérées du dépôt distant.
    pub pulled: usize,
    /// Versions envoyées.
    pub pushed: usize,
    /// Fusion nécessaire (versions faites des deux côtés), réussie.
    pub merged: bool,
    /// Fichiers en conflit : rien n'a été changé, à régler (garder l'une des deux versions).
    pub conflicts: Vec<String>,
    /// Endroits du document de site (fichiers JSON) modifiés des deux côtés, à choisir un par
    /// un (D-89) ; leurs fichiers figurent aussi dans `conflicts`.
    pub items: Vec<ItemConflict>,
}

/// Résultat d'une réception automatique (D-108).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReceiveReport {
    /// Versions reçues.
    pub pulled: usize,
    /// Auteurs des versions reçues.
    pub authors: Vec<String>,
    /// Fichiers changés par les versions reçues.
    pub files: Vec<String>,
    /// Le site a des versions que le dépôt commun n'a pas, et inversement : synchronisation
    /// complète nécessaire (fusion enregistrée comme version) ; rien n'a été changé.
    pub diverged: bool,
    /// Fichiers modifiés des deux côtés (changements en cours et versions reçues) : rien n'a
    /// été changé.
    pub conflicts: Vec<String>,
    pub items: Vec<ItemConflict>,
}

/// Endroit d'un fichier JSON modifié des deux côtés (D-89).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemConflict {
    pub file: String,
    /// Chemin dans le document (`/pages/@index/body/@a1b2/children/#0/text`).
    pub id: String,
    /// Aperçus : version locale, version récupérée (`None` : retirée).
    pub ours: Option<String>,
    pub theirs: Option<String>,
}

/// Aperçu court d'une valeur du document.
fn preview(v: &Option<serde_json::Value>) -> Option<String> {
    use serde_json::Value;
    let v = v.as_ref()?;
    let s = match v {
        Value::String(s) => s.clone(),
        Value::Object(o) => {
            if let Some(t) = o.get("text").and_then(Value::as_str) {
                t.to_string()
            } else if let Some(t) = o.get("tag").and_then(Value::as_str) {
                format!("<{t}>")
            } else {
                v.to_string()
            }
        }
        other => other.to_string(),
    };
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(if s.chars().count() > 140 {
        format!("{}…", s.chars().take(140).collect::<String>())
    } else {
        s
    })
}

/// Fusion à trois des fichiers JSON en conflit dans `idx` (D-89). `choice(fichier, chemin)` :
/// version locale (`Some(true)`), récupérée (`Some(false)`) ou à choisir (`None`). Les fichiers
/// fusionnés entièrement sortent des conflits ; renvoie les endroits restant à choisir.
fn merge_json_conflicts(
    repo: &Repository,
    idx: &mut git2::Index,
    choice: &dyn Fn(&str, &str) -> Option<bool>,
) -> Result<Vec<ItemConflict>, GitError> {
    let entries: Vec<git2::IndexConflict> = idx.conflicts()?.filter_map(|c| c.ok()).collect();
    let mut items = Vec::new();
    for c in entries {
        let (Some(a), Some(o), Some(t)) = (&c.ancestor, &c.our, &c.their) else {
            continue;
        };
        let path = String::from_utf8_lossy(&o.path).to_string();
        if !path.ends_with(".json") {
            continue;
        }
        let parse = |id: git2::Oid| -> Option<serde_json::Value> {
            serde_json::from_slice(repo.find_blob(id).ok()?.content()).ok()
        };
        let (Some(av), Some(ov), Some(tv)) = (parse(a.id), parse(o.id), parse(t.id)) else {
            continue;
        };
        let (merged, conflicts) = crate::merge::merge3(&av, &ov, &tv, &|id| choice(&path, id));
        if !conflicts.is_empty() {
            items.extend(conflicts.into_iter().map(|c| ItemConflict {
                file: path.clone(),
                id: crate::merge::path_id(&c.path),
                ours: preview(&c.ours),
                theirs: preview(&c.theirs),
            }));
            continue;
        }
        // Même mise en forme que l'écriture du document par Revel.
        let text = serde_json::to_string_pretty(&merged)
            .map_err(|e| GitError::Rejected(e.to_string()))?
            + "\n";
        idx.conflict_remove(Path::new(&path))?;
        // Index de fusion en mémoire : contenu écrit dans le dépôt, puis entrée ajoutée.
        let id = repo.blob(text.as_bytes())?;
        idx.add(&entry(o.mode, text.len(), id, o.path.clone()))?;
    }
    Ok(items)
}

/// Entrée d'index d'un contenu déjà écrit dans le dépôt.
fn entry(mode: u32, size: usize, id: git2::Oid, path: Vec<u8>) -> git2::IndexEntry {
    git2::IndexEntry {
        ctime: git2::IndexTime::new(0, 0),
        mtime: git2::IndexTime::new(0, 0),
        dev: 0,
        ino: 0,
        mode,
        uid: 0,
        gid: 0,
        file_size: size as u32,
        id,
        flags: 0,
        flags_extended: 0,
        path,
    }
}

/// Le dossier est un dépôt Git (racine).
pub fn is_repo(dir: &Path) -> bool {
    Repository::open(dir).is_ok_and(|r| {
        r.workdir()
            .is_some_and(|w| w.canonicalize().ok() == dir.canonicalize().ok())
    })
}

fn open(dir: &Path) -> Result<Repository, GitError> {
    Ok(Repository::open(dir)?)
}

/// Auteur des versions : celui réglé pour le dépôt, sinon celui donné.
fn signature<'a>(repo: &Repository, name: &str, email: &str) -> Result<Signature<'a>, GitError> {
    match repo.signature() {
        Ok(s) => Ok(s.to_owned()),
        Err(_) => Ok(Signature::now(name, email)?),
    }
}

fn head_commit(repo: &Repository) -> Option<git2::Commit<'_>> {
    repo.head().ok()?.peel_to_commit().ok()
}

fn branch_name(repo: &Repository) -> String {
    repo.head()
        .ok()
        .and_then(|h| h.shorthand().ok().map(str::to_string))
        .or_else(|| {
            // Dépôt sans version : branche indiquée par HEAD.
            repo.find_reference("HEAD")
                .ok()
                .and_then(|r| r.symbolic_target().ok().flatten().map(str::to_string))
                .map(|t| t.trim_start_matches("refs/heads/").to_string())
        })
        .unwrap_or_else(|| "main".into())
}

/// Fichiers changés depuis la dernière version (non ignorés).
fn change_count(repo: &Repository) -> Result<usize, GitError> {
    let mut o = StatusOptions::new();
    o.include_untracked(true)
        .recurse_untracked_dirs(true)
        .include_ignored(false);
    Ok(repo
        .statuses(Some(&mut o))?
        .iter()
        .filter(|s| !s.status().is_empty() && !s.status().is_ignored())
        .count())
}

/// État du dépôt d'un site.
pub fn status(dir: &Path) -> Result<Status, GitError> {
    let repo = open(dir)?;
    let branch = branch_name(&repo);
    let head = head_commit(&repo).map(|c| c.id().to_string());
    let remote = repo
        .find_remote("origin")
        .ok()
        .and_then(|r| r.url().ok().map(str::to_string));
    let (mut ahead, mut behind) = (0, 0);
    if let (Some(h), Ok(up)) = (
        head_commit(&repo).map(|c| c.id()),
        repo.find_reference(&format!("refs/remotes/origin/{branch}")),
    ) && let Some(u) = up.target()
    {
        (ahead, behind) = repo.graph_ahead_behind(h, u)?;
    }
    Ok(Status {
        branch,
        head,
        changes: change_count(&repo)?,
        remote,
        ahead,
        behind,
    })
}

/// Active les versions d'un site : dépôt créé, fichiers de travail de Revel ignorés, première
/// version enregistrée.
pub fn init(dir: &Path, name: &str, email: &str, message: &str) -> Result<Version, GitError> {
    if is_repo(dir) {
        return Err(GitError::Rejected("le site a déjà des versions".into()));
    }
    let mut o = git2::RepositoryInitOptions::new();
    o.initial_head("main");
    let repo = Repository::init_opts(dir, &o)?;
    // Fichiers gardés tels que Revel et Pages CMS les écrivent (fins de ligne `\n`), même si
    // Git convertit les fins de ligne sur cet ordinateur (`core.autocrlf`, réglage courant sous
    // Windows) : une version restaurée ou reçue ne change pas les fichiers du site.
    repo.config()?.set_bool("core.autocrlf", false)?;
    let gi = dir.join(".gitignore");
    let old = std::fs::read_to_string(&gi).unwrap_or_default();
    let missing: String = IGNORE
        .lines()
        .filter(|l| !old.lines().any(|o| o.trim() == *l))
        .map(|l| format!("{l}\n"))
        .collect();
    if !missing.is_empty() {
        let sep = if old.is_empty() || old.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        std::fs::write(&gi, format!("{old}{sep}{missing}"))?;
    }
    save(dir, name, email, message)?
        .ok_or_else(|| GitError::Rejected("aucun fichier à enregistrer".into()))
}

/// Dossier de travail de Revel (`.revel/` : caches d'images, corbeille) ignoré par le dépôt :
/// ajouté au `.gitignore` s'il n'y est pas.
fn ensure_ignored(dir: &Path) -> Result<(), GitError> {
    let gi = dir.join(".gitignore");
    let old = std::fs::read_to_string(&gi).unwrap_or_default();
    if old
        .lines()
        .any(|l| matches!(l.trim(), ".revel" | ".revel/" | "/.revel" | "/.revel/"))
    {
        return Ok(());
    }
    let sep = if old.is_empty() || old.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    std::fs::write(&gi, format!("{old}{sep}.revel/\n"))?;
    Ok(())
}

/// Enregistre une version de tous les fichiers du site ; `None` : rien n'a changé.
pub fn save(
    dir: &Path,
    name: &str,
    email: &str,
    message: &str,
) -> Result<Option<Version>, GitError> {
    ensure_ignored(dir)?;
    let repo = open(dir)?;
    let mut index = repo.index()?;
    index.add_all(["*"].iter(), IndexAddOption::DEFAULT, None)?;
    index.update_all(["*"].iter(), None)?;
    index.write()?;
    let tree_id = index.write_tree()?;
    let parent = head_commit(&repo);
    if parent.as_ref().is_some_and(|p| p.tree_id() == tree_id) {
        return Ok(None);
    }
    let tree = repo.find_tree(tree_id)?;
    let sig = signature(&repo, name, email)?;
    let parents: Vec<&git2::Commit> = parent.iter().collect();
    let id = repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &parents)?;
    version(&repo, id).map(Some)
}

fn version(repo: &Repository, id: Oid) -> Result<Version, GitError> {
    let c = repo.find_commit(id)?;
    let tree = c.tree()?;
    let parent_tree = c.parent(0).ok().and_then(|p| p.tree().ok());
    let diff = repo.diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), None)?;
    let a = c.author();
    Ok(Version {
        id: id.to_string(),
        message: c.message().unwrap_or_default().trim().to_string(),
        author: a.name().unwrap_or_default().to_string(),
        email: a.email().unwrap_or_default().to_string(),
        time: c.time().seconds(),
        files: diff.deltas().len(),
        merge: c.parent_count() > 1,
    })
}

/// Versions du site, de la plus récente à la plus ancienne (au plus `limit`).
pub fn history(dir: &Path, limit: usize) -> Result<Vec<Version>, GitError> {
    let repo = open(dir)?;
    let Some(head) = head_commit(&repo) else {
        return Ok(Vec::new());
    };
    let mut walk = repo.revwalk()?;
    walk.set_sorting(Sort::TOPOLOGICAL | Sort::TIME)?;
    walk.push(head.id())?;
    walk.take(limit).map(|id| version(&repo, id?)).collect()
}

fn change_of(d: Delta) -> Option<Change> {
    match d {
        Delta::Added | Delta::Untracked | Delta::Copied => Some(Change::Added),
        Delta::Modified | Delta::Typechange => Some(Change::Modified),
        Delta::Deleted => Some(Change::Deleted),
        Delta::Renamed => Some(Change::Renamed),
        _ => None,
    }
}

fn workdir_diff<'r>(
    repo: &'r Repository,
    id: Option<&str>,
    path: Option<&str>,
) -> Result<git2::Diff<'r>, GitError> {
    let tree = match id {
        Some(i) => Some(repo.find_commit(Oid::from_str(i)?)?.tree()?),
        None => head_commit(repo).map(|c| c.tree()).transpose()?,
    };
    let mut o = DiffOptions::new();
    o.include_untracked(true)
        .recurse_untracked_dirs(true)
        .show_untracked_content(true);
    if let Some(p) = path {
        o.pathspec(p).disable_pathspec_match(true);
    }
    Ok(repo.diff_tree_to_workdir_with_index(tree.as_ref(), Some(&mut o))?)
}

/// Fichiers qui diffèrent entre une version (`None` : la dernière) et le site actuel.
pub fn changes(dir: &Path, id: Option<&str>) -> Result<Vec<FileChange>, GitError> {
    let repo = open(dir)?;
    let diff = workdir_diff(&repo, id, None)?;
    let mut out: Vec<FileChange> = diff
        .deltas()
        .filter_map(|d| {
            let change = change_of(d.status())?;
            let file = if change == Change::Deleted {
                d.old_file()
            } else {
                d.new_file()
            };
            Some(FileChange {
                path: file.path()?.to_string_lossy().replace('\\', "/"),
                change,
            })
        })
        .collect();
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

/// Fichiers changés par une version (par rapport à la précédente).
pub fn version_changes(dir: &Path, id: &str) -> Result<Vec<FileChange>, GitError> {
    let repo = open(dir)?;
    let c = repo.find_commit(Oid::from_str(id)?)?;
    let tree = c.tree()?;
    let parent_tree = c.parent(0).ok().and_then(|p| p.tree().ok());
    let diff = repo.diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), None)?;
    let mut out: Vec<FileChange> = diff
        .deltas()
        .filter_map(|d| {
            let change = change_of(d.status())?;
            let file = if change == Change::Deleted {
                d.old_file()
            } else {
                d.new_file()
            };
            Some(FileChange {
                path: file.path()?.to_string_lossy().replace('\\', "/"),
                change,
            })
        })
        .collect();
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

/// Comparaison d'un fichier entre une version et le site actuel, ligne par ligne (3 lignes de
/// contexte) ; `None` : fichier binaire.
pub fn file_diff(dir: &Path, id: Option<&str>, path: &str) -> Result<Option<Vec<Line>>, GitError> {
    let repo = open(dir)?;
    let diff = workdir_diff(&repo, id, Some(path))?;
    diff_lines(&diff)
}

/// Lignes d'une comparaison (fichier binaire : `None`).
fn diff_lines(diff: &git2::Diff<'_>) -> Result<Option<Vec<Line>>, GitError> {
    let mut lines = Vec::new();
    let mut binary = false;
    diff.foreach(
        &mut |_, _| true,
        Some(&mut |_, _| {
            binary = true;
            true
        }),
        None,
        Some(&mut |_, _, l| {
            let kind = l.origin();
            if matches!(kind, '+' | '-' | ' ') {
                lines.push(Line {
                    kind,
                    old: l.old_lineno(),
                    new: l.new_lineno(),
                    text: String::from_utf8_lossy(l.content())
                        .trim_end_matches(['\n', '\r'])
                        .to_string(),
                });
            }
            true
        }),
    )?;
    Ok((!binary).then_some(lines))
}

/// Ce qu'une version a changé dans un fichier (par rapport à la version précédente).
pub fn version_file_diff(dir: &Path, id: &str, path: &str) -> Result<Option<Vec<Line>>, GitError> {
    let repo = open(dir)?;
    let c = repo.find_commit(Oid::from_str(id)?)?;
    let tree = c.tree()?;
    let parent_tree = c.parent(0).ok().and_then(|p| p.tree().ok());
    let mut o = DiffOptions::new();
    o.pathspec(path).disable_pathspec_match(true);
    let diff = repo.diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), Some(&mut o))?;
    diff_lines(&diff)
}

/// Contenu d'un fichier dans une version (`None` : la dernière ; `parent` : la version qui la
/// précède) ; `None` : fichier absent de cette version (ou version sans parent).
pub fn file_at(
    dir: &Path,
    id: Option<&str>,
    parent: bool,
    path: &str,
) -> Result<Option<Vec<u8>>, GitError> {
    let repo = open(dir)?;
    let commit = match id {
        Some(i) => Some(repo.find_commit(Oid::from_str(i)?)?),
        None => head_commit(&repo),
    };
    let commit = match (commit, parent) {
        (Some(c), true) => c.parent(0).ok(),
        (c, _) => c,
    };
    let Some(c) = commit else {
        return Ok(None);
    };
    let tree = c.tree()?;
    let Ok(entry) = tree.get_path(Path::new(path)) else {
        return Ok(None);
    };
    let obj = entry.to_object(&repo)?;
    Ok(obj.as_blob().map(|b| b.content().to_vec()))
}

/// Dépôt distant (`origin`) ajouté ou changé ; vide : retiré.
pub fn set_remote(dir: &Path, url: &str) -> Result<(), GitError> {
    let repo = open(dir)?;
    let url = url.trim();
    if url.is_empty() {
        if repo.find_remote("origin").is_ok() {
            repo.remote_delete("origin")?;
        }
        return Ok(());
    }
    if repo.find_remote("origin").is_ok() {
        repo.remote_set_url("origin", url)?;
    } else {
        repo.remote("origin", url)?;
    }
    Ok(())
}

/// Dépôt GitHub (`proprietaire/depot`) et branche des versions du site, si son dépôt distant
/// (`origin`) est sur GitHub. Sert à publier dans `docs/` la branche qui porte les sources (D-221).
pub fn github_origin(dir: &Path) -> Option<(String, String)> {
    let repo = open(dir).ok()?;
    let url = repo.find_remote("origin").ok()?.url().ok()?.to_string();
    let full = github_full_name(&url)?;
    Some((full, branch_name(&repo)))
}

/// `proprietaire/depot` d'une adresse GitHub (https ou ssh), sans `.git`.
pub fn github_full_name(url: &str) -> Option<String> {
    let u = url.trim();
    let rest = u
        .strip_prefix("https://github.com/")
        .or_else(|| u.strip_prefix("http://github.com/"))
        .or_else(|| u.strip_prefix("git@github.com:"))
        .or_else(|| u.strip_prefix("ssh://git@github.com/"))?;
    // Adresse avec un jeton (`https://x-access-token:…@github.com/…`) : non reconnue, voulu.
    let rest = rest.trim_end_matches('/');
    let rest = rest.strip_suffix(".git").unwrap_or(rest);
    let (owner, name) = rest.split_once('/')?;
    (!owner.is_empty() && !name.is_empty() && !name.contains('/'))
        .then(|| format!("{owner}/{name}"))
}

/// Dossier contenant un dépôt sans copie de travail (dépôt central).
pub fn is_bare(dir: &Path) -> bool {
    Repository::open_bare(dir).is_ok_and(|r| r.is_bare())
}

/// Dépôt central dans un dossier partagé (NAS, réseau local, D-89) : dépôt sans copie de
/// travail, branche du site (`branch`), créé s'il n'existe pas.
pub fn init_shared(dir: &Path, branch: &str) -> Result<(), GitError> {
    if is_bare(dir) {
        return Ok(());
    }
    std::fs::create_dir_all(dir)
        .map_err(|e| GitError::Rejected(format!("{} : {e}", dir.display())))?;
    let repo = Repository::init_bare(dir)?;
    repo.set_head(&format!("refs/heads/{branch}"))?;
    Ok(())
}

/// Restaure les fichiers d'une version : l'état actuel est d'abord enregistré (s'il a changé),
/// puis les fichiers de la version remis en place et enregistrés comme nouvelle version.
pub fn restore(
    dir: &Path,
    id: &str,
    name: &str,
    email: &str,
    before: &str,
    message: &str,
) -> Result<Option<Version>, GitError> {
    save(dir, name, email, before)?;
    let repo = open(dir)?;
    let target = repo.find_commit(Oid::from_str(id)?)?;
    let mut co = git2::build::CheckoutBuilder::new();
    co.force().remove_untracked(true);
    repo.checkout_tree(target.as_object(), Some(&mut co))?;
    // L'index suit les fichiers restaurés ; HEAD reste sur la dernière version.
    save(dir, name, email, message)
}

/// Branche distante récupérée (`refs/remotes/origin/<branche>`).
fn fetch(repo: &Repository, branch: &str, token: Option<&str>) -> Result<Option<Oid>, GitError> {
    let mut remote = repo.find_remote("origin")?;
    let mut fo = FetchOptions::new();
    fo.remote_callbacks(callbacks(token));
    fo.proxy_options(proxy());
    fo.download_tags(git2::AutotagOption::None);
    let spec = format!("+refs/heads/{branch}:refs/remotes/origin/{branch}");
    remote.fetch(&[spec.as_str()], Some(&mut fo), None)?;
    Ok(repo
        .find_reference(&format!("refs/remotes/origin/{branch}"))
        .ok()
        .and_then(|r| r.target()))
}

/// Récupère les versions en ligne (`origin`) puis envoie celles du site. Les changements en
/// cours sont d'abord enregistrés (`message`). Conflit : rien n'est changé, fichiers indiqués.
pub fn sync(
    dir: &Path,
    token: Option<&str>,
    name: &str,
    email: &str,
    message: &str,
    merge_message: &str,
) -> Result<SyncReport, GitError> {
    save(dir, name, email, message)?;
    let repo = open(dir)?;
    let branch = branch_name(&repo);
    let mut report = SyncReport::default();
    let remote_id = fetch(&repo, &branch, token)?;
    if let Some(theirs) = remote_id {
        let ours = head_commit(&repo).map(|c| c.id());
        let annotated = repo.find_annotated_commit(theirs)?;
        let (analysis, _) = repo.merge_analysis(&[&annotated])?;
        if analysis.is_up_to_date() {
            // Rien à récupérer.
        } else if analysis.is_fast_forward() || ours.is_none() {
            report.pulled = match ours {
                Some(o) => repo.graph_ahead_behind(theirs, o)?.0,
                None => 1,
            };
            let target = repo.find_commit(theirs)?;
            let mut co = git2::build::CheckoutBuilder::new();
            co.force();
            repo.checkout_tree(target.as_object(), Some(&mut co))?;
            let refname = format!("refs/heads/{branch}");
            match repo.find_reference(&refname) {
                Ok(mut r) => {
                    r.set_target(theirs, "revel: récupération")?;
                }
                Err(_) => {
                    repo.reference(&refname, theirs, true, "revel: récupération")?;
                    repo.set_head(&refname)?;
                }
            }
        } else if analysis.is_normal() {
            let ours_c = repo.find_commit(ours.expect("version locale"))?;
            let theirs_c = repo.find_commit(theirs)?;
            report.pulled = repo.graph_ahead_behind(theirs, ours_c.id())?.0;
            let mut idx = repo.merge_commits(&ours_c, &theirs_c, None)?;
            if idx.has_conflicts() {
                // Document de site : modifications à des endroits différents combinées.
                report.items = merge_json_conflicts(&repo, &mut idx, &|_, _| None)?;
            }
            if idx.has_conflicts() {
                report.conflicts = idx
                    .conflicts()?
                    .filter_map(|c| c.ok())
                    .filter_map(|c| c.our.or(c.their).or(c.ancestor))
                    .map(|e| String::from_utf8_lossy(&e.path).to_string())
                    .collect();
                report.conflicts.sort();
                report.conflicts.dedup();
                return Ok(report);
            }
            let tree = repo.find_tree(idx.write_tree_to(&repo)?)?;
            let sig = signature(&repo, name, email)?;
            let id = repo.commit(
                Some("HEAD"),
                &sig,
                &sig,
                merge_message,
                &tree,
                &[&ours_c, &theirs_c],
            )?;
            let mut co = git2::build::CheckoutBuilder::new();
            co.force();
            repo.checkout_tree(repo.find_commit(id)?.as_object(), Some(&mut co))?;
            report.merged = true;
        }
    }
    report.pushed = push_ahead(&repo, &branch, token)?;
    Ok(report)
}

/// Envoie les versions du site que le dépôt distant n'a pas (avance rapide seulement) ; nombre
/// de versions envoyées.
fn push_ahead(repo: &Repository, branch: &str, token: Option<&str>) -> Result<usize, GitError> {
    // Envoi : seulement si le site a des versions que le dépôt distant n'a pas.
    if let Some(mut h) = head_commit(repo).map(|c| c.id()) {
        let upstream = repo
            .find_reference(&format!("refs/remotes/origin/{branch}"))
            .ok()
            .and_then(|r| r.target());
        // Fichier de plus de 100 Mio dans une version pas encore envoyée (D-228).
        if let Some(n) =
            crate::limits::squash_big(repo, branch, h, upstream, crate::limits::MAX_FILE)?
        {
            h = n;
        }
        let ahead = match upstream {
            Some(u) => repo.graph_ahead_behind(h, u)?.0,
            None => repo.revwalk().map(|mut w| {
                let _ = w.push(h);
                w.count()
            })?,
        };
        if ahead > 0 {
            let mut remote = repo.find_remote("origin")?;
            let rejected = std::cell::RefCell::new(None::<String>);
            let said = std::cell::RefCell::new(String::new());
            {
                let mut cb = callbacks(token);
                cb.sideband_progress(|data| {
                    said.borrow_mut().push_str(&String::from_utf8_lossy(data));
                    true
                });
                cb.push_update_reference(|_, status| {
                    if let Some(s) = status {
                        *rejected.borrow_mut() = Some(s.to_string());
                    }
                    Ok(())
                });
                let mut po = PushOptions::new();
                po.remote_callbacks(cb);
                po.proxy_options(proxy());
                let spec = format!("refs/heads/{branch}:refs/heads/{branch}");
                remote.push(&[spec.as_str()], Some(&mut po))?;
            }
            if let Some(r) = rejected.into_inner() {
                return Err(GitError::Rejected(with_remote(r, &said.into_inner())));
            }
            repo.reference(
                &format!("refs/remotes/origin/{branch}"),
                h,
                true,
                "revel: envoi",
            )?;
            return Ok(ahead);
        }
    }
    Ok(0)
}

/// Raison d'un refus, avec ce qu'en dit le dépôt distant (GitHub : `GH001`…).
pub(crate) fn with_remote(reason: String, said: &str) -> String {
    let more = crate::limits::remote_errors(said);
    if more.is_empty() {
        reason
    } else {
        format!("{reason} — {more}")
    }
}

/// Le dépôt distant a une version que le site n'a pas : liste des branches du dépôt distant,
/// sans rien télécharger (D-108).
pub fn incoming(dir: &Path, token: Option<&str>) -> Result<bool, GitError> {
    let repo = open(dir)?;
    let branch = branch_name(&repo);
    let mut remote = repo.find_remote("origin")?;
    let tip = {
        let conn = remote.connect_auth(
            git2::Direction::Fetch,
            Some(callbacks(token)),
            Some(proxy()),
        )?;
        let name = format!("refs/heads/{branch}");
        conn.list()?
            .iter()
            .find(|h| h.name() == name)
            .map(|h| h.oid())
    };
    let Some(tip) = tip else {
        return Ok(false);
    };
    Ok(match head_commit(&repo) {
        Some(h) => h.id() != tip && !repo.graph_descendant_of(h.id(), tip).unwrap_or(false),
        None => true,
    })
}

/// Identifiant de la version actuelle.
pub fn head_id(dir: &Path) -> Option<String> {
    let repo = open(dir).ok()?;
    head_commit(&repo).map(|c| c.id().to_string())
}

/// Fichiers changés entre deux versions (`from` absent : tous ceux de `to`).
pub fn files_between(dir: &Path, from: Option<&str>, to: Option<&str>) -> Vec<String> {
    let go = || -> Result<Vec<String>, GitError> {
        let repo = open(dir)?;
        let tree = |id: Option<&str>| -> Result<Option<git2::Tree<'_>>, GitError> {
            Ok(match id {
                Some(i) => Some(repo.find_commit(Oid::from_str(i)?)?.tree()?),
                None => None,
            })
        };
        let (a, b) = (tree(from)?, tree(to)?);
        let diff = repo.diff_tree_to_tree(a.as_ref(), b.as_ref(), None)?;
        Ok(diff
            .deltas()
            .filter_map(|d| d.new_file().path().or(d.old_file().path()))
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .collect())
    };
    go().unwrap_or_default()
}

/// Envoie les versions enregistrées que le dépôt distant n'a pas, sans en enregistrer de
/// nouvelle (D-108) ; nombre de versions envoyées.
pub fn send(dir: &Path, token: Option<&str>) -> Result<usize, GitError> {
    let repo = open(dir)?;
    let branch = branch_name(&repo);
    push_ahead(&repo, &branch, token)
}

/// Reçoit les versions du dépôt distant sans enregistrer de version (D-108) : le dossier du site
/// prend les fichiers reçus, les changements en cours y restent (fusionnés par endroit avec ceux
/// reçus) et la version actuelle devient la dernière reçue. Rien n'est changé en cas de conflit
/// ni quand les versions se sont écartées des deux côtés (`diverged`).
pub fn receive(dir: &Path, token: Option<&str>) -> Result<ReceiveReport, GitError> {
    let repo = open(dir)?;
    let branch = branch_name(&repo);
    let mut report = ReceiveReport::default();
    let Some(theirs) = fetch(&repo, &branch, token)? else {
        return Ok(report);
    };
    let Some(head) = head_commit(&repo) else {
        return Ok(report);
    };
    let h = head.id();
    if h == theirs || repo.graph_descendant_of(h, theirs)? {
        return Ok(report);
    }
    if !repo.graph_descendant_of(theirs, h)? {
        report.diverged = true;
        return Ok(report);
    }
    report.pulled = repo.graph_ahead_behind(theirs, h)?.0;
    let mut walk = repo.revwalk()?;
    walk.push(theirs)?;
    walk.hide(h)?;
    for id in walk {
        let c = repo.find_commit(id?)?;
        let a = c.author().name().unwrap_or("").to_string();
        if !a.is_empty() && !report.authors.contains(&a) {
            report.authors.push(a);
        }
    }
    let base_tree = head.tree()?;
    let their_tree = repo.find_commit(theirs)?.tree()?;
    let diff = repo.diff_tree_to_tree(Some(&base_tree), Some(&their_tree), None)?;
    report.files = diff
        .deltas()
        .filter_map(|d| d.new_file().path().or(d.old_file().path()))
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .collect();
    // Changements en cours : arbre du dossier du site (index en mémoire, jamais écrit).
    ensure_ignored(dir)?;
    let mut idx = repo.index()?;
    idx.add_all(["*"].iter(), IndexAddOption::DEFAULT, None)?;
    idx.update_all(["*"].iter(), None)?;
    let ours_id = idx.write_tree()?;
    let target = if ours_id == base_tree.id() {
        their_tree.clone()
    } else {
        let ours_tree = repo.find_tree(ours_id)?;
        let mut m = repo.merge_trees(&base_tree, &ours_tree, &their_tree, None)?;
        if m.has_conflicts() {
            report.items = merge_json_conflicts(&repo, &mut m, &|_, _| None)?;
        }
        if m.has_conflicts() {
            report.conflicts = m
                .conflicts()?
                .filter_map(|c| c.ok())
                .filter_map(|c| c.our.or(c.their).or(c.ancestor))
                .map(|e| String::from_utf8_lossy(&e.path).to_string())
                .collect();
            report.conflicts.sort();
            report.conflicts.dedup();
            report.pulled = 0;
            report.files.clear();
            return Ok(report);
        }
        repo.find_tree(m.write_tree_to(&repo)?)?
    };
    let mut co = git2::build::CheckoutBuilder::new();
    co.force();
    repo.checkout_tree(target.as_object(), Some(&mut co))?;
    let refname = format!("refs/heads/{branch}");
    repo.find_reference(&refname)?
        .set_target(theirs, "revel: réception")?;
    // Index : la version reçue ; les changements en cours restent à enregistrer.
    let mut idx = repo.index()?;
    idx.read_tree(&their_tree)?;
    idx.write()?;
    Ok(report)
}

/// Règle un conflit en gardant, pour les fichiers en conflit, la version du site (`ours`) ou
/// celle en ligne : la version en ligne est fusionnée, les fichiers choisis écrits, puis le tout
/// enregistré et envoyé.
pub fn resolve(
    dir: &Path,
    token: Option<&str>,
    keep_ours: bool,
    name: &str,
    email: &str,
    message: &str,
) -> Result<SyncReport, GitError> {
    resolve_items(
        dir,
        token,
        keep_ours,
        &std::collections::HashMap::new(),
        name,
        email,
        message,
    )
}

/// Règle les conflits : endroits du document choisis un par un (`items` : `fichier#chemin` →
/// version locale ou non, D-89), les autres selon `keep_ours` ; fichiers non fusionnables
/// entiers selon `keep_ours`.
pub fn resolve_items(
    dir: &Path,
    token: Option<&str>,
    keep_ours: bool,
    items: &std::collections::HashMap<String, bool>,
    name: &str,
    email: &str,
    message: &str,
) -> Result<SyncReport, GitError> {
    {
        let repo = open(dir)?;
        let branch = branch_name(&repo);
        let theirs = repo
            .find_branch(&format!("origin/{branch}"), BranchType::Remote)?
            .get()
            .target()
            .ok_or_else(|| GitError::Rejected("version en ligne absente".into()))?;
        let ours_c =
            head_commit(&repo).ok_or_else(|| GitError::Rejected("aucune version".into()))?;
        let theirs_c = repo.find_commit(theirs)?;
        let mut idx = repo.merge_commits(&ours_c, &theirs_c, None)?;
        if idx.has_conflicts() {
            merge_json_conflicts(&repo, &mut idx, &|file, id| {
                Some(
                    items
                        .get(&format!("{file}#{id}"))
                        .copied()
                        .unwrap_or(keep_ours),
                )
            })?;
        }
        if idx.has_conflicts() {
            // Autres fichiers : fusion ligne à ligne en privilégiant la version choisie.
            let mut mo = git2::MergeOptions::new();
            mo.file_favor(if keep_ours {
                git2::FileFavor::Ours
            } else {
                git2::FileFavor::Theirs
            });
            let favored = repo.merge_commits(&ours_c, &theirs_c, Some(&mo))?;
            let resolved: Vec<git2::IndexEntry> = favored.iter().collect();
            let conflicted: Vec<Vec<u8>> = idx
                .conflicts()?
                .filter_map(|c| c.ok())
                .filter_map(|c| c.our.or(c.their).or(c.ancestor))
                .map(|e| e.path)
                .collect();
            for p in conflicted {
                if favored.conflicts()?.filter_map(|c| c.ok()).any(|c| {
                    c.our
                        .or(c.their)
                        .or(c.ancestor)
                        .is_some_and(|e| e.path == p)
                }) {
                    continue;
                }
                if let Some(e) = resolved.iter().find(|e| e.path == p) {
                    idx.conflict_remove(Path::new(&String::from_utf8_lossy(&p).to_string()))?;
                    idx.add(&entry(e.mode, e.file_size as usize, e.id, p.clone()))?;
                }
            }
        }
        if idx.has_conflicts() {
            // Conflits de structure (fichier supprimé d'un côté) : version choisie entière.
            let pick = if keep_ours { &ours_c } else { &theirs_c };
            let conflicted: Vec<Vec<u8>> = idx
                .conflicts()?
                .filter_map(|c| c.ok())
                .filter_map(|c| c.our.or(c.their).or(c.ancestor))
                .map(|e| e.path)
                .collect();
            let pick_tree = pick.tree()?;
            for p in conflicted {
                let path = String::from_utf8_lossy(&p).to_string();
                idx.conflict_remove(Path::new(&path))?;
                if let Ok(t) = pick_tree.get_path(Path::new(&path)) {
                    let size = repo.find_blob(t.id())?.size();
                    idx.add(&entry(t.filemode() as u32, size, t.id(), p.clone()))?;
                }
            }
        }
        let tree = repo.find_tree(idx.write_tree_to(&repo)?)?;
        let sig = signature(&repo, name, email)?;
        let id = repo.commit(
            Some("HEAD"),
            &sig,
            &sig,
            message,
            &tree,
            &[&ours_c, &theirs_c],
        )?;
        let mut co = git2::build::CheckoutBuilder::new();
        co.force();
        repo.checkout_tree(repo.find_commit(id)?.as_object(), Some(&mut co))?;
    }
    sync(dir, token, name, email, message, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: &str = "Revel";
    const E: &str = "revel@example.org";

    fn write(dir: &Path, f: &str, t: &str) {
        let p = dir.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, t).unwrap();
    }

    #[test]
    fn versions_comparees_et_restaurees() {
        let d = tempfile::tempdir().unwrap();
        let site = d.path();
        write(site, "site.revel.json", "{\"name\": \"A\"}\n");
        write(site, "src/index.md", "Bonjour\nle monde\n");
        write(site, ".revel/cache.bin", "x");
        assert!(!is_repo(site));
        let v1 = init(site, N, E, "Première version").unwrap();
        assert!(is_repo(site));
        assert_eq!(v1.files, 3); // .gitignore, site.revel.json, src/index.md (.revel ignoré)
        assert!(
            std::fs::read_to_string(site.join(".gitignore"))
                .unwrap()
                .contains(".revel/")
        );
        assert_eq!(status(site).unwrap().changes, 0);
        // Rien de changé : pas de version.
        assert!(save(site, N, E, "rien").unwrap().is_none());
        write(site, "src/index.md", "Bonjour\nla terre\n");
        write(site, "src/nouveau.md", "Nouveau\n");
        assert_eq!(status(site).unwrap().changes, 2);
        let ch = changes(site, None).unwrap();
        assert_eq!(
            ch.iter()
                .map(|c| (c.path.as_str(), c.change))
                .collect::<Vec<_>>(),
            vec![
                ("src/index.md", Change::Modified),
                ("src/nouveau.md", Change::Added)
            ]
        );
        let lines = file_diff(site, None, "src/index.md").unwrap().unwrap();
        assert!(lines.iter().any(|l| l.kind == '-' && l.text == "le monde"));
        assert!(lines.iter().any(|l| l.kind == '+' && l.text == "la terre"));
        let v2 = save(site, N, E, "Deuxième").unwrap().unwrap();
        assert_eq!(v2.files, 2);
        let h = history(site, 10).unwrap();
        assert_eq!(h.len(), 2);
        assert_eq!(h[0].message, "Deuxième");
        assert_eq!(version_changes(site, &v2.id).unwrap().len(), 2);
        let vd = version_file_diff(site, &v2.id, "src/nouveau.md")
            .unwrap()
            .unwrap();
        assert_eq!(vd.len(), 1);
        assert_eq!((vd[0].kind, vd[0].text.as_str()), ('+', "Nouveau"));
        // Restaurer la première : l'état actuel enregistré d'abord, puis nouvelle version.
        write(site, "src/index.md", "Brouillon\n");
        let r = restore(site, &v1.id, N, E, "Avant restauration", "Restauration")
            .unwrap()
            .unwrap();
        assert_eq!(
            std::fs::read_to_string(site.join("src/index.md")).unwrap(),
            "Bonjour\nle monde\n"
        );
        assert!(!site.join("src/nouveau.md").exists());
        assert!(site.join(".revel/cache.bin").exists());
        let h = history(site, 10).unwrap();
        assert_eq!(h.len(), 4);
        assert_eq!(h[0].id, r.id);
        assert_eq!(h[1].message, "Avant restauration");
        assert_eq!(status(site).unwrap().changes, 0);
    }

    #[test]
    fn document_fusionne_par_endroit() {
        let d = tempfile::tempdir().unwrap();
        let bare = d.path().join("partage").join("central.git");
        init_shared(&bare, "main").unwrap();
        assert!(is_bare(&bare) && !is_bare(d.path()));
        let doc = |a: &str, b: &str| {
            format!(
                "{{\n  \"name\": \"Atelier\",\n  \"pages\": [\n    {{\n      \"id\": \"index\",\n      \"title\": \"{a}\"\n    }},\n    {{\n      \"id\": \"contact\",\n      \"title\": \"{b}\"\n    }}\n  ]\n}}\n"
            )
        };
        // Poste A : premier envoi ; poste B : copie du dépôt central (dossier partagé).
        let a = d.path().join("a");
        write(&a, "site.revel.json", &doc("Accueil", "Contact"));
        init(&a, "Anne", "anne@local", "Début").unwrap();
        open(&a)
            .unwrap()
            .remote("origin", bare.to_str().unwrap())
            .unwrap();
        sync(&a, None, "Anne", "anne@local", "m", "f").unwrap();
        let b = d.path().join("b");
        drop(Repository::clone(bare.to_str().unwrap(), &b).unwrap());
        // Pages différentes modifiées, lignes voisines : fusion sans rien demander.
        write(&b, "site.revel.json", &doc("Accueil", "Nous écrire"));
        sync(&b, None, "Bruno", "bruno@local", "m", "f").unwrap();
        write(&a, "site.revel.json", &doc("Bienvenue", "Contact"));
        let r = sync(&a, None, "Anne", "anne@local", "m", "f").unwrap();
        assert!(r.merged && r.conflicts.is_empty(), "{r:?}");
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(a.join("site.revel.json")).unwrap())
                .unwrap();
        assert_eq!(
            (
                v["pages"][0]["title"].as_str(),
                v["pages"][1]["title"].as_str()
            ),
            (Some("Bienvenue"), Some("Nous écrire"))
        );
        // Même endroit des deux côtés : point à choisir, rien de changé.
        sync(&b, None, "Bruno", "bruno@local", "m", "f").unwrap();
        write(&b, "site.revel.json", &doc("Bienvenue !", "Nous écrire"));
        sync(&b, None, "Bruno", "bruno@local", "m", "f").unwrap();
        write(&a, "site.revel.json", &doc("Bonjour", "Nous écrire"));
        let r = sync(&a, None, "Anne", "anne@local", "m", "f").unwrap();
        assert_eq!(r.conflicts, vec!["site.revel.json".to_string()]);
        assert_eq!(r.items.len(), 1);
        assert_eq!(r.items[0].id, "/pages/@index/title");
        assert_eq!(
            (r.items[0].ours.as_deref(), r.items[0].theirs.as_deref()),
            (Some("Bonjour"), Some("Bienvenue !"))
        );
        // Choix : la version de Bruno pour ce point.
        let mut items = std::collections::HashMap::new();
        items.insert("site.revel.json#/pages/@index/title".to_string(), false);
        let r = resolve_items(&a, None, true, &items, "Anne", "anne@local", "Fusion").unwrap();
        assert!(r.conflicts.is_empty());
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(a.join("site.revel.json")).unwrap())
                .unwrap();
        assert_eq!(v["pages"][0]["title"], "Bienvenue !");
        assert_eq!(status(&a).unwrap().changes, 0);
    }

    #[test]
    fn synchronisation_avec_le_depot_distant() {
        let d = tempfile::tempdir().unwrap();
        let bare = d.path().join("distant.git");
        // Branche par défaut du dépôt distant : `main`, comme sur GitHub.
        Repository::init_bare(&bare)
            .unwrap()
            .set_head("refs/heads/main")
            .unwrap();
        // Site : versions activées, dépôt distant ajouté, premier envoi.
        let site = d.path().join("site");
        write(&site, "a.md", "un\ndeux\ntrois\n");
        init(&site, N, E, "Début").unwrap();
        open(&site)
            .unwrap()
            .remote("origin", bare.to_str().unwrap())
            .unwrap();
        let r = sync(&site, None, N, E, "Modifications", "Fusion").unwrap();
        assert_eq!(r.pushed, 1);
        // Pages CMS : autre copie, modifie un autre fichier et envoie.
        let cms = d.path().join("cms");
        let repo = Repository::clone(bare.to_str().unwrap(), &cms).unwrap();
        write(&cms, "b.md", "Pages CMS\n");
        drop(repo);
        let r2 = sync(
            &cms,
            None,
            "Pages CMS",
            "cms@example.org",
            "Contenu",
            "Fusion",
        )
        .unwrap();
        assert_eq!(r2.pushed, 1);
        // Site : modification locale + récupération (fusion sans conflit) + envoi.
        write(&site, "a.md", "un\ndeux\ntrois\nquatre\n");
        let r3 = sync(&site, None, N, E, "Modifications", "Fusion").unwrap();
        assert_eq!((r3.pulled, r3.merged, r3.pushed), (1, true, 2));
        assert_eq!(
            std::fs::read_to_string(site.join("b.md")).unwrap(),
            "Pages CMS\n"
        );
        assert_eq!(status(&site).unwrap().changes, 0);
        // Conflit : même ligne modifiée des deux côtés ; rien n'est changé.
        write(&cms, "c.md", "");
        sync(
            &cms,
            None,
            "Pages CMS",
            "cms@example.org",
            "Contenu",
            "Fusion",
        )
        .unwrap();
        write(&cms, "a.md", "UN\ndeux\ntrois\nquatre\n");
        sync(
            &cms,
            None,
            "Pages CMS",
            "cms@example.org",
            "Contenu 2",
            "Fusion",
        )
        .unwrap();
        write(&site, "a.md", "1\ndeux\ntrois\nquatre\n");
        let r4 = sync(&site, None, N, E, "Modifications", "Fusion").unwrap();
        assert_eq!(r4.conflicts, vec!["a.md".to_string()]);
        assert_eq!(
            std::fs::read_to_string(site.join("a.md")).unwrap(),
            "1\ndeux\ntrois\nquatre\n"
        );
        // Garder la version du site : fusion enregistrée et envoyée.
        let r5 = resolve(&site, None, true, N, E, "Conflit réglé").unwrap();
        assert!(r5.conflicts.is_empty() && r5.pushed > 0);
        assert_eq!(
            std::fs::read_to_string(site.join("a.md")).unwrap(),
            "1\ndeux\ntrois\nquatre\n"
        );
        assert!(site.join("c.md").exists());
        let s = status(&site).unwrap();
        assert_eq!((s.ahead, s.behind, s.changes), (0, 0, 0));
    }

    #[test]
    fn reception_sans_version() {
        let d = tempfile::tempdir().unwrap();
        let bare = d.path().join("partage").join("central.git");
        init_shared(&bare, "main").unwrap();
        let doc = |a: &str, b: &str| {
            format!(
                "{{\n  \"name\": \"Atelier\",\n  \"pages\": [\n    {{\n      \"id\": \"index\",\n      \"title\": \"{a}\"\n    }},\n    {{\n      \"id\": \"contact\",\n      \"title\": \"{b}\"\n    }}\n  ]\n}}\n"
            )
        };
        let read = |dir: &Path| -> (String, String) {
            let v: serde_json::Value = serde_json::from_str(
                &std::fs::read_to_string(dir.join("site.revel.json")).unwrap(),
            )
            .unwrap();
            (
                v["pages"][0]["title"].as_str().unwrap().to_string(),
                v["pages"][1]["title"].as_str().unwrap().to_string(),
            )
        };
        let a = d.path().join("a");
        write(&a, "site.revel.json", &doc("Accueil", "Contact"));
        init(&a, "Anne", "anne@local", "Début").unwrap();
        open(&a)
            .unwrap()
            .remote("origin", bare.to_str().unwrap())
            .unwrap();
        sync(&a, None, "Anne", "anne@local", "m", "f").unwrap();
        let b = d.path().join("b");
        drop(Repository::clone(bare.to_str().unwrap(), &b).unwrap());
        assert!(!incoming(&a, None).unwrap());
        // Bruno envoie une version ; Anne a un changement en cours ailleurs.
        write(&b, "site.revel.json", &doc("Accueil", "Nous écrire"));
        write(&b, "media/photo.txt", "photo");
        sync(&b, None, "Bruno", "bruno@local", "Contact renommé", "f").unwrap();
        write(&a, "site.revel.json", &doc("Bienvenue", "Contact"));
        assert!(incoming(&a, None).unwrap());
        let versions = history(&a, 10).unwrap().len();
        let r = receive(&a, None).unwrap();
        assert_eq!((r.pulled, r.diverged), (1, false), "{r:?}");
        // Auteur : le nom réglé dans Git sur l'ordinateur passe avant celui de Revel.
        assert_eq!(r.authors.len(), 1);
        assert!(r.files.contains(&"site.revel.json".to_string()));
        assert!(r.files.contains(&"media/photo.txt".to_string()));
        // Les deux changements sont là ; celui d'Anne reste en cours, aucune version créée.
        assert_eq!(read(&a), ("Bienvenue".into(), "Nous écrire".into()));
        assert!(a.join("media/photo.txt").exists());
        assert_eq!(status(&a).unwrap().changes, 1);
        assert_eq!(history(&a, 10).unwrap().len(), versions + 1);
        assert_eq!(history(&a, 1).unwrap()[0].message, "Contact renommé");
        assert!(!incoming(&a, None).unwrap());
        // Même endroit modifié des deux côtés : rien n'est changé.
        write(&b, "site.revel.json", &doc("Bonjour", "Nous écrire"));
        sync(&b, None, "Bruno", "bruno@local", "Titre", "f").unwrap();
        let r = receive(&a, None).unwrap();
        assert_eq!(r.conflicts, vec!["site.revel.json".to_string()]);
        assert_eq!((r.items.len(), r.pulled), (1, 0));
        assert_eq!(read(&a), ("Bienvenue".into(), "Nous écrire".into()));
        // Anne enregistre une version (non envoyée) ; Bruno en envoie une autre : écart.
        save(&a, "Anne", "anne@local", "Bienvenue").unwrap();
        let r = receive(&a, None).unwrap();
        assert!(r.diverged, "{r:?}");
        // La synchronisation complète fusionne (choix à faire), puis l'envoi suit.
        let mut items = std::collections::HashMap::new();
        items.insert("site.revel.json#/pages/@index/title".to_string(), true);
        let s1 = sync(&a, None, "Anne", "anne@local", "m", "f").unwrap();
        assert_eq!(s1.items.len(), 1);
        let s2 = resolve_items(&a, None, true, &items, "Anne", "anne@local", "Fusion").unwrap();
        assert!(s2.conflicts.is_empty() && s2.pushed > 0);
        assert_eq!(send(&a, None).unwrap(), 0);
        // Version enregistrée sans être envoyée (hors ligne) : envoyée plus tard.
        write(&a, "site.revel.json", &doc("Bienvenue !", "Nous écrire"));
        save(&a, "Anne", "anne@local", "Point").unwrap();
        assert_eq!(send(&a, None).unwrap(), 1);
        assert!(incoming(&b, None).unwrap());
        let r = receive(&b, None).unwrap();
        assert_eq!(r.pulled, 3);
        assert_eq!(read(&b), ("Bienvenue !".into(), "Nous écrire".into()));
        assert_eq!(status(&b).unwrap().changes, 0);
    }

    #[test]
    fn depot_github_reconnu() {
        for (u, r) in [
            (
                "https://github.com/matv-studio/Portfolio-matv.git",
                Some("matv-studio/Portfolio-matv"),
            ),
            (
                "https://github.com/matv-studio/Portfolio-matv",
                Some("matv-studio/Portfolio-matv"),
            ),
            ("git@github.com:a/b.git", Some("a/b")),
            ("ssh://git@github.com/a/b/", Some("a/b")),
            ("https://gitlab.com/a/b.git", None),
            ("https://github.com/a", None),
            ("/mnt/nas/site.git", None),
        ] {
            assert_eq!(github_full_name(u).as_deref(), r, "{u}");
        }
        let d = tempfile::tempdir().unwrap();
        init(d.path(), "A", "a@b.c", "début").unwrap();
        assert_eq!(github_origin(d.path()), None);
        set_remote(d.path(), "https://github.com/a/b.git").unwrap();
        let (r, b) = github_origin(d.path()).unwrap();
        assert_eq!(r, "a/b");
        assert!(!b.is_empty());
    }
}
