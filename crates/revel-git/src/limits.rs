//! Taille des fichiers envoyés : GitHub (comme GitLab et Bitbucket) refuse tout envoi dont un
//! fichier, dans n'importe quelle version envoyée, dépasse 100 Mio (« GH001: Large files detected »,
//! « pre-receive hook declined »). Revel le vérifie avant l'envoi et nomme le fichier (D-228).

use git2::{ObjectType, Oid, Repository, Tree};
use std::collections::HashMap;

/// Taille maximale d'un fichier accepté par GitHub (100 Mio).
pub const MAX_FILE: u64 = 100 * 1024 * 1024;

/// Fichier trop gros d'un arbre : chemin et taille.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Big {
    pub path: String,
    pub size: u64,
}

/// Tailles déjà lues (une même version d'un fichier sert dans plusieurs versions du site).
#[derive(Default)]
pub(crate) struct Sizes(HashMap<Oid, u64>);

impl Sizes {
    fn of(&mut self, repo: &Repository, id: Oid) -> u64 {
        *self.0.entry(id).or_insert_with(|| {
            // En-tête seulement : le contenu n'est pas lu.
            repo.odb()
                .and_then(|o| o.read_header(id))
                .map(|(n, _)| n as u64)
                .unwrap_or(0)
        })
    }

    /// Premier fichier de plus de `max` octets de l'arbre (ordre de l'arbre).
    pub(crate) fn first_big(
        &mut self,
        repo: &Repository,
        tree: &Tree<'_>,
        max: u64,
    ) -> Option<Big> {
        let mut found = None;
        let _ = tree.walk(git2::TreeWalkMode::PreOrder, |dir, e| {
            if e.kind() == Some(ObjectType::Blob) {
                let size = self.of(repo, e.id());
                if size > max {
                    found = Some(Big {
                        path: format!("{dir}{}", e.name().unwrap_or("")),
                        size,
                    });
                    return git2::TreeWalkResult::Abort;
                }
            }
            git2::TreeWalkResult::Ok
        });
        found
    }
}

/// Versions locales pas encore envoyées dont un fichier dépasse la limite, alors que la dernière
/// version ne l'a plus (fichier remplacé ou retiré) : elles sont regroupées en une seule version
/// qui reprend l'état actuel du site, à la suite des versions sans fichier trop gros. Rend la
/// nouvelle tête de la branche (`None` : rien à changer). Erreur si la dernière version garde un
/// fichier trop gros.
pub(crate) fn squash_big(
    repo: &Repository,
    branch: &str,
    head: Oid,
    upstream: Option<Oid>,
    max: u64,
) -> Result<Option<Oid>, crate::GitError> {
    let mut sizes = Sizes::default();
    let head_c = repo.find_commit(head)?;
    if let Some(b) = sizes.first_big(repo, &head_c.tree()?, max) {
        return Err(crate::GitError::TooLarge(b.path, b.size));
    }
    let mut walk = repo.revwalk()?;
    walk.push(head)?;
    if let Some(u) = upstream {
        walk.hide(u)?;
    }
    walk.set_sorting(git2::Sort::TOPOLOGICAL | git2::Sort::REVERSE)?;
    let ahead: Vec<Oid> = walk.filter_map(Result::ok).collect();
    let Some(first) = ahead.iter().position(|id| {
        repo.find_commit(*id)
            .and_then(|c| c.tree())
            .is_ok_and(|t| sizes.first_big(repo, &t, max).is_some())
    }) else {
        return Ok(None);
    };
    // Base : dernière version gardée (avant la première fautive), sinon la version distante.
    let base = if first > 0 {
        Some(ahead[first - 1])
    } else {
        upstream
    };
    let mut parents = Vec::new();
    if let Some(b) = base {
        parents.push(repo.find_commit(b)?);
    }
    // La version distante reste une ancêtre (envoi en avance rapide).
    if let Some(u) = upstream
        && base != Some(u)
        && !base.is_some_and(|b| repo.graph_descendant_of(b, u).unwrap_or(false))
    {
        parents.push(repo.find_commit(u)?);
    }
    let refs: Vec<&git2::Commit<'_>> = parents.iter().collect();
    let id = repo.commit(
        None,
        &head_c.author(),
        &head_c.committer(),
        head_c.message().unwrap_or("Publication"),
        &head_c.tree()?,
        &refs,
    )?;
    repo.reference(
        &format!("refs/heads/{branch}"),
        id,
        true,
        "revel: versions regroupées (fichier trop gros pour le dépôt)",
    )?;
    Ok(Some(id))
}

