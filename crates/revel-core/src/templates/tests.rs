use super::*;

#[test]
fn langue_choisie() {
    assert_eq!(
        localize("a [[Bonjour||Hello]] b", Some(true)),
        "a Bonjour b"
    );
    assert_eq!(localize("a [[Bonjour||Hello]] b", Some(false)), "a Hello b");
    assert_eq!(
        localize("[[x]] {{ a or b }}", Some(true)),
        "[[x]] {{ a or b }}"
    );
    // Modèle compilé (D-214) : les deux langues gardées.
    assert_eq!(
        localize("a [[Bonjour||Hello]] b", None),
        "a [[Bonjour||Hello]] b"
    );
}

#[test]
fn couleurs_selon_le_theme() {
    let css = ":root { color-scheme: light; --bg: #fff; --text: #111; }\n@media (prefers-color-scheme: dark) {\n  :root { color-scheme: dark; --bg: #000; --text: #eee; }\n}\n.a { color: var(--text); }\n";
    assert_eq!(apply_scheme(css, Scheme::Auto), css);
    let light = apply_scheme(css, Scheme::Light);
    assert!(!light.contains("prefers-color-scheme") && light.contains("--bg: #fff"));
    let dark = apply_scheme(css, Scheme::Dark);
    assert!(!dark.contains("prefers-color-scheme"), "{dark}");
    assert!(
        dark.contains("--bg: #000") && dark.contains("--text: #eee"),
        "{dark}"
    );
    assert!(dark.contains("color-scheme: dark"), "{dark}");
}

/// Chaque modèle, en français et en anglais : construit sans reste de balisage des modèles,
/// dans la forme de l'interface (relevé vide : tout se règle dans les panneaux).
#[test]
fn tous_les_modeles() {
    let ids = ids();
    assert!(!ids.is_empty());
    let cat = catalogue("fr");
    assert_eq!(cat.len(), ids.len());
    let mut problems = Vec::new();
    for id in &ids {
        for lang in ["fr", "en"] {
            let b = match build(id, "Essai", lang, Scheme::Auto) {
                Ok(b) => b,
                Err(e) => {
                    problems.push(format!("{id} ({lang}) : {e}"));
                    continue;
                }
            };
            let doc = serde_json::to_string(&b.site).unwrap();
            for left in ["[[", "]]", "@@"] {
                if doc.contains(left) {
                    problems.push(format!("{id} ({lang}) : « {left} » reste dans le document"));
                }
            }
            for (f, t) in &b.files {
                if t.contains("[[") || t.contains("@@") {
                    problems.push(format!("{id} ({lang}) : balisage resté dans {f}"));
                }
            }
            for i in revel_edit::editable::audit(&b.site) {
                problems.push(format!("{id} ({lang}) : relevé : {i:?}"));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Forme écrite de chaque élément du panneau « Ajouter » (relecture pour écrire les modèles) :
/// `cargo test -p revel-core outils_ecrits -- --ignored --nocapture`.
#[test]
#[ignore]
fn outils_ecrits() {
    use revel_edit::make::Preset;
    fn strip(nodes: &mut [Node]) {
        for n in nodes {
            if let Some(id) = revel_model::ids::node_id_mut(n) {
                *id = None;
            }
            for l in revel_model::ids::child_lists_mut(n) {
                strip(l);
            }
        }
    }
    for p in Preset::ALL {
        let mut s = crate::starter::starter_site("Essai", "fr");
        let main = revel_model::ids::node_id(&s.pages[0].body[0])
            .map(str::to_string)
            .unwrap_or_default();
        let parent = revel_edit::Parent::of(
            &revel_edit::Target {
                owner: revel_edit::Owner::Page("index".into()),
                node: main,
            },
            revel_edit::Branch::Children,
        );
        let _ = revel_edit::apply(
            &mut s,
            &revel_edit::Command::InsertPreset {
                parent,
                index: 0,
                preset: p,
                text: String::new(),
                per_layer: false,
            },
        );
        let Node::Element { children, .. } = &s.pages[0].body[0] else {
            continue;
        };
        let mut nodes = children[..1].to_vec();
        strip(&mut nodes);
        println!("=== {p:?}\n{}", markup::print(&nodes));
    }
}

/// `catalog/index.json` suit le dossier : l'application ne télécharge que ce qu'il liste.
/// Après un changement de modèle : `revel templates-compile templates catalog` (ou
/// `revel templates-index catalog` après une retouche du catalogue).
#[test]
fn index_du_dossier_a_jour() {
    let dir = local_dir().expect("catalogue des modèles");
    let written: Index =
        serde_json::from_str(&std::fs::read_to_string(dir.join(INDEX)).expect("index.json"))
            .expect("index.json lisible");
    assert_eq!(
        written,
        index_of(&dir),
        "refaire : revel templates-compile templates catalog"
    );
}

/// Un dossier chargé remplace les modèles en mémoire ; un dossier sans modèle est refusé.
#[test]
fn dossier_sans_modele_refuse() {
    let d = std::env::temp_dir().join(format!("revel-tpl-vide-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("lisezmoi.txt"), "rien").unwrap();
    assert!(!load_dir(&d));
    assert!(
        !ids().is_empty(),
        "les modèles déjà chargés restent en place"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// Passage aux styles par calque de chaque modèle (D-207) : cascade rejouée sans écart à chaque
/// largeur, plus rien à convertir ensuite, document toujours dans la forme de l'interface.
#[test]
fn modeles_par_calque() {
    let mut problems = Vec::new();
    for id in &ids() {
        let Ok(b) = build(id, "Essai", "fr", Scheme::Auto) else {
            continue;
        };
        let mut site = b.site;
        site.ensure_ids();
        let plan = revel_edit::convert::plan_layers(&site);
        if plan.differences > 0 {
            problems.push(format!("{id} : {} écarts", plan.differences));
        }
        let commands = revel_edit::convert::to_layers(&site, &[]);
        if let Err(e) = revel_edit::apply(&mut site, &revel_edit::Command::Batch { commands }) {
            problems.push(format!("{id} : {e}"));
            continue;
        }
        let again = revel_edit::convert::plan_layers(&site);
        if !again.is_empty() {
            problems.push(format!("{id} : encore {} règles à convertir", again.rules));
        }
        for i in revel_edit::editable::audit(&site) {
            problems.push(format!("{id} : relevé : {i:?}"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Couleurs d'un modèle compilé (D-214) : clair sans le bloc sombre ; sombre avec ses valeurs
/// reportées dans la règle sans condition, sans règle en double.
#[test]
fn theme_d_un_modele_compile() {
    let css = ":root{--bg:#fff;--text:#111}@media (prefers-color-scheme: dark){:root{--bg:#000}}.a{color:red}@media (prefers-color-scheme: dark) and (max-width: 600px){.a{color:blue}}";
    let items = revel_style::parse(css).unwrap();
    let light = revel_style::generate(&scheme_items(items.clone(), Scheme::Light));
    assert!(
        !light.contains("#000") && !light.contains("blue"),
        "{light}"
    );
    let dark = revel_style::generate(&scheme_items(items.clone(), Scheme::Dark));
    assert!(
        dark.contains("--bg: #000")
            && !dark.contains("--bg: #fff")
            && dark.contains("--text: #111"),
        "{dark}"
    );
    assert_eq!(dark.matches(":root").count(), 1, "{dark}");
    assert!(
        dark.contains("@media (max-width: 600px)") && dark.contains("blue"),
        "{dark}"
    );
    assert_eq!(scheme_items(items.clone(), Scheme::Auto), items);
}