/// Lignes d'erreur du dépôt distant (canal « remote: ») : ce que GitHub dit d'un refus
/// (`GH001`, `GH013`…), sans les lignes de progression.
pub(crate) fn remote_errors(text: &str) -> String {
    text.split(['\n', '\r'])
        .map(str::trim)
        .filter(|l| {
            let lower = l.to_ascii_lowercase();
            lower.starts_with("error") || lower.contains("gh0")
        })
        .map(|l| l.trim_start_matches("error:").trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commit(repo: &Repository, files: &[(&str, &[u8])], parent: Option<Oid>, msg: &str) -> Oid {
        let mut tb = repo.treebuilder(None).unwrap();
        for (n, b) in files {
            match n.split_once('/') {
                // Un niveau de dossier suffit aux essais.
                Some((dir, name)) => {
                    let mut sub = repo.treebuilder(None).unwrap();
                    sub.insert(name, repo.blob(b).unwrap(), 0o100644).unwrap();
                    tb.insert(dir, sub.write().unwrap(), 0o040000).unwrap();
                }
                None => {
                    tb.insert(n, repo.blob(b).unwrap(), 0o100644).unwrap();
                }
            }
        }
        let tree = repo.find_tree(tb.write().unwrap()).unwrap();
        let sig = git2::Signature::now("matv", "matv@example.com").unwrap();
        let parents: Vec<git2::Commit<'_>> = parent
            .into_iter()
            .map(|p| repo.find_commit(p).unwrap())
            .collect();
        let refs: Vec<&git2::Commit<'_>> = parents.iter().collect();
        repo.commit(Some("refs/heads/main"), &sig, &sig, msg, &tree, &refs)
            .unwrap()
    }

    /// Un fichier trop gros ajouté puis remplacé dans des versions pas encore envoyées : versions
    /// regroupées à partir de la première fautive, état actuel gardé, version distante ancêtre.
    #[test]
    fn versions_regroupees_sans_le_fichier_trop_gros() {
        let d = tempfile::tempdir().unwrap();
        let repo = Repository::init(d.path()).unwrap();
        let up = commit(&repo, &[("a.txt", b"a")], None, "distant");
        let ok = commit(&repo, &[("a.txt", b"ab")], Some(up), "locale 1");
        let big = commit(
            &repo,
            &[("a.txt", b"ab"), ("film.mp4", b"0123456789abcdef")],
            Some(ok),
            "locale 2",
        );
        let head = commit(
            &repo,
            &[("a.txt", b"ab"), ("film.webm", b"0123")],
            Some(big),
            "locale 3",
        );
        let n = squash_big(&repo, "main", head, Some(up), 10)
            .unwrap()
            .unwrap();
        let c = repo.find_commit(n).unwrap();
        assert_eq!(c.tree_id(), repo.find_commit(head).unwrap().tree_id());
        assert_eq!(c.parent_ids().collect::<Vec<_>>(), vec![ok]);
        assert_eq!(c.message().ok(), Some("locale 3"));
        assert!(repo.graph_descendant_of(n, up).unwrap());
        assert_eq!(repo.refname_to_id("refs/heads/main").unwrap(), n);
        // Plus rien à regrouper.
        assert_eq!(squash_big(&repo, "main", n, Some(up), 10).unwrap(), None);
        // Fichier trop gros encore dans le site : refus nommant le fichier.
        let still = commit(
            &repo,
            &[("m/film.mp4", b"0123456789abcdef")],
            Some(n),
            "locale 4",
        );
        match squash_big(&repo, "main", still, Some(up), 10) {
            Err(crate::GitError::TooLarge(p, s)) => assert_eq!((p.as_str(), s), ("m/film.mp4", 16)),
            r => panic!("{r:?}"),
        }
    }

    #[test]
    fn erreurs_du_depot_distant() {
        let said = "Resolving deltas: 100% (3/3)\rremote: \nerror: GH001: Large files detected.\nerror: File media/film.mp4 is 217.30 MB; this exceeds GitHub's file size limit of 100.00 MB\n";
        assert_eq!(
            remote_errors(said),
            "GH001: Large files detected. File media/film.mp4 is 217.30 MB; this exceeds GitHub's file size limit of 100.00 MB"
        );
    }
}
