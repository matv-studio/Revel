use super::*;
use revel_model::build::*;
use revel_model::ids::node_id;
use revel_model::{Component, Node, Page, Site};

fn sample() -> Site {
    let mut s = Site::new("Essai", "fr");
    s.pages.push(Page {
        id: "accueil".into(),
        path: "/".into(),
        layout: None,
        props: Default::default(),
        computed: Default::default(),
        body: vec![
            el(
                "main",
                &[("class", "page")],
                vec![
                    el("h1", &[("class", "titre")], vec![text("Bonjour")]),
                    el("p", &[], vec![text("Texte "), out("nom"), text(" fin")]),
                    Node::If {
                        id: None,
                        cond: "a".into(),
                        then: vec![el("span", &[], vec![text("oui")])],
                        otherwise: vec![],
                    },
                    Node::Each {
                        id: None,
                        expr: "items".into(),
                        item: "i".into(),
                        children: vec![el("li", &[], vec![out("i")])],
                        empty: vec![],
                    },
                ],
            ),
            el("footer", &[], vec![]),
        ],
        draft: false,
        code: Default::default(),
        name: None,
    });
    s.components.push(Component::new(
        "carte",
        vec![el("article", &[], vec![el("h3", &[], vec![text("Carte")])])],
    ));
    s.stylesheet = Some(revel_model::Stylesheet {
        url: "/assets/site.css".into(),
        source: None,
        items: revel_style::parse(
            ".titre { color: red; margin: 0 }
             .page { display: grid }
             @media (max-width: 860px) { /* Mobile */ .titre { color: blue } }
             @keyframes k { from { opacity: 0 } }",
        )
        .unwrap(),
    });
    s.ensure_ids();
    s
}

/// Identifiant de la règle `selector` (requête `media`).
fn rule_id(s: &Site, selector: &str, media: Option<&str>) -> String {
    s.style_rules()
        .find(|r| r.selector == selector && r.media.as_deref() == media)
        .and_then(|r| r.id.clone())
        .unwrap_or_else(|| panic!("{selector}"))
}

fn css(s: &Site) -> String {
    revel_style::render(s.stylesheet.as_ref().unwrap())
}

fn page() -> Owner {
    Owner::Page("accueil".into())
}

/// Identifiant du n-ième élément de balise `tag` dans la page.
fn id_of(s: &Site, tag: &str) -> String {
    let mut found = None;
    revel_model::ids::walk(&s.pages[0].body, &mut |n| {
        if found.is_none()
            && let Node::Element { tag: t, id, .. } = n
            && t == tag
        {
            found = id.clone();
        }
    });
    found.unwrap_or_else(|| panic!("{tag}"))
}

fn at(s: &Site, tag: &str) -> Target {
    Target {
        owner: page(),
        node: id_of(s, tag),
    }
}

fn json(s: &Site) -> String {
    s.to_json().unwrap()
}

/// Applique, vérifie l'effet, applique l'inverse : le document redevient identique octet pour octet.
fn round_trip(cmd: Command, check: impl Fn(&Site)) {
    let mut s = sample();
    let before = json(&s);
    let inv = apply(&mut s, &cmd).unwrap();
    check(&s);
    // Aller-retour JSON des deux commandes.
    let c2: Command = serde_json::from_str(&serde_json::to_string(&cmd).unwrap()).unwrap();
    assert_eq!(c2, cmd);
    let i2: Command = serde_json::from_str(&serde_json::to_string(&inv).unwrap()).unwrap();
    apply(&mut s, &i2).unwrap();
    assert_eq!(json(&s), before, "inverse de {cmd:?}");
}

#[test]
fn attributs() {
    let s = sample();
    round_trip(
        Command::SetAttr {
            at: at(&s, "h1"),
            name: "class".into(),
            value: Some("titre grand".into()),
        },
        |s| assert!(json(s).contains("titre grand")),
    );
    round_trip(
        Command::SetAttr {
            at: at(&s, "h1"),
            name: "hidden".into(),
            value: None,
        },
        |s| assert!(json(s).contains("\"hidden\"")),
    );
    round_trip(
        Command::RemoveAttr {
            at: at(&s, "main"),
            name: "class".into(),
        },
        |s| assert!(!json(s).contains("\"page\"")),
    );
    let mut t = sample();
    let err = apply(
        &mut t,
        &Command::RemoveAttr {
            at: at(&s, "h1"),
            name: "absent".into(),
        },
    )
    .unwrap_err();
    assert!(matches!(err, EditError::NotFound(_)));
}

/// Image optimisée : attributs posés et retirés comme sur un élément (D-223), annulables ; sa
/// classe reste celle du raccourci (texte, ou expression écrite `{{ … }}`).
#[test]
fn attributs_d_une_image_optimisee() {
    let mut s = sample();
    let id = "ximg0001".to_string();
    s.pages[0].body.push(Node::Image(revel_model::ImageNode {
        id: Some(id.clone()),
        src: "\"/media/a.jpg\"".into(),
        class: Some("\"photo\"".into()),
        ..Default::default()
    }));
    let at = Target {
        owner: page(),
        node: id.clone(),
    };
    let img = |s: &Site| match crate::address::node(s, &at).unwrap() {
        Node::Image(i) => i.clone(),
        _ => panic!(),
    };
    let before = json(&s);
    let mut undo = Vec::new();
    for cmd in [
        Command::SetAttr {
            at: at.clone(),
            name: "data-revel-on".into(),
            value: Some("click zoom self".into()),
        },
        Command::SetAttr {
            at: at.clone(),
            name: "data-revel-anim".into(),
            value: Some("fade-up".into()),
        },
        Command::RemoveAttr {
            at: at.clone(),
            name: "data-revel-on".into(),
        },
        Command::SetAttr {
            at: at.clone(),
            name: "class".into(),
            value: Some("photo large".into()),
        },
    ] {
        undo.push(apply(&mut s, &cmd).unwrap());
    }
    let i = img(&s);
    assert_eq!(i.attrs.len(), 1);
    assert_eq!(i.attrs[0].name, "data-revel-anim");
    assert_eq!(i.class.as_deref(), Some("\"photo large\""));
    assert!(i.attrs.iter().all(|a| a.name != "class"));
    apply(
        &mut s,
        &Command::SetAttr {
            at: at.clone(),
            name: "class".into(),
            value: Some("{{ item.data.kind }}".into()),
        },
    )
    .map(|u| undo.push(u))
    .unwrap();
    assert_eq!(img(&s).class.as_deref(), Some("item.data.kind"));
    // Classes calculées : attribut `class` (ajouté au rendu), plus de classe au raccourci.
    let cond = "photo {% if item.data.big %}large{% endif %}";
    undo.push(
        apply(
            &mut s,
            &Command::SetAttr {
                at: at.clone(),
                name: "class".into(),
                value: Some(cond.into()),
            },
        )
        .unwrap(),
    );
    let i = img(&s);
    assert_eq!(i.class, None);
    assert_eq!(crate::canvas::image_class(&i).as_deref(), Some(cond));
    for u in undo.into_iter().rev() {
        apply(&mut s, &u).unwrap();
    }
    assert_eq!(json(&s), before);
}

#[test]
fn balise_texte_remplacement() {
    let s = sample();
    round_trip(
        Command::SetTag {
            at: at(&s, "h1"),
            tag: "h2".into(),
        },
        |s| assert!(json(s).contains("\"h2\"")),
    );
    let p = Parent::of(&at(&s, "p"), Branch::Children);
    round_trip(
        Command::SetText {
            parent: p.clone(),
            index: 0,
            text: "Autre ".into(),
        },
        |s| assert!(json(s).contains("Autre ")),
    );
    round_trip(
        Command::Replace {
            parent: p.clone(),
            index: 1,
            node: out("prenom"),
        },
        |s| assert!(json(s).contains("prenom")),
    );
    let mut t = sample();
    assert!(matches!(
        apply(
            &mut t,
            &Command::SetText {
                parent: p,
                index: 1,
                text: "x".into()
            }
        ),
        Err(EditError::NotText(1))
    ));
    assert!(matches!(
        apply(
            &mut t,
            &Command::SetTag {
                at: at(&s, "h1"),
                tag: "h1 onclick".into()
            }
        ),
        Err(EditError::InvalidTag(_))
    ));
}

#[test]
fn insertion_suppression_deplacement() {
    let s = sample();
    let main = Parent::of(&at(&s, "main"), Branch::Children);
    let mut n = el("div", &[], vec![text("neuf")]);
    let mut taken = s.node_ids();
    make::refresh_ids(&mut n, &mut taken);
    round_trip(
        Command::Insert {
            parent: main.clone(),
            index: 1,
            node: n.clone(),
        },
        |s| assert!(json(s).contains("neuf")),
    );
    round_trip(Command::Remove { at: at(&s, "p") }, |s| {
        assert!(!json(s).contains("Texte "))
    });
    // Déplacement dans la même liste, vers la racine, vers une branche de condition.
    round_trip(
        Command::Move {
            at: at(&s, "h1"),
            to: main.clone(),
            index: 2,
        },
        |_| {},
    );
    round_trip(
        Command::Move {
            at: at(&s, "h1"),
            to: Parent::root(page()),
            index: 2,
        },
        |s| assert_eq!(s.pages[0].body.len(), 3),
    );
    let cond = {
        let mut id = None;
        revel_model::ids::walk(&s.pages[0].body, &mut |n| {
            if let Node::If { id: i, .. } = n {
                id = i.clone();
            }
        });
        Target {
            owner: page(),
            node: id.unwrap(),
        }
    };
    round_trip(
        Command::Move {
            at: at(&s, "h1"),
            to: Parent::of(&cond, Branch::Otherwise),
            index: 0,
        },
        |_| {},
    );
    // Vers un autre propriétaire (composant).
    let carte = Parent::root(Owner::Component("carte".into()));
    round_trip(
        Command::Move {
            at: at(&s, "footer"),
            to: carte,
            index: 1,
        },
        |s| assert_eq!(s.components[0].body.len(), 2),
    );
    // Interdits : identifiant en double, déplacement dans soi-même, position hors liste.
    let mut t = sample();
    let dup = el("div", &[], vec![]);
    let mut dup = dup;
    if let Node::Element { id, .. } = &mut dup {
        *id = Some(id_of(&s, "h1"));
    }
    assert!(matches!(
        apply(
            &mut t,
            &Command::Insert {
                parent: main.clone(),
                index: 0,
                node: dup
            }
        ),
        Err(EditError::DuplicateId(_))
    ));
    assert!(matches!(
        apply(
            &mut t,
            &Command::Move {
                at: at(&s, "main"),
                to: Parent::of(&at(&s, "p"), Branch::Children),
                index: 0
            }
        ),
        Err(EditError::InvalidMove)
    ));
    let before = json(&t);
    assert!(matches!(
        apply(
            &mut t,
            &Command::Move {
                at: at(&s, "h1"),
                to: main,
                index: 99
            }
        ),
        Err(EditError::Index(99))
    ));
    assert_eq!(json(&t), before, "déplacement refusé : document inchangé");
}

#[test]
fn suite_atomique() {
    let s = sample();
    let mut t = sample();
    let before = json(&t);
    let err = apply(
        &mut t,
        &Command::Batch {
            commands: vec![
                Command::SetAttr {
                    at: at(&s, "h1"),
                    name: "id".into(),
                    value: Some("haut".into()),
                },
                Command::Remove {
                    at: Target {
                        owner: page(),
                        node: "inexistant".into(),
                    },
                },
            ],
        },
    );
    assert!(err.is_err());
    assert_eq!(json(&t), before, "suite échouée : rien n'est appliqué");
}

#[test]
fn dupliquer_et_envelopper() {
    let s = sample();
    let (cmd, copy) = make::duplicate(&s, &at(&s, "p")).unwrap();
    round_trip(cmd, |t| {
        assert_eq!(json(t).matches("Texte ").count(), 2);
        assert!(t.node_ids().contains(&copy));
        assert_eq!(t.node_ids().len(), s.node_ids().len() + 1);
    });
    let (cmd, wrapper) = make::wrap(&s, &at(&s, "h1"), "header").unwrap();
    round_trip(cmd, |t| {
        let w = address::node(
            t,
            &Target {
                owner: page(),
                node: wrapper.clone(),
            },
        )
        .unwrap();
        let Node::Element { tag, children, .. } = w else {
            panic!()
        };
        assert_eq!(tag, "header");
        assert_eq!(node_id(&children[0]), Some(id_of(&s, "h1").as_str()));
    });
    for p in make::Preset::ALL {
        let n = p.node(&s, "Texte");
        round_trip(
            Command::Insert {
                parent: Parent::root(page()),
                index: 0,
                node: n,
            },
            |_| {},
        );
    }
}

#[test]
fn intentions_developpees_et_retablies_a_l_identique() {
    let s0 = sample();
    let mut s = sample();
    let mut h = History::default();
    let dup = h
        .apply(&mut s, Command::Duplicate { at: at(&s0, "h1") }, false)
        .unwrap();
    let Command::Insert { node, .. } = &dup else {
        panic!("{dup:?}")
    };
    let copy = node_id(node).unwrap().to_string();
    let copy_at = Target {
        owner: page(),
        node: copy.clone(),
    };
    h.apply(
        &mut s,
        Command::Wrap {
            at: copy_at.clone(),
            tag: "header".into(),
        },
        false,
    )
    .unwrap();
    h.apply(
        &mut s,
        Command::SetAttr {
            at: copy_at.clone(),
            name: "id".into(),
            value: Some("haut".into()),
        },
        false,
    )
    .unwrap();
    h.apply(
        &mut s,
        Command::InsertPreset {
            parent: Parent::root(page()),
            index: 0,
            preset: make::Preset::Heading,
            text: "Titre".into(),
            per_layer: false,
        },
        false,
    )
    .unwrap();
    let after = json(&s);
    for _ in 0..4 {
        h.undo(&mut s).unwrap();
    }
    assert_eq!(json(&s), json(&s0));
    for _ in 0..4 {
        h.redo(&mut s).unwrap();
    }
    assert_eq!(json(&s), after, "rétablir redonne les mêmes identifiants");
    assert!(matches!(
        expand(
            &s0,
            &Command::Wrap {
                at: at(&s0, "h1"),
                tag: "x y".into()
            }
        ),
        Err(EditError::InvalidTag(_))
    ));
}

#[test]
fn historique() {
    let mut s = sample();
    let before = json(&s);
    let mut h = History::default();
    let p = Parent::of(&at(&s, "h1"), Branch::Children);
    // Saisie continue : une seule étape.
    for t in ["B", "Bo", "Bon", "Bons"] {
        h.apply(
            &mut s,
            Command::SetText {
                parent: p.clone(),
                index: 0,
                text: t.into(),
            },
            true,
        )
        .unwrap();
    }
    h.seal();
    h.apply(
        &mut s,
        Command::Remove {
            at: at(&sample(), "footer"),
        },
        false,
    )
    .unwrap();
    let after = json(&s);
    assert!(h.undo(&mut s).unwrap().is_some());
    assert!(h.undo(&mut s).unwrap().is_some());
    assert_eq!(json(&s), before);
    assert!(h.undo(&mut s).unwrap().is_none());
    assert!(h.redo(&mut s).unwrap().is_some());
    assert!(h.redo(&mut s).unwrap().is_some());
    assert_eq!(json(&s), after);
    assert!(!h.can_redo());
    // Une nouvelle commande vide la pile « rétablir ».
    h.undo(&mut s).unwrap();
    h.apply(
        &mut s,
        Command::SetAttr {
            at: at(&sample(), "h1"),
            name: "id".into(),
            value: Some("x".into()),
        },
        false,
    )
    .unwrap();
    assert!(!h.can_redo());
}

#[test]
fn styles_regles_et_declarations() {
    let s0 = sample();
    let titre = rule_id(&s0, ".titre", None);
    // Valeur changée sur place (l'ordre des déclarations est conservé).
    round_trip(
        Command::SetDecl {
            rule: titre.clone(),
            prop: "color".into(),
            value: Some("rgb(1,  2, 3)".into()),
            important: false,
        },
        |s| {
            assert!(
                css(s).contains(".titre { color: rgb(1, 2, 3); margin: 0; }"),
                "{}",
                css(s)
            )
        },
    );
    // Propriété ajoutée à la fin, avec !important.
    round_trip(
        Command::SetDecl {
            rule: titre.clone(),
            prop: "padding".into(),
            value: Some("1rem".into()),
            important: true,
        },
        |s| assert!(css(s).contains("margin: 0; padding: 1rem !important; }")),
    );
    // Propriété retirée.
    round_trip(
        Command::SetDecl {
            rule: titre.clone(),
            prop: "color".into(),
            value: None,
            important: false,
        },
        |s| assert!(css(s).contains(".titre { margin: 0; }")),
    );
    round_trip(
        Command::SetSelector {
            rule: titre.clone(),
            selector: ".titre,  .sous-titre".into(),
        },
        |s| assert!(css(s).starts_with(".titre, .sous-titre {")),
    );
    round_trip(
        Command::RemoveRule {
            rule: titre.clone(),
        },
        |s| {
            assert!(!css(s).starts_with(".titre"));
        },
    );
    // Le commentaire et le bloc brut peuvent aussi être retirés et remis.
    round_trip(Command::RemoveStyleAt { index: 2 }, |s| {
        assert!(!css(s).contains("Mobile"))
    });
    round_trip(Command::RemoveStyleAt { index: 4 }, |s| {
        assert!(!css(s).contains("@keyframes"));
    });

    // Nouvelle règle de point de rupture : placée dans la cascade, entre la base et 860.
    let mut s = sample();
    let mut h = History::default();
    let applied = h
        .apply(
            &mut s,
            Command::AddRule {
                selector: ".titre".into(),
                media: Some("(max-width: 1200px)".into()),
                decls: vec![revel_model::Decl {
                    prop: "color".into(),
                    value: "green".into(),
                    important: false,
                }],
            },
            false,
        )
        .unwrap();
    let Command::InsertStyle { index, item } = &applied else {
        panic!("{applied:?}")
    };
    assert_eq!(
        *index, 2,
        "après les règles de base, avant le bloc 860 et son commentaire"
    );
    let revel_model::StyleItem::Rule(r) = item else {
        panic!()
    };
    assert!(r.id.is_some());
    assert!(
        css(&s).contains(
            ".page { display: grid; }\n@media (max-width: 1200px) {\n  .titre { color: green; }\n}\n@media (max-width: 860px) {\n  /* Mobile */"
        ),
        "{}",
        css(&s)
    );
    let after = json(&s);
    h.undo(&mut s).unwrap();
    assert_eq!(json(&s), json(&s0));
    h.redo(&mut s).unwrap();
    assert_eq!(json(&s), after, "même identifiant au rétablissement");

    // Valeurs refusées : site inchangé.
    let mut s = sample();
    let before = json(&s);
    for bad in [
        "red; display: none",
        "red }",
        "red !important",
        "",
        "red /* x",
        "a{b}",
    ] {
        let e = apply(
            &mut s,
            &Command::SetDecl {
                rule: titre.clone(),
                prop: "color".into(),
                value: Some(bad.into()),
                important: false,
            },
        );
        assert!(
            matches!(e, Err(EditError::InvalidCss(_))),
            "{bad:?} : {e:?}"
        );
    }
    for bad in ["co lor", "color:", "a;b", ""] {
        let e = apply(
            &mut s,
            &Command::SetDecl {
                rule: titre.clone(),
                prop: bad.into(),
                value: Some("red".into()),
                important: false,
            },
        );
        assert!(matches!(e, Err(EditError::InvalidCss(_))), "{bad:?}");
    }
    for bad in [".a { x: 1 } .b", "@media x", ".a {", ""] {
        let e = apply(
            &mut s,
            &Command::SetSelector {
                rule: titre.clone(),
                selector: bad.into(),
            },
        );
        assert!(e.is_err(), "{bad:?}");
    }
    assert!(matches!(
        apply(
            &mut s,
            &Command::AddRule {
                selector: ".a".into(),
                media: Some("screen { .x".into()),
                decls: vec![],
            }
        ),
        Err(EditError::InvalidCss(_))
    ));
    // Identifiant de règle déjà pris par un nœud.
    let h1 = id_of(&s, "h1");
    let e = apply(
        &mut s,
        &Command::InsertStyle {
            index: 0,
            item: revel_model::StyleItem::Rule(revel_model::StyleRule {
                id: Some(h1),
                selector: ".x".into(),
                media: None,
                decls: vec![],
            }),
        },
    );
    assert!(matches!(e, Err(EditError::DuplicateId(_))));
    assert_eq!(json(&s), before);

    // Sans feuille de style : créée à la première règle.
    let mut s = sample();
    s.stylesheet = None;
    apply(
        &mut s,
        &Command::AddRule {
            selector: ".a".into(),
            media: None,
            decls: vec![],
        },
    )
    .unwrap();
    let sheet = s.stylesheet.as_ref().unwrap();
    assert_eq!(sheet.url, crate::style::DEFAULT_URL);
    assert_eq!(sheet.items.len(), 1);
}

#[test]
fn styles_saisie_continue_fusionnee() {
    let mut s = sample();
    let before = json(&s);
    let titre = rule_id(&s, ".titre", None);
    let mut h = History::default();
    for v in ["1", "12", "12p", "12px"] {
        h.apply(
            &mut s,
            Command::SetDecl {
                rule: titre.clone(),
                prop: "font-size".into(),
                value: Some(v.into()),
                important: false,
            },
            true,
        )
        .unwrap();
    }
    h.seal();
    assert!(css(&s).contains("font-size: 12px"));
    h.undo(&mut s).unwrap();
    assert_eq!(json(&s), before, "une seule étape pour la saisie");
    assert!(!h.can_undo());
    h.redo(&mut s).unwrap();
    assert!(css(&s).contains("margin: 0; font-size: 12px; }"));
}

#[test]
fn points_de_rupture() {
    use revel_model::Breakpoint;
    let bp = |id: &str, max: Option<u32>, min: Option<u32>| Breakpoint {
        id: id.into(),
        max_width: max,
        min_width: min,
    };
    let list = vec![
        bp("desktop", None, None),
        bp("max-991", Some(991), None),
        bp("max-478", Some(478), None),
        bp("min-1440", None, Some(1440)),
    ];
    round_trip(
        Command::SetBreakpoints {
            breakpoints: list.clone(),
        },
        |s| assert_eq!(s.breakpoints, list),
    );
    let mut s = sample();
    for bad in [
        vec![bp("max-1", Some(1), None)],
        vec![
            bp("desktop", None, None),
            bp("a", Some(600), None),
            bp("b", Some(600), None),
        ],
        vec![bp("desktop", None, None), bp("a", Some(600), Some(300))],
        vec![bp("desktop", None, None), bp("a", None, None)],
        vec![bp("desktop", None, None), bp("desktop", Some(5), None)],
    ] {
        assert!(matches!(
            apply(&mut s, &Command::SetBreakpoints { breakpoints: bad }),
            Err(EditError::InvalidBreakpoints(_))
        ));
    }
}

#[test]
fn point_de_rupture_redimensionne() {
    use revel_model::Breakpoint;
    let bp = |id: &str, max: Option<u32>| Breakpoint {
        id: id.into(),
        max_width: max,
        min_width: None,
    };
    let with_bps = |s: &mut Site| {
        s.breakpoints = vec![
            bp("desktop", None),
            bp("max-860", Some(860)),
            bp("max-478", Some(478)),
        ];
    };
    let mut s = sample();
    with_bps(&mut s);
    let inv = apply(
        &mut s,
        &Command::ResizeBreakpoint {
            id: "max-860".into(),
            width: 900,
        },
    )
    .unwrap();
    assert_eq!(s.breakpoints[1].max_width, Some(900));
    // Règles et commentaire du bloc `@media` suivent.
    assert!(css(&s).contains("@media (max-width: 900px)"), "{}", css(&s));
    assert!(!css(&s).contains("860px"));
    apply(&mut s, &inv).unwrap();
    assert!(css(&s).contains("@media (max-width: 860px)"));
    // Ordre de la cascade gardé : pas au-delà d'un voisin, ni sur sa largeur.
    for w in [478, 400, 50] {
        assert!(
            apply(
                &mut s,
                &Command::ResizeBreakpoint {
                    id: "max-860".into(),
                    width: w,
                },
            )
            .is_err(),
            "{w}"
        );
    }
    assert!(
        apply(
            &mut s,
            &Command::ResizeBreakpoint {
                id: "desktop".into(),
                width: 1200,
            },
        )
        .is_err()
    );
}

/// Générateur pseudo-aléatoire reproductible (xorshift).
struct Rng(u64);
impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}

/// Suites aléatoires de commandes : tout annuler rend le document d'origine ; tout rétablir rend
/// le document modifié.
#[test]
fn suites_aleatoires_reversibles() {
    let mut styled = 0;
    for seed in 1..=40u64 {
        let mut s = sample();
        let origin = json(&s);
        let mut h = History::default();
        let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let mut applied = 0;
        for _ in 0..30 {
            let ids: Vec<String> = {
                let mut v: Vec<String> = Vec::new();
                revel_model::ids::walk(&s.pages[0].body, &mut |n| {
                    if let Node::Element { id: Some(i), .. } = n {
                        v.push(i.clone());
                    }
                });
                v
            };
            if ids.is_empty() {
                break;
            }
            let pick = |r: &mut Rng| Target {
                owner: page(),
                node: ids[r.next(ids.len())].clone(),
            };
            let rules: Vec<String> = s.style_rules().filter_map(|r| r.id.clone()).collect();
            let rule = |r: &mut Rng| rules.get(r.next(rules.len())).cloned().unwrap_or_default();
            let cmd = match rng.next(10) {
                6 => Command::SetDecl {
                    rule: rule(&mut rng),
                    prop: ["color", "margin", "padding"][rng.next(3)].into(),
                    value: (rng.next(4) > 0).then(|| format!("{}px", rng.next(50))),
                    important: rng.next(5) == 0,
                },
                7 => Command::AddRule {
                    selector: [".titre", ".page", ".neuve"][rng.next(3)].into(),
                    media: [
                        None,
                        Some("(max-width: 600px)"),
                        Some("(max-width: 1200px)"),
                    ][rng.next(3)]
                    .map(str::to_string),
                    decls: vec![],
                },
                8 => Command::RemoveRule {
                    rule: rule(&mut rng),
                },
                9 => Command::SetSelector {
                    rule: rule(&mut rng),
                    selector: format!(".s{}", rng.next(9)),
                },
                0 => Command::SetAttr {
                    at: pick(&mut rng),
                    name: ["class", "id", "title"][rng.next(3)].into(),
                    value: Some(format!("v{}", rng.next(100))),
                },
                1 => {
                    let t = pick(&mut rng);
                    let mut n = el("div", &[], vec![text("x")]);
                    let mut taken = s.node_ids();
                    make::refresh_ids(&mut n, &mut taken);
                    Command::Insert {
                        parent: Parent::of(&t, Branch::Children),
                        index: 0,
                        node: n,
                    }
                }
                2 => Command::Remove { at: pick(&mut rng) },
                3 => Command::Move {
                    at: pick(&mut rng),
                    to: Parent::of(&pick(&mut rng), Branch::Children),
                    index: 0,
                },
                4 => make::duplicate(&s, &pick(&mut rng)).unwrap().0,
                _ => make::wrap(&s, &pick(&mut rng), "div").unwrap().0,
            };
            let is_style = matches!(
                cmd,
                Command::SetDecl { .. }
                    | Command::AddRule { .. }
                    | Command::RemoveRule { .. }
                    | Command::SetSelector { .. }
            );
            if h.apply(&mut s, cmd, false).is_ok() {
                applied += 1;
                styled += usize::from(is_style);
            }
        }
        let modified = json(&s);
        while h.undo(&mut s).unwrap().is_some() {}
        assert_eq!(
            json(&s),
            origin,
            "graine {seed} : {applied} commandes annulées"
        );
        while h.redo(&mut s).unwrap().is_some() {}
        assert_eq!(json(&s), modified, "graine {seed} : rétablissement");
    }
    assert!(styled > 200, "commandes de style appliquées : {styled}");
}

#[test]
fn rangement_des_medias_et_composants() {
    let mut s = sample();
    let before = serde_json::to_string(&s).unwrap();
    let shelf = revel_model::Shelf {
        folders: vec!["logos".into(), "logos/clients".into()],
        items: [("/media/a.png".to_string(), "logos/clients".to_string())].into(),
        order: Vec::new(),
    };
    let inv = apply(
        &mut s,
        &Command::SetShelf {
            kind: ShelfKind::Media,
            shelf: shelf.clone(),
        },
    )
    .unwrap();
    assert_eq!(s.library.media, shelf);
    assert!(s.library.components.is_empty());
    assert!(serde_json::to_string(&s).unwrap().contains("\"library\""));
    apply(&mut s, &inv).unwrap();
    // Rangement vide : rien n'est écrit dans le document.
    assert_eq!(serde_json::to_string(&s).unwrap(), before);
}

/// « Do not optimize » d'un fichier des médias (D-226) : réglé, annulé ; rien d'écrit par défaut.
#[test]
fn media_publie_tel_quel() {
    let mut s = sample();
    let before = serde_json::to_string(&s).unwrap();
    let on = Command::SetMediaNative {
        url: "/media/a.png".into(),
        native: true,
    };
    let inv = apply(&mut s, &on).unwrap();
    assert!(s.library.native.contains("/media/a.png"));
    assert!(serde_json::to_string(&s).unwrap().contains("\"native\""));
    // Déjà réglé : l'inverse le garde.
    let inv2 = apply(&mut s, &on).unwrap();
    apply(&mut s, &inv2).unwrap();
    assert!(s.library.native.contains("/media/a.png"));
    apply(&mut s, &inv).unwrap();
    assert_eq!(serde_json::to_string(&s).unwrap(), before);
}

#[test]
fn gabarit_copie_puis_retire() {
    let mut s = sample();
    s.layouts.push(revel_model::Layout {
        fields: Vec::new(),
        id: "layouts/base".into(),
        parent: None,
        props: Default::default(),
        body: vec![el("main", &[], vec![Node::Slot])],
    });
    s.layouts.push(revel_model::Layout {
        fields: Vec::new(),
        id: "layouts/projet".into(),
        parent: Some("layouts/base".into()),
        props: Default::default(),
        body: vec![el("article", &[("class", "projet")], vec![Node::Slot])],
    });
    s.ensure_ids();
    let before = s.clone();
    let id = make::own_layout_id(&s, "layouts/projet", "wattr");
    assert_eq!(id, "layouts/projet--wattr");
    let copy = make::layout_copy(&s, "layouts/projet", &id).unwrap();
    assert_eq!(copy.parent.as_deref(), Some("layouts/base"));
    let src_id = node_id(&s.layouts[1].body[0]).unwrap().to_string();
    assert_ne!(
        node_id(&copy.body[0]).unwrap(),
        src_id,
        "nouveaux identifiants"
    );
    let inv = apply(
        &mut s,
        &Command::AddLayout {
            layout: copy.clone(),
            index: None,
        },
    )
    .unwrap();
    assert_eq!(
        make::own_layout_id(&s, "layouts/projet", "wattr"),
        "layouts/projet--wattr-2"
    );
    // Même identifiant : refusé.
    assert!(
        apply(
            &mut s,
            &Command::AddLayout {
                layout: copy,
                index: None
            }
        )
        .is_err()
    );
    // Gabarit parent d'un autre : retrait refusé.
    assert!(matches!(
        apply(
            &mut s,
            &Command::RemoveLayout {
                id: "layouts/base".into()
            }
        ),
        Err(EditError::WrongKind(_))
    ));
    apply(&mut s, &inv).unwrap();
    assert_eq!(s, before);
}

#[test]
fn nouvelle_page_et_copie() {
    let mut s = sample();
    let p = make::new_page(&s, "Nos offres d'été", "");
    assert_eq!(p.path, "/nos-offres-d-ete/");
    assert_eq!(p.name.as_deref(), Some("Nos offres d'été"));
    apply(
        &mut s,
        &Command::AddPage {
            page: p.clone(),
            index: None,
        },
    )
    .unwrap();
    let p2 = make::new_page(&s, "Nos offres d'été", "emplois/2026");
    assert_eq!(p2.path, "/emplois/2026/nos-offres-d-ete/");
    let p3 = make::new_page(&s, "Nos offres d'été", "");
    assert_eq!(p3.path, "/nos-offres-d-ete-2/");
    assert_ne!(p3.id, p.id);
    let c = make::duplicate_page(&s, &p.id, "copie").unwrap();
    assert_eq!(c.path, "/nos-offres-d-ete-copie/");
    assert_eq!(c.name.as_deref(), Some("Nos offres d'été (copie)"));
    apply(
        &mut s,
        &Command::AddPage {
            page: c,
            index: None,
        },
    )
    .unwrap();
    let home = make::duplicate_page(&s, "accueil", "copie").unwrap();
    assert_eq!(home.path, "/accueil-copie/");
    assert!(revel_model::valid_page_path("/a/b-c_d.e/"));
    assert!(
        !revel_model::valid_page_path("/A/")
            && !revel_model::valid_page_path("a/")
            && !revel_model::valid_page_path("/a//b/")
    );
    assert_eq!(
        revel_model::slugify("  Été 2026 : l'œuvre !"),
        "ete-2026-l-oeuvre"
    );
    // Site sans gabarit : gabarit de base (document, feuille de style, emplacement), page sans
    // en-tête de document.
    let mut bare = revel_model::Site::new("Atelier \"A\"", "fr");
    let l = make::base_layout(&bare);
    assert_eq!(l.id, "base");
    let text = serde_json::to_string(&l.body).unwrap();
    assert!(
        text.contains("\"tag\":\"head\"")
            && text.contains("/assets/site.css")
            && text.contains("\"node\":\"slot\""),
        "{text}"
    );
    apply(
        &mut bare,
        &Command::AddLayout {
            layout: l,
            index: None,
        },
    )
    .unwrap();
    let p = make::new_page(&bare, "Accueil", "");
    assert_eq!(p.layout.as_deref(), Some("base"));
    assert!(
        !serde_json::to_string(&p.body)
            .unwrap()
            .contains("\"tag\":\"head\"")
    );
    assert_eq!(make::base_layout(&bare).id, "base-2");
}

#[test]
fn composants_creer_proprietes_detacher() {
    let mut s = sample();
    let before = json(&s);
    // Créer un composant à partir du titre : une utilisation prend sa place.
    let h1 = at(&s, "h1");
    let id = make::free_component_id(&s, "Grand titre");
    assert_eq!(id, "grand-titre");
    let inv = apply(
        &mut s,
        &Command::MakeComponent {
            at: h1.clone(),
            id: id.clone(),
            name: Some("Grand titre".into()),
            use_id: None,
        },
    )
    .unwrap();
    let c = s.component(&id).unwrap().clone();
    assert_eq!(c.label(), "Grand titre");
    assert_eq!(node_id(&c.body[0]), Some(h1.node.as_str()));
    let Node::Element { children, .. } = &s.pages[0].body[0] else {
        panic!()
    };
    let Node::Use {
        id: Some(_),
        component,
        ..
    } = children[0].clone()
    else {
        panic!("{:?}", children[0])
    };
    assert_eq!(component, id);
    assert_eq!(make::uses_of(&s, &id), 1);
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), before, "annulation");
    apply(
        &mut s,
        &Command::MakeComponent {
            at: h1.clone(),
            id: id.clone(),
            name: None,
            use_id: None,
        },
    )
    .unwrap();
    // Propriété « titre » : le texte du composant la lit ; valeur par défaut, puis valeur de
    // l'utilisation.
    let comp = Owner::Component(id.clone());
    let h1_in = Target {
        owner: comp.clone(),
        node: h1.node.clone(),
    };
    apply(
        &mut s,
        &Command::SetComponentProps {
            id: id.clone(),
            props: vec![
                revel_model::PropDef {
                    options: Vec::new(),
                    collection: None,
                    name: "titre".into(),
                    label: Some("Titre".into()),
                    kind: revel_model::PropKind::Text,
                    default: Some(serde_json::json!("Bonjour")),
                },
                revel_model::PropDef {
                    options: Vec::new(),
                    collection: None,
                    name: "visible".into(),
                    label: None,
                    kind: revel_model::PropKind::Switch,
                    default: Some(serde_json::json!(true)),
                },
            ],
        },
    )
    .unwrap();
    assert!(matches!(
        apply(
            &mut s,
            &Command::SetComponentProps {
                id: id.clone(),
                props: vec![revel_model::PropDef {
                    options: Vec::new(),
                    collection: None,
                    name: "page".into(),
                    label: None,
                    kind: revel_model::PropKind::Text,
                    default: None,
                }],
            },
        ),
        Err(EditError::InvalidProp(_))
    ));
    apply(
        &mut s,
        &Command::Replace {
            parent: Parent::of(&h1_in, Branch::Children),
            index: 0,
            node: out("titre"),
        },
    )
    .unwrap();
    // Nouvelle utilisation (nouvel identifiant après l'annulation).
    let Node::Element { children, .. } = &s.pages[0].body[0] else {
        panic!()
    };
    let use_id = revel_model::ids::node_id(&children[0]).unwrap().to_string();
    assert_ne!(use_id, h1.node);
    let use_at = Target {
        owner: page(),
        node: use_id.clone(),
    };
    let inv_arg = apply(
        &mut s,
        &Command::SetUseArg {
            at: use_at.clone(),
            name: "titre".into(),
            value: Some("\"Salut\"".into()),
        },
    )
    .unwrap();
    assert_eq!(
        inv_arg,
        Command::SetUseArg {
            at: use_at.clone(),
            name: "titre".into(),
            value: None
        }
    );
    // Retrait refusé tant que le composant est utilisé ; placé dans lui-même : refusé.
    assert!(matches!(
        apply(&mut s, &Command::RemoveComponent { id: id.clone() }),
        Err(EditError::InUse(_))
    ));
    assert!(matches!(
        apply(
            &mut s,
            &Command::Insert {
                parent: Parent::of(&h1_in, Branch::Children),
                index: 0,
                node: Node::Use {
                    id: None,
                    component: id.clone(),
                    args: Default::default(),
                    variant: None,
                    attrs: Vec::new(),
                    children: vec![],
                },
            },
        ),
        Err(EditError::SelfUse(_))
    ));
    // Détacher : copie du contenu, valeur de la propriété écrite à la place.
    let doc = json(&s);
    let inv_d = apply(&mut s, &Command::Detach { at: use_at.clone() }).unwrap();
    let Node::Element { children, .. } = &s.pages[0].body[0] else {
        panic!()
    };
    let Node::Element {
        tag,
        id: copy_id,
        children: inner,
        ..
    } = &children[0]
    else {
        panic!("{:?}", children[0])
    };
    assert_eq!(tag, "h1");
    assert_ne!(copy_id.as_deref(), Some(h1.node.as_str()));
    assert_eq!(inner, &vec![text("Salut")]);
    assert_eq!(make::uses_of(&s, &id), 0);
    apply(&mut s, &inv_d).unwrap();
    assert_eq!(json(&s), doc, "annulation du détachement");
}

#[test]
fn detacher_condition_et_expression() {
    let mut s = sample();
    let body = vec![Node::If {
        id: None,
        cond: "visible".into(),
        then: vec![el(
            "a",
            &[("href", "{{ lien }}")],
            vec![out("titre | upper")],
        )],
        otherwise: vec![],
    }];
    let mut c = Component::new("bouton", body);
    c.props = vec![
        revel_model::PropDef {
            options: Vec::new(),
            collection: None,
            name: "visible".into(),
            label: None,
            kind: revel_model::PropKind::Switch,
            default: Some(serde_json::json!(true)),
        },
        revel_model::PropDef {
            options: Vec::new(),
            collection: None,
            name: "lien".into(),
            label: None,
            kind: revel_model::PropKind::Link,
            default: None,
        },
        revel_model::PropDef {
            options: Vec::new(),
            collection: None,
            name: "titre".into(),
            label: None,
            kind: revel_model::PropKind::Text,
            default: Some(serde_json::json!("Voir")),
        },
    ];
    s.components.push(c);
    s.pages[0].body.push(Node::Use {
        id: Some("u1".into()),
        component: "bouton".into(),
        args: [("lien".to_string(), "p.url".to_string())].into(),
        variant: None,
        attrs: Vec::new(),
        children: vec![],
    });
    s.ensure_ids();
    let at = Target {
        owner: page(),
        node: "u1".into(),
    };
    apply(&mut s, &Command::Detach { at }).unwrap();
    let n = s.pages[0].body.len();
    // `titre` lu dans une expression plus complexe : affectation gardée avant la copie.
    assert_eq!(
        s.pages[0].body[n - 2],
        Node::Set {
            name: "titre".into(),
            expr: "\"Voir\"".into()
        }
    );
    let Node::Element { attrs, .. } = &s.pages[0].body[n - 1] else {
        panic!("{:?}", s.pages[0].body[n - 1])
    };
    assert_eq!(attrs[0].value.as_deref(), Some("{{ p.url }}"));
}

#[test]
fn variantes_et_attributs_d_une_utilisation() {
    let mut s = sample();
    s.components.push(Component::new(
        "tuile",
        vec![el("div", &[("class", "tuile")], vec![text("Titre")])],
    ));
    s.pages[0].body.push(Node::Use {
        id: Some("u1".into()),
        component: "tuile".into(),
        args: Default::default(),
        variant: None,
        attrs: Vec::new(),
        children: vec![],
    });
    s.ensure_ids();
    let doc = json(&s);
    let use_at = Target {
        owner: page(),
        node: "u1".into(),
    };
    // Variantes : identifiant vérifié ; remplacement annulable.
    let bad = Command::SetComponentVariants {
        id: "tuile".into(),
        variants: vec![revel_model::Variant {
            id: "Mauvais Nom".into(),
            name: None,
            kind: revel_model::VariantKind::Custom,
        }],
    };
    assert!(apply(&mut s, &bad).is_err());
    let set = Command::SetComponentVariants {
        id: "tuile".into(),
        variants: vec![revel_model::Variant {
            id: "sombre".into(),
            name: Some("Sombre".into()),
            kind: revel_model::VariantKind::Custom,
        }],
    };
    let inv1 = apply(&mut s, &set).unwrap();
    let inv2 = apply(
        &mut s,
        &Command::SetUseVariant {
            at: use_at.clone(),
            variant: Some("sombre".into()),
        },
    )
    .unwrap();
    // Animation posée sur l'utilisation (élément racine du composant), sans l'envelopper.
    let inv3 = apply(
        &mut s,
        &Command::SetAttr {
            at: use_at.clone(),
            name: "data-revel-appear".into(),
            value: Some("up".into()),
        },
    )
    .unwrap();
    let Some(Node::Use { variant, attrs, .. }) = s.pages[0].body.last() else {
        panic!()
    };
    assert_eq!(variant.as_deref(), Some("sombre"));
    assert_eq!(attrs.len(), 1);
    // Détacher garde la variante et l'animation sur la copie.
    let mut d = s.clone();
    apply(&mut d, &Command::Detach { at: use_at }).unwrap();
    let Some(Node::Element { attrs, .. }) = d.pages[0].body.last() else {
        panic!()
    };
    assert_eq!(
        attrs[0].value.as_deref(),
        Some("tuile is-sombre"),
        "{attrs:?}"
    );
    assert_eq!(attrs[1].name, "data-revel-appear");
    for inv in [inv3, inv2, inv1] {
        apply(&mut s, &inv).unwrap();
    }
    assert_eq!(json(&s), doc);
}

#[test]
fn couleurs_des_blocs_dans_les_couleurs_du_site() {
    let mut s = sample();
    let before = json(&s);
    let parent = Parent::of(&at(&s, "main"), Branch::Children);
    let inv = apply(
        &mut s,
        &Command::InsertPreset {
            parent,
            index: 0,
            preset: make::Preset::BlockCta,
            text: String::new(),
            per_layer: false,
        },
    )
    .unwrap();
    let vars = crate::styleaudit::site_variables(&s);
    assert!(
        vars.contains("bloc-accent") && vars.contains("bloc-accent-texte"),
        "{}",
        css(&s)
    );
    assert!(css(&s).contains("--bloc-accent: #2f6fed"), "{}", css(&s));
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), before);
}

#[test]
fn elements_avec_leurs_styles() {
    // Éléments ajoutés (D-159) : aucune classe ni règle écrite dans la feuille du site ; leur
    // allure vient de Revel (`data-revel-base`), à priorité nulle.
    let mut s = sample();
    let before = json(&s);
    let rules = s.style_rules().count();
    let parent = Parent::of(&at(&s, "main"), Branch::Children);
    let inv = apply(
        &mut s,
        &Command::InsertPreset {
            parent: parent.clone(),
            index: 0,
            preset: make::Preset::Grid,
            text: String::new(),
            per_layer: false,
        },
    )
    .unwrap();
    assert_eq!(s.style_rules().count(), rules);
    let body = serde_json::to_string(&s.pages[0].body).unwrap();
    assert!(
        body.contains("\"data-revel-base\",\"value\":\"grid\""),
        "{body}"
    );
    assert!(!body.contains("grille"), "{body}");
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), before);
}

#[test]
fn modele_3d_ferme_avec_ses_boutons() {
    // D-160 : modèle 3D fermé, boutons en parties (recadrer, plein écran), aucune classe.
    let s = sample();
    let n = make::Preset::Model.node(&s, "Recadrer|Plein écran");
    let body = serde_json::to_string(&n).unwrap();
    for want in [
        "\"data-revel-base\",\"value\":\"model\"",
        "\"data-revel-widget\"",
        "\"data-revel-part\",\"value\":\"controls\"",
        "\"data-revel-part\",\"value\":\"button\"",
        "\"data-model-do\",\"value\":\"reset\"",
        "\"data-model-do\",\"value\":\"fullscreen\"",
        "\"aria-label\",\"value\":\"Plein écran\"",
    ] {
        assert!(body.contains(want), "{want}\n{body}");
    }
    assert!(!body.contains("modele-3d"), "{body}");
    assert_eq!(
        body.matches("\"data-revel-part\",\"value\":\"button\"")
            .count(),
        2
    );
    let m = make::Preset::Mview.node(&s, "");
    let body = serde_json::to_string(&m).unwrap();
    assert!(
        body.contains("\"data-revel-base\",\"value\":\"mview\""),
        "{body}"
    );
    assert!(!body.contains("data-revel-widget"), "{body}");
    // Bouton ajouté depuis les réglages : même forme.
    let b = make::model_button("view:normals", "Normales", [None, None, None]);
    let body = serde_json::to_string(&b).unwrap();
    assert!(body.contains("Normales") && !body.contains("svg"), "{body}");
}

#[test]
fn boutons_du_modele_3d() {
    // D-160 : boutons ajoutés et retirés depuis les réglages, annulables.
    let mut s = sample();
    let parent = Parent::of(&at(&s, "main"), Branch::Children);
    apply(
        &mut s,
        &Command::InsertPreset {
            parent,
            index: 0,
            preset: make::Preset::Model,
            text: "Recadrer|Plein écran".into(),
            per_layer: false,
        },
    )
    .unwrap();
    let id = match &s.pages[0].body[0] {
        revel_model::Node::Element { children, .. } => match &children[0] {
            revel_model::Node::Element { id, .. } => id.clone().unwrap(),
            _ => unreachable!(),
        },
        _ => unreachable!(),
    };
    let model = Target {
        owner: Owner::Page(s.pages[0].id.clone()),
        node: id,
    };
    let node = |s: &revel_model::Site| crate::address::node(s, &model).unwrap().clone();
    assert!(make::model_has_button(&node(&s), "reset"));
    assert!(!make::model_has_button(&node(&s), "rotate"));
    let before = json(&s);
    let c = make::model_button_command(&s, &model, "rotate", &["Rotation".into()], true)
        .unwrap()
        .unwrap();
    let inv = apply(&mut s, &c).unwrap();
    assert!(make::model_has_button(&node(&s), "rotate"));
    assert!(
        make::model_button_command(&s, &model, "rotate", &[], true)
            .unwrap()
            .is_none()
    );
    let labels: Vec<String> = [
        "Rendu",
        "Couleur",
        "Normales",
        "Rugosité",
        "Métal",
        "Filaire",
    ]
    .map(String::from)
    .to_vec();
    let v = make::model_button_command(&s, &model, "views", &labels, true)
        .unwrap()
        .unwrap();
    apply(&mut s, &v).unwrap();
    let body = serde_json::to_string(&node(&s)).unwrap();
    assert!(
        body.contains("view:roughness") && body.contains("Rugosité"),
        "{body}"
    );
    let off = make::model_button_command(&s, &model, "views", &[], false)
        .unwrap()
        .unwrap();
    apply(&mut s, &off).unwrap();
    assert!(!make::model_has_button(&node(&s), "views"));
    let rm = make::model_button_command(&s, &model, "rotate", &[], false)
        .unwrap()
        .unwrap();
    apply(&mut s, &rm).unwrap();
    assert_eq!(json(&s), before);
    apply(&mut s, &c).unwrap();
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), before);
}

#[test]
fn format_du_modele_3d() {
    // D-160 : un seul élément « Modèle 3D », format choisi dans ses réglages (GLB / glTF ou
    // Marmoset) ; l'élément, ses classes et son image d'attente sont gardés, annulable.
    let mut s = sample();
    let parent = Parent::of(&at(&s, "main"), Branch::Children);
    apply(
        &mut s,
        &Command::InsertPreset {
            parent,
            index: 0,
            preset: make::Preset::Model,
            text: "Recadrer|Plein écran".into(),
            per_layer: false,
        },
    )
    .unwrap();
    let id = match &s.pages[0].body[0] {
        revel_model::Node::Element { children, .. } => match &children[0] {
            revel_model::Node::Element { id, .. } => id.clone().unwrap(),
            _ => unreachable!(),
        },
        _ => unreachable!(),
    };
    let model = Target {
        owner: Owner::Page(s.pages[0].id.clone()),
        node: id.clone(),
    };
    for (name, value) in [
        ("class", "vitrine"),
        ("data-model", "/media/robot.glb"),
        ("data-model-poster", "/media/robot.jpg"),
        ("data-model-yaw", "30"),
    ] {
        apply(
            &mut s,
            &Command::SetAttr {
                at: model.clone(),
                name: name.into(),
                value: Some(value.into()),
            },
        )
        .unwrap();
    }
    let node = |s: &revel_model::Site| crate::address::node(s, &model).unwrap().clone();
    let attr = |n: &revel_model::Node, name: &str| match n {
        revel_model::Node::Element { attrs, .. } => attrs
            .iter()
            .find(|a| a.name == name)
            .map(|a| a.value.clone().unwrap_or_default()),
        _ => None,
    };
    assert_eq!(make::model_kind(&node(&s)), Some("model"));
    assert_eq!(
        make::model_kind_of_file("/media/a.MVIEW?v=2"),
        Some("mview")
    );
    assert_eq!(make::model_kind_of_file("/media/a.gltf"), Some("model"));
    assert_eq!(make::model_kind_of_file("/media/a.png"), None);
    assert!(
        make::model_kind_command(&s, &model, "model", None, "")
            .unwrap()
            .is_none()
    );
    let before = json(&s);
    let c = make::model_kind_command(&s, &model, "mview", None, "")
        .unwrap()
        .unwrap();
    let inv = apply(&mut s, &c).unwrap();
    let m = node(&s);
    assert_eq!(make::model_kind(&m), Some("mview"));
    assert_eq!(attr(&m, "class").as_deref(), Some("vitrine"));
    assert_eq!(attr(&m, "data-revel-base").as_deref(), Some("mview"));
    // Fichier GLB : ne convient pas à Marmoset, retiré ; image d'attente reprise en vignette.
    assert_eq!(attr(&m, "data-mview").as_deref(), Some(""));
    assert_eq!(
        attr(&m, "data-mview-thumbnail").as_deref(),
        Some("/media/robot.jpg")
    );
    assert!(attr(&m, "data-mview-autostart").is_some());
    // Fond transparent par défaut dans les deux formats.
    assert!(attr(&m, "data-mview-transparent").is_some());
    assert!(attr(&m, "data-model-yaw").is_none() && attr(&m, "data-revel-widget").is_none());
    let body = serde_json::to_string(&m).unwrap();
    assert!(!body.contains("data-revel-part"), "{body}");
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), before);
    // Fichier .mview choisi dans un modèle : le format suit le fichier.
    let c = make::model_kind_command(&s, &model, "mview", Some("/media/scene.mview"), "")
        .unwrap()
        .unwrap();
    apply(&mut s, &c).unwrap();
    assert_eq!(
        attr(&node(&s), "data-mview").as_deref(),
        Some("/media/scene.mview")
    );
    // Retour au format GLB / glTF : boutons et réglages par défaut remis, élément fermé.
    let back = make::model_kind_command(&s, &model, "model", None, "Recadrer|Plein écran")
        .unwrap()
        .unwrap();
    apply(&mut s, &back).unwrap();
    let m = node(&s);
    assert_eq!(make::model_kind(&m), Some("model"));
    assert_eq!(attr(&m, "data-model").as_deref(), Some(""));
    assert_eq!(
        attr(&m, "data-model-poster").as_deref(),
        Some("/media/robot.jpg")
    );
    assert_eq!(attr(&m, "class").as_deref(), Some("vitrine"));
    assert!(attr(&m, "data-revel-widget").is_some());
    assert!(make::model_has_button(&m, "reset") && make::model_has_button(&m, "fullscreen"));
    assert!(attr(&m, "data-mview").is_none());
    match &m {
        revel_model::Node::Element { id: i, .. } => assert_eq!(i.as_deref(), Some(id.as_str())),
        _ => unreachable!(),
    }
}

#[test]
fn blocs_prets_a_l_emploi() {
    let mut s = sample();
    let before = json(&s);
    let parent = Parent::of(&at(&s, "main"), Branch::Children);
    let mut inverses = Vec::new();
    for p in make::Preset::ALL
        .into_iter()
        .filter(|p| p.block().is_some())
    {
        let inv = apply(
            &mut s,
            &Command::InsertPreset {
                parent: parent.clone(),
                index: 0,
                preset: p,
                text: String::new(),
                per_layer: false,
            },
        )
        .unwrap_or_else(|e| panic!("{p:?} : {e}"));
        inverses.push(inv);
    }
    let c = css(&s);
    for sel in [
        ".bloc {",
        ".bloc-bouton--secondaire {",
        ".bloc-avantage__icone {",
        ".bloc-faq__reponse {",
        ".bloc-contact__ligne {",
    ] {
        assert!(c.contains(sel), "{sel}\n{c}");
    }
    assert_eq!(
        c.matches(".bloc {").count(),
        1,
        "règles communes une seule fois"
    );
    let txt = json(&s);
    assert!(txt.contains("Questions fréquentes") && txt.contains("\"data-icon\""));
    for inv in inverses.iter().rev() {
        apply(&mut s, inv).unwrap();
    }
    assert_eq!(json(&s), before);
    // Site en anglais : textes en anglais.
    let mut en = Site::new("Test", "en");
    en.pages.push(s.pages[0].clone());
    let n = make::Preset::BlockFaq.node(&en, "");
    assert!(
        serde_json::to_string(&n)
            .unwrap()
            .contains("Frequently asked questions")
    );
}

#[test]
fn langues_et_traductions() {
    // Langue ajoutée, réglée, retirée : chaque inverse rend le document identique.
    round_trip(
        Command::AddLocale {
            locale: revel_model::Locale::new("en"),
            index: None,
        },
        |s| assert_eq!(s.locales[0].code, "en"),
    );
    let mut s = sample();
    for bad in ["fr", "EN", "e", "en_US", "english"] {
        assert!(
            matches!(
                apply(
                    &mut s,
                    &Command::AddLocale {
                        locale: revel_model::Locale::new(bad),
                        index: None,
                    }
                ),
                Err(EditError::InvalidLocale(_))
            ),
            "{bad}"
        );
    }
    apply(
        &mut s,
        &Command::AddLocale {
            locale: revel_model::Locale::new("en"),
            index: None,
        },
    )
    .unwrap();
    assert!(
        apply(
            &mut s,
            &Command::AddLocale {
                locale: revel_model::Locale::new("en"),
                index: None,
            }
        )
        .is_err()
    );
    // Adresses de la langue réservées.
    assert!(matches!(
        apply(
            &mut s,
            &Command::SetPagePath {
                id: "accueil".into(),
                path: "/en/x/".into()
            }
        ),
        Err(EditError::PathTaken(_))
    ));
    let before = json(&s);
    let inv = apply(
        &mut s,
        &Command::SetLocale {
            code: "en".into(),
            name: Some(" Anglais ".into()),
            draft: true,
        },
    )
    .unwrap();
    assert_eq!(s.locales[0].label(), "Anglais");
    assert!(s.locales[0].draft);
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), before);
    assert_eq!(s.locales[0].label(), "English");

    // Traduction depuis le canevas : texte écrit, clé = texte de la langue principale regroupé.
    let h1 = at(&s, "h1");
    let t = expand(
        &s,
        &Command::Translate {
            locale: "en".into(),
            place: crate::locale::TextPlace::Text {
                parent: Parent::of(&h1, Branch::Children),
                index: 0,
            },
            text: " Hello ".into(),
        },
    )
    .unwrap();
    assert_eq!(
        t,
        Command::SetTranslation {
            locale: "en".into(),
            source: "Bonjour".into(),
            text: Some(" Hello ".into()),
            machine: false,
        }
    );
    let inv = apply(&mut s, &t).unwrap();
    assert_eq!(
        s.locales[0].texts.get("Bonjour").map(String::as_str),
        Some("Hello")
    );
    let texts = crate::locale::texts(&s);
    assert!(
        texts
            .iter()
            .any(|x| x.source == "Bonjour" && x.places == vec![page()])
    );
    assert!(texts.iter().any(|x| x.source == "Carte"));
    assert!(
        !texts
            .iter()
            .any(|x| x.source.trim() == "fin" && x.source != "fin")
    );
    // Site vu en anglais : même structure, texte traduit.
    let en = crate::locale::translate_site(&s, &s.locales[0].texts);
    assert!(json(&en).contains("\"Hello\""));
    assert_eq!(
        revel_model::ids::node_id(&en.pages[0].body[0]),
        revel_model::ids::node_id(&s.pages[0].body[0])
    );
    apply(&mut s, &inv).unwrap();
    assert!(s.locales[0].texts.is_empty());
    // Langue inconnue ; endroit sans texte.
    assert!(
        expand(
            &s,
            &Command::Translate {
                locale: "de".into(),
                place: crate::locale::TextPlace::Text {
                    parent: Parent::of(&h1, Branch::Children),
                    index: 0,
                },
                text: "Hallo".into(),
            }
        )
        .is_err()
    );
    // Retrait : la langue revient à sa place avec ses textes.
    apply(
        &mut s,
        &Command::SetTranslation {
            locale: "en".into(),
            source: "Carte".into(),
            text: Some("Card".into()),
            machine: false,
        },
    )
    .unwrap();
    let before = json(&s);
    let inv = apply(&mut s, &Command::RemoveLocale { code: "en".into() }).unwrap();
    assert!(s.locales.is_empty());
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), before);
}

#[test]
fn traduction_automatique_a_relire() {
    let mut s = sample();
    apply(
        &mut s,
        &Command::AddLocale {
            locale: revel_model::Locale::new("en"),
            index: None,
        },
    )
    .unwrap();
    let before = json(&s);
    let auto = |text: &str, machine: bool| Command::SetTranslation {
        locale: "en".into(),
        source: "Bonjour".into(),
        text: Some(text.into()),
        machine,
    };
    // Traduction automatique : marquée ; annuler retire texte et marque.
    let inv = apply(&mut s, &auto("Hello", true)).unwrap();
    assert!(s.locales[0].machine.contains("text:Bonjour"));
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), before);
    // Saisie après une traduction automatique : marque retirée, rétablie à l'annulation.
    apply(&mut s, &auto("Hello", true)).unwrap();
    let marked = json(&s);
    let inv = apply(&mut s, &auto("Hi", false)).unwrap();
    assert!(s.locales[0].machine.is_empty());
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), marked);
    // Marques posées et retirées par lot ; annuler ne touche que celles qui ont changé.
    let inv = apply(
        &mut s,
        &Command::MarkMachine {
            locale: "en".into(),
            keys: vec!["text:Bonjour".into(), "data:site.title".into()],
            on: false,
        },
    )
    .unwrap();
    assert!(s.locales[0].machine.is_empty());
    assert_eq!(
        inv,
        Command::MarkMachine {
            locale: "en".into(),
            keys: vec!["text:Bonjour".into()],
            on: true,
        }
    );
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), marked);
    // Mots gardés : espaces retirés, doublons et vides ignorés.
    let inv = apply(
        &mut s,
        &Command::SetNoTranslate {
            terms: vec![
                " Alunites ".into(),
                "".into(),
                "Alunites".into(),
                "Wattr".into(),
            ],
        },
    )
    .unwrap();
    assert_eq!(s.settings.no_translate, vec!["Alunites", "Wattr"]);
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), marked);
}

#[test]
fn historique_par_groupe() {
    let mut s = sample();
    apply(
        &mut s,
        &Command::AddLocale {
            locale: revel_model::Locale::new("en"),
            index: None,
        },
    )
    .unwrap();
    let before = json(&s);
    let mut h = crate::History::default();
    let tr = |source: &str, text: &str| Command::SetTranslation {
        locale: "en".into(),
        source: source.into(),
        text: Some(text.into()),
        machine: true,
    };
    let mut ex = |site: &mut revel_model::Site, c: &Command| apply(site, c);
    h.apply_grouped(&mut s, tr("Bonjour", "Hello"), "auto", &mut ex)
        .unwrap();
    h.apply_grouped(&mut s, tr("Carte", "Card"), "auto", &mut ex)
        .unwrap();
    assert_eq!(s.locales[0].texts.len(), 2);
    // Un seul retour en arrière pour tout le groupe ; rétablir refait tout.
    h.undo_with(&mut s, &mut ex).unwrap();
    assert_eq!(json(&s), before);
    assert!(!h.can_undo());
    h.redo_with(&mut s, &mut ex).unwrap();
    assert_eq!(s.locales[0].texts.len(), 2);
    // Autre commande entre deux lots : nouveau groupe, nouvelle étape.
    h.apply_with(&mut s, tr("Carte", "Map"), false, &mut ex)
        .unwrap();
    h.apply_grouped(&mut s, tr("Bonjour", "Hi"), "auto", &mut ex)
        .unwrap();
    h.undo_with(&mut s, &mut ex).unwrap();
    assert_eq!(
        s.locales[0].texts.get("Bonjour").map(String::as_str),
        Some("Hello")
    );
    assert_eq!(
        s.locales[0].texts.get("Carte").map(String::as_str),
        Some("Map")
    );
}

#[test]
fn reglages_du_site() {
    let mut s = sample();
    s.locales.push(revel_model::Locale::new("en"));
    let before = json(&s);
    let info = |name: &str, url: Option<&str>, lang: &str| Command::SetSiteInfo {
        name: name.into(),
        base_url: url.map(str::to_string),
        default_locale: lang.into(),
        typography: Some("fr".into()),
    };
    let inv = apply(
        &mut s,
        &info(" Alunites ", Some(" https://alunites.com/ "), "fr"),
    )
    .unwrap();
    assert_eq!(s.name, "Alunites");
    assert_eq!(s.base_url.as_deref(), Some("https://alunites.com"));
    assert_eq!(s.settings.typography.as_deref(), Some("fr"));
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), before);
    // Refusés : nom vide, adresse sans http(s), langue déjà utilisée par une autre langue.
    assert!(apply(&mut s, &info(" ", None, "fr")).is_err());
    assert!(apply(&mut s, &info("A", Some("alunites.com"), "fr")).is_err());
    assert!(apply(&mut s, &info("A", None, "en")).is_err());
    assert!(apply(&mut s, &info("A", None, "x y")).is_err());
    assert_eq!(json(&s), before);
    // Langue principale changée ; adresse retirée (vide).
    let inv = apply(&mut s, &info("A", Some(""), "de")).unwrap();
    assert_eq!(
        (s.default_locale.as_str(), s.base_url.as_deref()),
        ("de", None)
    );
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), before);
    // Code ajouté au site et à une page.
    let code = |head: &str| revel_model::CustomCode {
        head: head.into(),
        body: String::new(),
    };
    let inv = apply(
        &mut s,
        &Command::SetCode {
            page: None,
            code: code("<meta name=\"a\">\n"),
        },
    )
    .unwrap();
    assert_eq!(s.settings.code.head, "<meta name=\"a\">");
    apply(&mut s, &inv).unwrap();
    let inv = apply(
        &mut s,
        &Command::SetCode {
            page: Some("accueil".into()),
            code: code("<style></style>"),
        },
    )
    .unwrap();
    assert_eq!(s.pages[0].code.head, "<style></style>");
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), before);
    assert!(
        apply(
            &mut s,
            &Command::SetCode {
                page: Some("absente".into()),
                code: code("x"),
            }
        )
        .is_err()
    );
}

#[test]
fn selecteur_de_langue() {
    let mut s = sample();
    let main = at(&s, "main");
    let cmd = expand(
        &s,
        &Command::InsertPreset {
            parent: Parent::of(&main, Branch::Children),
            index: 0,
            preset: crate::make::Preset::LocaleSwitch,
            text: "Langues".into(),
            per_layer: false,
        },
    )
    .unwrap();
    apply(&mut s, &cmd).unwrap();
    let j = json(&s);
    assert!(
        j.contains("\"locales\"") && j.contains("data-revel-widget"),
        "{j}"
    );
    assert!(!css(&s).contains(".langue"));
}

#[test]
fn pages_d_une_collection() {
    let mut s = sample();
    s.collections.push(revel_model::Collection {
        id: "projets".into(),
        source: Default::default(),
        folder: "content/projets".into(),
        path: None,
        layout: None,
        props: Default::default(),
        filter: None,
        sort: None,
        fields: vec![],
    });
    let base = s.clone();
    let l = crate::make::collection_template(&s, "projets", "title");
    assert_eq!(l.id, "modele-projets");
    // Le modèle garde le titre du contenu et son texte (emplacement).
    let mut slot = false;
    revel_model::ids::walk(&l.body, &mut |n| slot |= matches!(n, Node::Slot));
    assert!(slot);
    let cmd = Command::Batch {
        commands: vec![
            Command::AddLayout {
                layout: l.clone(),
                index: None,
            },
            Command::SetCollectionPages {
                id: "projets".into(),
                path: Some("/projets/{{ slug }}/".into()),
                layout: Some(l.id.clone()),
            },
        ],
    };
    let inv = apply(&mut s, &cmd).unwrap();
    assert_eq!(
        s.collections[0].path.as_deref(),
        Some("/projets/{{ slug }}/")
    );
    assert_eq!(s.collections[0].layout.as_deref(), Some("modele-projets"));
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), json(&base));
    // Adresse sans partie propre à chaque contenu, gabarit inconnu : refusés.
    for (path, layout) in [("/projets/", None), ("/p/{{ slug }}/", Some("absent"))] {
        let r = apply(
            &mut s,
            &Command::SetCollectionPages {
                id: "projets".into(),
                path: Some(path.into()),
                layout: layout.map(String::from),
            },
        );
        assert!(r.is_err(), "{path}");
    }
}

#[test]
fn regle_ajoutee_deux_fois_reste_unique() {
    let mut s = sample();
    let add = |v: &str| Command::AddRule {
        selector: ".bouton".into(),
        media: None,
        decls: vec![revel_model::Decl {
            prop: "color".into(),
            value: v.into(),
            important: false,
        }],
    };
    let base = json(&s);
    let e1 = expand(&s, &add("red")).unwrap();
    let i1 = apply(&mut s, &e1).unwrap();
    // Deuxième réglage envoyé avant que le panneau ne connaisse la règle : même règle modifiée.
    let e2 = expand(&s, &add("blue")).unwrap();
    let i2 = apply(&mut s, &e2).unwrap();
    assert_eq!(
        s.style_rules().filter(|r| r.selector == ".bouton").count(),
        1
    );
    assert!(css(&s).contains(".bouton { color: blue; }"), "{}", css(&s));
    apply(&mut s, &i2).unwrap();
    assert!(css(&s).contains(".bouton { color: red; }"));
    apply(&mut s, &i1).unwrap();
    assert_eq!(json(&s), base);
}

#[test]
fn texte_mis_en_forme_modifie_d_un_bloc() {
    use crate::inline::{Piece, is_rich_host, rich_hosts, set_inline};
    let mut s = sample();
    // `<h2>Le <span class="accent">bureau</span> d’études</h2>` ajouté à la page.
    let h2 = el(
        "h2",
        &[],
        vec![
            text("Le "),
            el(
                "span",
                &[("class", "accent"), ("data-anim", "fade")],
                vec![text("bureau")],
            ),
            text(" d'études"),
        ],
    );
    s.pages[0].body.push(h2);
    s.ensure_ids();
    let h2_id = id_of(&s, "h2");
    let span_id = match address::node(
        &s,
        &Target {
            owner: page(),
            node: h2_id.clone(),
        },
    ) {
        Ok(Node::Element { children, .. }) => node_id(&children[1]).unwrap().to_string(),
        _ => panic!(),
    };
    let hosts = rich_hosts(&s);
    assert!(hosts.contains(&h2_id));
    // Texte avec une expression : modifié texte par texte.
    let p = address::node(
        &s,
        &Target {
            owner: page(),
            node: id_of(&s, "p"),
        },
    )
    .unwrap();
    assert!(!is_rich_host(p));
    let at = Target {
        owner: page(),
        node: h2_id.clone(),
    };
    let t = |s: &str| Piece::Text { text: s.into() };
    let span = |id: Option<&str>, kids: Vec<Piece>| Piece::Element {
        tag: "span".into(),
        id: id.map(String::from),
        class: None,
        href: None,
        target: None,
        css: None,
        text_style: None,
        children: kids,
    };
    // Contenu inchangé (typographie de la page comprise) : pas de commande.
    let same = vec![
        t("Le "),
        span(Some(&span_id), vec![t("bureau")]),
        t(" d’études"),
    ];
    assert_eq!(set_inline(&s, &at, &same, true).unwrap(), None);
    // Mot ajouté dans le span, mot mis en gras, copie du span collée à la fin.
    let base = json(&s);
    let new = vec![
        t("Le "),
        span(Some(&span_id), vec![t("grand bureau")]),
        Piece::Element {
            tag: "b".into(),
            id: None,
            class: None,
            href: None,
            target: None,
            css: None,
            text_style: None,
            children: vec![t(" d’études")],
        },
        span(Some(&span_id), vec![t(" !")]),
        Piece::Element {
            tag: "br".into(),
            id: None,
            class: None,
            href: None,
            target: None,
            css: None,
            text_style: None,
            children: vec![],
        },
    ];
    let cmd = set_inline(&s, &at, &new, true).unwrap().unwrap();
    let inv = apply(&mut s, &cmd).unwrap();
    let Node::Element { children, .. } = address::node(&s, &at).unwrap().clone() else {
        panic!()
    };
    assert_eq!(children.len(), 4, "{children:?}");
    // Span repris : même identifiant, mêmes attributs.
    assert_eq!(node_id(&children[1]), Some(span_id.as_str()));
    let Node::Element { attrs, .. } = &children[1] else {
        panic!()
    };
    assert_eq!(attrs.len(), 2);
    // Gras : `strong`, apostrophe de la source rétablie.
    let Node::Element {
        tag, children: b, ..
    } = &children[2]
    else {
        panic!()
    };
    assert_eq!(tag, "strong");
    assert_eq!(b, &vec![text(" d'études")]);
    // Copie : mêmes attributs, nouvel identifiant ; retour à la ligne final retiré.
    let Node::Element { id, attrs, .. } = &children[3] else {
        panic!()
    };
    assert_ne!(id.as_deref(), Some(span_id.as_str()));
    assert_eq!(attrs.len(), 2);
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), base);
    // Lien de la barre de mise en forme : adresse modifiée, lien retiré.
    let link = vec![Piece::Element {
        tag: "a".into(),
        id: None,
        class: None,
        href: Some("/contact/".into()),
        target: None,
        css: None,
        text_style: None,
        children: vec![t("Le bureau")],
    }];
    let cmd = set_inline(&s, &at, &link, false).unwrap().unwrap();
    apply(&mut s, &cmd).unwrap();
    let Node::Element { children, .. } = address::node(&s, &at).unwrap().clone() else {
        panic!()
    };
    let Node::Element { tag, attrs, .. } = &children[0] else {
        panic!()
    };
    assert_eq!(tag, "a");
    assert_eq!(attrs[0].value.as_deref(), Some("/contact/"));
}

/// Lettres mises en forme dans le canevas (D-233) : la partie devient un `span` à classe propre
/// dont la règle prend ses réglages ; réglée de nouveau, la même règle change ; style de texte
/// posé ; « Effacer la mise en forme » retire la partie et sa règle ; tout s'annule à l'identique.
#[test]
fn parties_mises_en_forme() {
    use crate::inline::{Piece, set_inline_at, set_text_pieces};
    let mut s = sample();
    s.settings.text_styles.push(revel_model::TextStyle {
        class: "ts-lead".into(),
        name: "Lead".into(),
    });
    let base = json(&s);
    let h1 = at(&s, "h1");
    let parent = crate::address::Parent {
        owner: page(),
        node: Some(h1.node.clone()),
        branch: Default::default(),
    };
    let t = |s: &str| Piece::Text { text: s.into() };
    let styled =
        |id: Option<&str>, css: &str, kids: Vec<Piece>| match Piece::element("span", id, kids) {
            Piece::Element {
                tag,
                id,
                class,
                href,
                target,
                children,
                ..
            } => Piece::Element {
                tag,
                id,
                class,
                href,
                target,
                css: Some(css.into()),
                text_style: None,
                children,
            },
            p => p,
        };
    // « Bon » en 56 px orange.
    let pieces = vec![
        styled(None, "font-size:56px;color:#c2410c", vec![t("Bon")]),
        t("jour"),
    ];
    let cmd = set_text_pieces(&s, &parent, 0, &pieces, false, None)
        .unwrap()
        .unwrap();
    let inv = apply(&mut s, &cmd).unwrap();
    assert!(
        css(&s).contains(".text-span { font-size: 56px; color: #c2410c; }"),
        "{}",
        css(&s)
    );
    let Node::Element { children, .. } = address::node(&s, &h1).unwrap().clone() else {
        panic!()
    };
    assert_eq!(children.len(), 2);
    let Node::Element {
        id: Some(span),
        attrs,
        ..
    } = &children[0]
    else {
        panic!()
    };
    assert_eq!(attrs[0].value.as_deref(), Some("text-span"));
    assert!(crate::inline::is_rich_host(address::node(&s, &h1).unwrap()));
    // Réglée de nouveau (taille seulement, sur la tablette) : règle de la même classe.
    let again = vec![
        styled(Some(span), "font-size:40px", vec![t("Bon")]),
        t("jour"),
    ];
    let cmd = set_inline_at(&s, &h1, &again, false, Some("(max-width: 991px)".into()))
        .unwrap()
        .unwrap();
    apply(&mut s, &cmd).unwrap();
    assert!(
        css(&s).contains("@media (max-width: 991px) {\n  .text-span { font-size: 40px; }"),
        "{}",
        css(&s)
    );
    // Couleur retirée, style de texte posé.
    let ts = vec![
        match styled(Some(span), "color:", vec![t("Bon")]) {
            Piece::Element {
                tag,
                id,
                class,
                href,
                target,
                css,
                children,
                ..
            } => Piece::Element {
                tag,
                id,
                class,
                href,
                target,
                css,
                text_style: Some("ts-lead".into()),
                children,
            },
            p => p,
        },
        t("jour"),
    ];
    let cmd = set_inline_at(&s, &h1, &ts, false, None).unwrap().unwrap();
    apply(&mut s, &cmd).unwrap();
    assert!(!css(&s).contains("#c2410c"));
    let Node::Element { children, .. } = address::node(&s, &h1).unwrap().clone() else {
        panic!()
    };
    let Node::Element { attrs, .. } = &children[0] else {
        panic!()
    };
    assert_eq!(attrs[0].value.as_deref(), Some("text-span ts-lead"));
    // Mise en forme effacée : la partie et ses règles (toutes largeurs) retirées.
    let cmd = set_inline_at(&s, &h1, &[t("Bonjour")], false, None)
        .unwrap()
        .unwrap();
    apply(&mut s, &cmd).unwrap();
    assert!(!css(&s).contains("text-span"), "{}", css(&s));
    // Partie copiée sur deux morceaux : la copie reçoit sa propre classe.
    let mut s2 = sample();
    let cmd = set_text_pieces(&s2, &parent, 0, &pieces, false, None)
        .unwrap()
        .unwrap();
    apply(&mut s2, &cmd).unwrap();
    let Node::Element { children, .. } = address::node(&s2, &h1).unwrap().clone() else {
        panic!()
    };
    let Node::Element { id: Some(sp), .. } = &children[0] else {
        panic!()
    };
    let two = vec![
        styled(Some(sp), "font-size:56px", vec![t("Bo")]),
        styled(Some(sp), "font-weight:700", vec![t("n")]),
        t("jour"),
    ];
    let cmd = set_inline_at(&s2, &h1, &two, false, None).unwrap().unwrap();
    apply(&mut s2, &cmd).unwrap();
    assert!(
        css(&s2).contains(".text-span-2 { font-weight: 700; }"),
        "{}",
        css(&s2)
    );
    assert!(!css(&s2).contains("text-span-3"), "{}", css(&s2));
    // Retour au départ.
    let _ = inv;
    let mut s3 = sample();
    s3.settings.text_styles = s.settings.text_styles.clone();
    let cmd = set_text_pieces(&s3, &parent, 0, &pieces, false, None)
        .unwrap()
        .unwrap();
    let inv = apply(&mut s3, &cmd).unwrap();
    apply(&mut s3, &inv).unwrap();
    assert_eq!(json(&s3), base);
}

/// Texte mis en forme (D-233) : un titre avec une partie l'est ; un menu fait de liens ne l'est pas
/// (ses liens restent des calques).
#[test]
fn texte_mis_en_forme_ou_menu() {
    use crate::inline::{is_rich_host, is_text_host};
    let h = el(
        "h1",
        &[],
        vec![
            text("Slow "),
            el("span", &[("class", "x")], vec![text("stories")]),
        ],
    );
    assert!(is_text_host(&h));
    let nav = el(
        "nav",
        &[],
        vec![
            el("a", &[("href", "/a/")], vec![text("A")]),
            el("a", &[("href", "/b/")], vec![text("B")]),
        ],
    );
    assert!(is_rich_host(&nav) && !is_text_host(&nav));
    let div = el(
        "div",
        &[],
        vec![text("Hello "), el("strong", &[], vec![text("you")])],
    );
    assert!(is_text_host(&div));
}

/// Bloc qui contient une horloge (D-158) : le texte enregistré de l'horloge reste celui du
/// document, pas l'heure affichée dans le canevas au moment de la saisie.
#[test]
fn bloc_avec_horloge() {
    use crate::inline::{Piece, set_inline};
    let mut s = sample();
    let p = el(
        "h3",
        &[],
        vec![
            text("Vol. 01 — "),
            el("span", &[("data-revel-clock", "time")], vec![text("12:00")]),
        ],
    );
    s.pages[0].body.push(p);
    s.ensure_ids();
    let at = Target {
        owner: page(),
        node: id_of(&s, "h3"),
    };
    let Ok(Node::Element { children, .. }) = address::node(&s, &at) else {
        panic!()
    };
    let clock = node_id(&children[1]).unwrap().to_string();
    let t = |s: &str| Piece::Text { text: s.into() };
    let pieces = vec![
        t("Vol. 02 — "),
        Piece::Element {
            tag: "span".into(),
            id: Some(clock.clone()),
            class: None,
            href: None,
            target: None,
            css: None,
            text_style: None,
            children: vec![t("14:37")],
        },
        t(" bloc"),
    ];
    let cmd = set_inline(&s, &at, &pieces, false).unwrap().unwrap();
    apply(&mut s, &cmd).unwrap();
    let Ok(Node::Element { children, .. }) = address::node(&s, &at) else {
        panic!()
    };
    assert_eq!(children[0], text("Vol. 02 — "));
    let Node::Element {
        id,
        attrs,
        children: k,
        ..
    } = &children[1]
    else {
        panic!()
    };
    assert_eq!(id.as_deref(), Some(clock.as_str()));
    assert_eq!(attrs[0].name, "data-revel-clock");
    assert_eq!(k, &vec![text("12:00")]);
    assert_eq!(children[2], text(" bloc"));
}

/// Éléments complexes du panneau Ajouter (Défilement, Carrousel, Diaporama, Barre de
/// navigation) : fermés, parties nommées, sans classe ni règle (D-159) ; annulés à l'identique.
#[test]
fn elements_complexes() {
    let mut s = sample();
    let before = json(&s);
    let parent = Parent::of(&at(&s, "main"), Branch::Children);
    let mut inverses = Vec::new();
    for (p, text) in [
        (make::Preset::Ticker, "Élément"),
        (make::Preset::Carousel, "Diapositive|Précédente|Suivante"),
        (make::Preset::Slideshow, "Diapositive|Précédente|Suivante"),
        (make::Preset::Navbar, "Marque|Menu|Accueil|Projets|Contact"),
    ] {
        inverses.push(
            apply(
                &mut s,
                &Command::InsertPreset {
                    parent: parent.clone(),
                    index: 0,
                    preset: p,
                    text: text.into(),
                    per_layer: false,
                },
            )
            .unwrap_or_else(|e| panic!("{p:?} : {e}")),
        );
    }
    // Fermés (un seul calque), parties nommées, aucune classe (D-159).
    let c = css(&s);
    assert!(!c.contains("carrousel") && !c.contains("barre-nav"), "{c}");
    let html = serde_json::to_string(&s.pages[0].body).unwrap();
    assert!(html.contains("ticker speed=60 pause") && html.contains("autoplay=5 loop"));
    assert!(html.contains("click class:is-open parent") && html.contains("Projets"));
    for part in [
        "track", "controls", "arrow", "dots", "count", "menu", "toggle",
    ] {
        assert!(
            html.contains(&format!("\"data-revel-part\",\"value\":\"{part}\"")),
            "{part}"
        );
    }
    assert_eq!(html.matches("\"data-revel-widget\"").count(), 4);
    for cls in ["carrousel", "diaporama", "defilement", "barre-nav"] {
        assert!(!html.contains(cls), "{cls}");
    }
    for inv in inverses.into_iter().rev() {
        apply(&mut s, &inv).unwrap();
    }
    assert_eq!(json(&s), before);
}

#[test]
fn proprietes_du_gabarit() {
    use revel_model::{PropDef, PropKind};
    let mut s = sample();
    s.layouts.push(revel_model::Layout {
        id: "layouts/base".into(),
        parent: None,
        props: Default::default(),
        fields: Vec::new(),
        body: vec![
            Node::If {
                id: None,
                cond: "not masquer".into(),
                then: vec![el(
                    "section",
                    &[("class", "appel")],
                    vec![text("Écrivez-nous")],
                )],
                otherwise: vec![],
            },
            el("main", &[], vec![Node::Slot]),
        ],
    });
    s.pages[0].layout = Some("layouts/base".into());
    s.pages[0]
        .props
        .insert("masquer".into(), serde_json::json!(true));
    s.ensure_ids();
    let flagged = |s: &Site| {
        editable::audit(s)
            .into_iter()
            .filter(|i| i.detail.contains("masquer"))
            .count()
    };
    // Variable de page lue par le gabarit : relevée (donnée de page et condition écrite).
    assert_eq!(flagged(&s), 2);
    let field = PropDef {
        options: Vec::new(),
        collection: None,
        name: "masquer".into(),
        label: Some("Masquer l'appel".into()),
        kind: PropKind::Switch,
        default: None,
    };
    let before = json(&s);
    let inv = apply(
        &mut s,
        &Command::SetLayoutFields {
            id: "layouts/base".into(),
            fields: vec![field.clone()],
        },
    )
    .unwrap();
    let after = json(&s);
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), before);
    apply(
        &mut s,
        &Command::SetLayoutFields {
            id: "layouts/base".into(),
            fields: vec![field.clone()],
        },
    )
    .unwrap();
    assert_eq!(json(&s), after);
    // Propriété du gabarit : valeur de la page et condition dans la forme de l'interface.
    assert_eq!(flagged(&s), 0);
    // Nom invalide ou en double : refusé.
    let mut twice = vec![field.clone(), field.clone()];
    assert!(
        apply(
            &mut s,
            &Command::SetLayoutFields {
                id: "layouts/base".into(),
                fields: std::mem::take(&mut twice),
            },
        )
        .is_err()
    );
    // Retrait : condition résolue avec la valeur par défaut (éteint : l'appel est affiché),
    // valeur des pages retirée.
    let cmd = make::remove_layout_field(&s, "layouts/base", "masquer").unwrap();
    let inv = apply(&mut s, &cmd).unwrap();
    assert!(s.layouts[0].fields.is_empty());
    assert!(!s.pages[0].props.contains_key("masquer"));
    assert!(
        !serde_json::to_string(&s.layouts[0].body)
            .unwrap()
            .contains("masquer")
    );
    apply(&mut s, &inv).unwrap();
    assert_eq!(s.layouts[0].fields.len(), 1);
    assert_eq!(
        s.pages[0].props.get("masquer"),
        Some(&serde_json::json!(true))
    );
}

#[test]
fn media_au_survol() {
    // En-tête : vidéo de fond et liste de contenus choisis dans deux collections.
    let mut s = Site::new("Essai", "fr");
    s.pages.push(Page {
        id: "accueil".into(),
        path: "/".into(),
        layout: None,
        props: Default::default(),
        computed: Default::default(),
        body: vec![el(
            "section",
            &[("class", "hero")],
            vec![
                el(
                    "video",
                    &[("class", "hero__video"), ("data-revel-hover-media", "")],
                    vec![],
                ),
                el(
                    "ol",
                    &[("class", "hero__list")],
                    vec![Node::Each {
                        id: None,
                        expr: r#"(collections.projets + collections.actualites) | by_slugs(["a", "b"])"#
                            .into(),
                        item: "it".into(),
                        children: vec![el(
                            "li",
                            &[],
                            vec![el(
                                "a",
                                &[("class", "hero__item"), ("href", "{{ it.url }}")],
                                vec![out("it.data.title")],
                            )],
                        )],
                        empty: vec![],
                    }],
                ),
                el("p", &[("class", "seul")], vec![text("Autre")]),
            ],
        )],
        draft: false,
        code: Default::default(),
        name: None,
    });
    s.ensure_ids();
    let video = at(&s, "video");
    let link = at(&s, "a");
    let each = hover::enclosing_each(&s, &link).unwrap();
    assert_eq!(each.1, "it");
    assert_eq!(hover::list_trigger(&s, &each.0), Some(link.clone()));
    let before = json(&s);
    let cmd = hover::connect_list(&s, &video, &each.0, "home_video", Some("cover")).unwrap();
    let inv = apply(&mut s, &cmd).unwrap();
    // Nom tiré de la classe du média ; l'élément de la liste le désigne, champs reliés.
    assert_eq!(
        hover::attr_of(&s, &video, hover::DISPLAY).as_deref(),
        Some("hero-video")
    );
    assert_eq!(hover::triggers(&s, "hero-video"), vec![link.clone()]);
    assert_eq!(
        hover::attr_of(&s, &link, hover::SRC).as_deref(),
        Some("{{ it.data.home_video }}")
    );
    assert_eq!(
        hover::field_of(&hover::attr_of(&s, &link, hover::POSTER).unwrap(), "it").as_deref(),
        Some("cover")
    );
    assert_eq!(
        hover::driving_list(&s, "hero-video").map(|(t, _)| t),
        Some(each.0.clone())
    );
    // Reliés aux champs de la liste : rien n'est relevé comme écrit dans le code.
    assert!(editable::audit(&s).is_empty(), "{:?}", editable::audit(&s));
    // Élément choisi un à un : il remplace la liste ; l'image d'attente n'est plus lue.
    let p = at(&s, "p");
    let one = hover::connect(&s, &video, &p, Some("/media/a.mp4"), None, false).unwrap();
    apply(&mut s, &one).unwrap();
    assert_eq!(hover::triggers(&s, "hero-video").len(), 2);
    // Retiré : média et éléments redeviennent ordinaires.
    let off = hover::disconnect(&s, &video).unwrap();
    apply(&mut s, &off).unwrap();
    assert!(hover::triggers(&s, "hero-video").is_empty());
    assert_eq!(hover::attr_of(&s, &video, hover::DISPLAY), None);
    assert_eq!(hover::attr_of(&s, &link, hover::SRC), None);
    // Annulation de la première liaison sur le site d'origine.
    let mut s2: Site = Site::from_json(&before).unwrap();
    let cmd = hover::connect_list(&s2, &video, &each.0, "home_video", None).unwrap();
    let inv2 = apply(&mut s2, &cmd).unwrap();
    apply(&mut s2, &inv2).unwrap();
    assert_eq!(json(&s2), before);
    let _ = inv;
    assert_eq!(hover::slug("Hero  vidéo__x"), "hero-vid-o-x");
    assert_eq!(hover::free_name(&s2, "Hero video"), "hero-video");
}

#[test]
fn onglets_et_panneaux_appaires() {
    let mut s = Site::new("Essai", "fr");
    let tab = |n: &str| {
        el(
            "button",
            &[("class", n), ("data-revel-tab", "")],
            vec![text(n)],
        )
    };
    let panel = |n: &str| el("video", &[("class", n), ("data-revel-panel", "")], vec![]);
    s.pages.push(Page {
        id: "accueil".into(),
        path: "/".into(),
        layout: None,
        props: Default::default(),
        computed: Default::default(),
        body: vec![el(
            "section",
            &[("class", "boite"), ("data-revel-tabs", "hover")],
            vec![
                el("div", &[], vec![panel("v1"), panel("v2"), panel("v3")]),
                el("ol", &[], vec![tab("t1"), tab("t2")]),
            ],
        )],
        draft: false,
        code: Default::default(),
        name: None,
    });
    s.ensure_ids();
    let boite = tabs::tabs_box(&s, &at(&s, "button")).unwrap();
    assert_eq!(boite, at(&s, "section"));
    let m = tabs::map(&s, &boite);
    assert_eq!((m.tabs.len(), m.panels.len(), m.repeated), (2, 3, false));
    // Trois panneaux pour deux onglets : le troisième revient au premier onglet.
    assert_eq!(m.panels_of(0).len(), 2);
    assert_eq!(m.tab_of(2), Some(m.tabs[0].clone()));
    assert_eq!(tabs::place_of(&s, &m, &m.panels[1]), Some((false, 1)));
}

#[test]
fn informations_du_site() {
    let mut s = sample();
    let before = json(&s);
    let path = |p: &str| p.split('.').map(str::to_string).collect::<Vec<_>>();
    // Valeur imbriquée créée : l'inverse retire l'objet créé.
    let inv = apply(
        &mut s,
        &Command::SetGlobal {
            path: path("site.address.street"),
            value: Some(serde_json::json!("7 rue Transversale")),
        },
    )
    .unwrap();
    assert_eq!(
        command::global_at(&s, &path("site.address.street")),
        Some(&serde_json::json!("7 rue Transversale"))
    );
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), before);
    // Valeur remplacée puis retirée, chaque fois annulable.
    apply(
        &mut s,
        &Command::SetGlobal {
            path: path("site.email"),
            value: Some(serde_json::json!("a@b.fr")),
        },
    )
    .unwrap();
    let mid = json(&s);
    let inv = apply(
        &mut s,
        &Command::SetGlobal {
            path: path("site.email"),
            value: Some(serde_json::json!("c@d.fr")),
        },
    )
    .unwrap();
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), mid);
    let inv = apply(
        &mut s,
        &Command::SetGlobal {
            path: path("site.email"),
            value: None,
        },
    )
    .unwrap();
    assert_eq!(command::global_at(&s, &path("site.email")), None);
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), mid);
    assert!(
        apply(
            &mut s,
            &Command::SetGlobal {
                path: vec!["a.b".into()],
                value: None
            }
        )
        .is_err()
    );
}

#[test]
fn menu_du_site_tire_des_liens() {
    let mut s = sample();
    let li = |t: &str, u: &str| {
        el(
            "li",
            &[],
            vec![el(
                "a",
                &[("href", u), ("data-revel-current", "section")],
                vec![text(t)],
            )],
        )
    };
    s.pages[0].body.push(el(
        "ul",
        &[("class", "nav")],
        vec![li("Agence", "/agence/"), li("Projets", "/projets/")],
    ));
    s.pages[0].body.push(el(
        "ol",
        &[("class", "menu")],
        vec![
            li("Accueil", "/"),
            li("Agence", "/agence/"),
            li("Projets", "/projets/"),
        ],
    ));
    s.data_dir = None;
    s.ensure_ids();
    let ul = at(&s, "ul");
    assert_eq!(siteinfo::link_items(&s, &ul).len(), 2);
    let cmd = siteinfo::use_menu(&s, &ul, "principal", None).unwrap();
    apply(&mut s, &cmd).unwrap();
    let site_obj = s.data.get("site").cloned().unwrap();
    let menus = siteinfo::menus(&site_obj);
    assert_eq!(menus[0].0, "principal");
    assert_eq!(menus[0].1.len(), 2);
    // Deuxième liste reliée au même menu : « Accueil », hors du menu, reste écrit.
    let ol = at(&s, "ol");
    let cmd = siteinfo::use_menu(&s, &ol, "principal", Some(&menus[0].1)).unwrap();
    apply(&mut s, &cmd).unwrap();
    let Ok(Node::Element { children, .. }) = address::node(&s, &ol) else {
        panic!()
    };
    assert_eq!(children.len(), 2);
    assert!(matches!(&children[1], Node::Each { expr, .. } if expr == "site.menus.principal"));
    // Plus rien d'écrit dans le code : liste du menu, lien et texte reliés.
    let issues: Vec<_> = editable::audit(&s)
        .into_iter()
        .filter(|i| i.detail.contains("site.") || i.detail.contains("lien"))
        .collect();
    assert!(issues.is_empty(), "{issues:?}");
    assert_eq!(
        siteinfo::key_from("Horaires d'ouverture"),
        "horaires_d_ouverture"
    );
    assert_eq!(
        siteinfo::values(
            &serde_json::json!({"email": "a@b.fr", "address": {"city": "Lyon"}, "menus": {"x": []}})
        )
        .len(),
        2
    );
}

#[test]
fn informations_du_site_comptees() {
    let mut s = sample();
    s.pages[0].body.push(el("p", &[], vec![out("site.phone")]));
    s.pages[0].body.push(el(
        "a",
        &[("href", "tel:{{ site.phone | tel }}")],
        vec![out("site.phones")],
    ));
    let p = vec!["phone".to_string()];
    assert_eq!(siteinfo::uses(&s, &p), 2);
}

#[test]
fn emplacement_personnalise_puis_retabli() {
    // D-118 : emplacement d'un composant posé, contenu par défaut copié dans une utilisation
    // (modifiable à cet endroit), puis retiré ; tout annulable.
    let mut s = Site::new("t", "fr");
    s.components.push(Component::new(
        "groupe",
        vec![el(
            "section",
            &[("class", "g")],
            vec![el(
                "ul",
                &[("class", "l")],
                vec![
                    el("li", &[], vec![text("Un")]),
                    el("li", &[], vec![text("Deux")]),
                ],
            )],
        )],
    ));
    let mut p: revel_model::Page =
        serde_json::from_value(serde_json::json!({"id": "index", "path": "/", "body": []}))
            .unwrap();
    p.body.push(Node::Use {
        id: Some("u1".into()),
        component: "groupe".into(),
        args: Default::default(),
        variant: None,
        attrs: vec![],
        children: vec![],
    });
    s.pages.push(p);
    s.ensure_ids();
    let before = s.clone();
    let ul = revel_model::ids::node_id(match &s.components[0].body[0] {
        Node::Element { children, .. } => &children[0],
        _ => panic!(),
    })
    .unwrap()
    .to_string();
    let comp = |node: &str| Target {
        owner: Owner::Component("groupe".into()),
        node: node.into(),
    };
    let cmd = crate::make::set_slot(&s, &comp(&ul), true).unwrap();
    let inv1 = apply(&mut s, &cmd).unwrap();
    assert!(crate::make::slot_of(&s.components[0]).is_some());
    let at = Target {
        owner: Owner::Page("index".into()),
        node: "u1".into(),
    };
    let cmd = crate::make::customize_slot(&s, &at).unwrap();
    let inv2 = apply(&mut s, &cmd).unwrap();
    let Node::Use { children, .. } = crate::address::node(&s, &at).unwrap() else {
        panic!()
    };
    assert_eq!(children.len(), 2);
    // Contenu propre adressable dans la page (texte modifiable).
    let li = revel_model::ids::node_id(&children[0]).unwrap().to_string();
    assert!(
        crate::address::node(
            &s,
            &Target {
                owner: Owner::Page("index".into()),
                node: li
            }
        )
        .is_ok()
    );
    let reset = crate::make::reset_slot(&s, &at).unwrap();
    let inv3 = apply(&mut s, &reset).unwrap();
    let Node::Use { children, .. } = crate::address::node(&s, &at).unwrap() else {
        panic!()
    };
    assert!(children.is_empty());
    for inv in [inv3, inv2, inv1] {
        apply(&mut s, &inv).unwrap();
    }
    assert_eq!(s, before);
}

#[test]
fn image_ajoutee_au_defilement() {
    // D-123 : une image ajoutée à un défilement copie le dernier logo (cadre et classe compris)
    // avec la nouvelle image ; un défilement vide reçoit une image seule.
    let mut s = Site::new("t", "fr");
    let logo = |src: &str| {
        el(
            "div",
            &[("class", "logo")],
            vec![Node::Image(revel_model::ImageNode {
                src: format!("\"{src}\""),
                alt: Some("\"A\"".into()),
                class: Some("\"logo-image\"".into()),
                ..Default::default()
            })],
        )
    };
    let mut p: revel_model::Page =
        serde_json::from_value(serde_json::json!({"id": "index", "path": "/", "body": []}))
            .unwrap();
    p.body.push(el(
        "div",
        &[("data-revel-loop", "ticker")],
        vec![logo("/media/a.svg"), logo("/media/b.svg")],
    ));
    p.body
        .push(el("div", &[("data-revel-loop", "ticker")], vec![]));
    s.pages.push(p);
    s.ensure_ids();
    let before = s.clone();
    let ids: Vec<String> = (0..2)
        .map(|i| node_id(&s.pages[0].body[i]).unwrap().to_string())
        .collect();
    let at = Target {
        owner: Owner::Page("index".into()),
        node: ids[0].clone(),
    };
    let (cmd, new_id) = crate::make::add_image_item(&s, &at, "/media/c.svg", "C").unwrap();
    let inv = apply(&mut s, &cmd).unwrap();
    let Node::Element { children, .. } = &s.pages[0].body[0] else {
        panic!()
    };
    assert_eq!(children.len(), 3);
    assert_eq!(node_id(&children[2]), Some(new_id.as_str()));
    let img = crate::make::first_image(&children[2]).unwrap();
    assert_eq!(img.src, "\"/media/c.svg\"");
    assert_eq!(img.alt.as_deref(), Some("\"C\""));
    assert_eq!(img.class.as_deref(), Some("\"logo-image\""));
    assert_ne!(img.id, crate::make::first_image(&children[1]).unwrap().id);
    apply(&mut s, &inv).unwrap();
    assert_eq!(s, before);
    let empty = Target {
        owner: Owner::Page("index".into()),
        node: ids[1].clone(),
    };
    let (cmd, _) = crate::make::add_image_item(&s, &empty, "/media/d.svg", "").unwrap();
    apply(&mut s, &cmd).unwrap();
    let Node::Element { children, .. } = &s.pages[0].body[1] else {
        panic!()
    };
    assert!(matches!(&children[0], Node::Image(i) if i.src == "\"/media/d.svg\""));
}

#[test]
fn onglet_ajoute_et_retire_avec_ses_panneaux() {
    // D-123 : deux séries de panneaux (texte, image) suivent les onglets ; un onglet ajouté copie
    // le dernier onglet et son panneau dans chaque série ; un onglet retiré emporte les siens.
    let mut s = Site::new("Essai", "fr");
    let tab = |n: &str| el("button", &[("data-revel-tab", "")], vec![text(n)]);
    let panel = |n: &str| el("p", &[("data-revel-panel", "")], vec![text(n)]);
    s.pages.push(Page {
        id: "accueil".into(),
        path: "/".into(),
        layout: None,
        props: Default::default(),
        computed: Default::default(),
        body: vec![el(
            "section",
            &[("data-revel-tabs", "")],
            vec![
                el("div", &[], vec![tab("A"), tab("B")]),
                el("div", &[], vec![panel("a1"), panel("b1")]),
                el("div", &[], vec![panel("a2"), panel("b2")]),
            ],
        )],
        draft: false,
        code: Default::default(),
        name: None,
    });
    s.ensure_ids();
    let before = s.clone();
    let boite = at(&s, "section");
    let cmd = tabs::add_tab(&s, &boite).unwrap();
    let inv = apply(&mut s, &cmd).unwrap();
    let m = tabs::map(&s, &boite);
    assert_eq!((m.tabs.len(), m.panels.len()), (3, 6));
    // Le nouvel onglet montre les copies de « b1 » et « b2 ».
    let texts = |t: &Target| match revel_edit_node(&s, t) {
        Node::Element { children, .. } => match &children[0] {
            Node::Text { text } => text.clone(),
            _ => String::new(),
        },
        _ => String::new(),
    };
    let shown: Vec<String> = m.panels_of(2).iter().map(texts).collect();
    assert_eq!(shown, vec!["b1", "b2"]);
    apply(&mut s, &inv).unwrap();
    assert_eq!(s, before);
    let cmd = tabs::remove_tab(&s, &boite, 0).unwrap();
    apply(&mut s, &cmd).unwrap();
    let m = tabs::map(&s, &boite);
    assert_eq!((m.tabs.len(), m.panels.len()), (1, 2));
    assert!(tabs::remove_tab(&s, &boite, 0).is_none());
}

fn revel_edit_node<'a>(s: &'a Site, t: &Target) -> &'a Node {
    crate::address::node(s, t).unwrap()
}

#[test]
fn icones_rangees_et_svg_importe_nettoye() {
    // D-125 : chaque icône dans un onglet, au moins 80 icônes ; SVG importé sans script ni
    // gestionnaire d'événement.
    let grouped: Vec<&str> = icons::GROUPS
        .iter()
        .flat_map(|(_, l)| l.iter().copied())
        .collect();
    assert!(
        icons::ICONS.iter().all(|(n, _)| grouped.contains(n)),
        "icône hors onglet"
    );
    assert!(
        grouped.iter().all(|n| icons::icon(n).is_some()),
        "onglet sans dessin"
    );
    assert!(icons::ICONS.len() >= 80);
    let svg = r#"<?xml version="1.0"?><svg xmlns="http://www.w3.org/2000/svg" width="32" height="16" onload="alert(1)"><script>alert(2)</script><path d="M0 0h4" onclick='x()'/><a href="javascript:alert(3)"><circle r="2"/></a></svg>"#;
    let (vb, inner) = icons::clean_svg(svg).unwrap();
    assert_eq!(vb, "0 0 32 16");
    assert!(
        !inner.contains("script") && !inner.contains("onclick") && !inner.contains("javascript:"),
        "{inner}"
    );
    assert!(
        inner.contains(r#"<path d="M0 0h4"/>"#)
            || inner.contains(r#"<path d="M0 0h4" />"#)
            || inner.contains(r#"<path d="M0 0h4"/>"#.replace("/>", " />").as_str()),
        "{inner}"
    );
    let (vb, _) = icons::clean_svg(r#"<svg viewBox="0 0 24 24"><path d="M1 1"/></svg>"#).unwrap();
    assert_eq!(vb, "0 0 24 24");
    assert!(icons::clean_svg("<p>pas un svg</p>").is_none());
}

#[test]
fn fonction_d_un_outil_garde_le_media() {
    // D-172 : la vidéo devient un lecteur puis un média des éléments survolés ; son adresse et son
    // image de couverture sont reprises ; l'annulation rend le site d'origine.
    let mut s = sample();
    let parent = Parent::of(&at(&s, "main"), Branch::Children);
    apply(
        &mut s,
        &Command::InsertPreset {
            parent: parent.clone(),
            index: 0,
            preset: make::Preset::Video,
            text: String::new(),
            per_layer: false,
        },
    )
    .unwrap();
    let id = match &address::list(&s, &parent).unwrap()[0] {
        Node::Element { id, .. } => id.clone().unwrap(),
        n => panic!("{n:?}"),
    };
    let t = Target {
        owner: parent.owner.clone(),
        node: id,
    };
    apply(
        &mut s,
        &Command::SetAttr {
            at: t.clone(),
            name: "src".into(),
            value: Some("/media/film.mp4".into()),
        },
    )
    .unwrap();
    apply(
        &mut s,
        &Command::SetAttr {
            at: t,
            name: "poster".into(),
            value: Some("/media/film.jpg".into()),
        },
    )
    .unwrap();
    let before = json(&s);
    let inv = apply(
        &mut s,
        &Command::ConvertPreset {
            parent: parent.clone(),
            index: 0,
            preset: make::Preset::VideoPlayer,
            text: "Lire".into(),
        },
    )
    .unwrap();
    let n = address::list(&s, &parent).unwrap()[0].clone();
    let body = serde_json::to_string(&n).unwrap();
    assert!(
        body.contains("\"data-revel-video\",\"value\":\"/media/film.mp4\""),
        "{body}"
    );
    assert!(body.contains("\\\"/media/film.jpg\\\""), "{body}");
    assert_eq!(make::media_of(&n).video.as_deref(), Some("/media/film.mp4"));
    apply(&mut s, &inv).unwrap();
    assert_eq!(json(&s), before);
}

#[test]
fn fonction_d_un_outil_garde_le_cadre() {
    // Demande du 12/12/2026 : image passée en image révélée puis revenue en image. Taille (classe),
    // texte alternatif, action au clic, nom du calque et réglages de l'image gardés ; classes des
    // outils (`revele`…) laissées à l'outil ; l'annulation rend le site d'origine.
    let mut s = sample();
    let parent = Parent::of(&at(&s, "main"), Branch::Children);
    apply(
        &mut s,
        &Command::Insert {
            parent: parent.clone(),
            index: 0,
            node: Node::Image(revel_model::ImageNode {
                id: Some("av".into()),
                src: "\"/media/portrait.png\"".into(),
                alt: Some("\"Portrait\"".into()),
                class: Some("\"profile-avatar round\"".into()),
                loading: Some("\"eager\"".into()),
                widths: Some("\"112\"".into()),
                name: Some("Avatar".into()),
                attrs: vec![revel_model::Attr {
                    name: "data-revel-on".into(),
                    value: Some("click zoom:zoom:one:caption+count:0b0b0c@92 self".into()),
                    when: None,
                }],
                ..Default::default()
            }),
        },
    )
    .unwrap();
    let before = json(&s);
    let convert = |s: &mut Site, preset| {
        apply(
            s,
            &Command::ConvertPreset {
                parent: parent.clone(),
                index: 0,
                preset,
                text: String::new(),
            },
        )
        .unwrap()
    };
    let inv1 = convert(&mut s, make::Preset::Reveal);
    let n = address::list(&s, &parent).unwrap()[0].clone();
    let Node::Element {
        attrs, children, ..
    } = &n
    else {
        panic!("{n:?}")
    };
    let get = |name: &str| {
        attrs
            .iter()
            .find(|a| a.name == name)
            .and_then(|a| a.value.clone())
    };
    // Site sans classes (mode par défaut) : allure de l'outil par `data-revel-base`.
    assert_eq!(get("class").as_deref(), Some("profile-avatar round"));
    assert_eq!(get("data-revel-base").as_deref(), Some("reveal"));
    assert!(get("data-revel-on").is_some_and(|v| v.starts_with("click zoom")));
    assert_eq!(get(revel_model::LAYER_NAME_ATTR).as_deref(), Some("Avatar"));
    let Node::Image(under) = &children[0] else {
        panic!("{children:?}")
    };
    assert_eq!(under.src, "\"/media/portrait.png\"");
    assert_eq!(under.alt.as_deref(), Some("\"Portrait\""));
    assert!(
        under
            .class
            .as_deref()
            .is_none_or(|c| !c.contains("profile"))
    );
    assert_eq!(under.widths.as_deref(), Some("\"112\""));
    let inv2 = convert(&mut s, make::Preset::Image);
    let Node::Image(img) = &address::list(&s, &parent).unwrap()[0] else {
        panic!()
    };
    assert_eq!(img.src, "\"/media/portrait.png\"");
    assert_eq!(img.alt.as_deref(), Some("\"Portrait\""));
    assert_eq!(img.class.as_deref(), Some("\"profile-avatar round\""));
    assert_eq!(img.loading.as_deref(), Some("\"eager\""));
    assert_eq!(img.widths.as_deref(), Some("\"112\""));
    assert_eq!(img.name.as_deref(), Some("Avatar"));
    let names: Vec<&str> = img.attrs.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["data-revel-on"]);
    apply(&mut s, &inv2).unwrap();
    apply(&mut s, &inv1).unwrap();
    assert_eq!(json(&s), before);
    // Vidéo -> lecteur -> média au survol -> vidéo : classe (style du calque), animation et nom
    // gardés à chaque changement (demande du 13/12/2026 : tous les outils concernés).
    let vid = Node::Element {
        id: Some("vd".into()),
        tag: "video".into(),
        attrs: vec![
            revel_model::Attr {
                name: "class".into(),
                value: Some("film-7x2k".into()),
                when: None,
            },
            revel_model::Attr {
                name: "src".into(),
                value: Some("/media/film.mp4".into()),
                when: None,
            },
            revel_model::Attr {
                name: "data-revel-appear".into(),
                value: Some("fade dur=1".into()),
                when: None,
            },
            revel_model::Attr {
                name: revel_model::LAYER_NAME_ATTR.into(),
                value: Some("Film".into()),
                when: None,
            },
        ],
        children: vec![],
    };
    apply(
        &mut s,
        &Command::Insert {
            parent: parent.clone(),
            index: 0,
            node: vid,
        },
    )
    .unwrap();
    for preset in [
        make::Preset::VideoPlayer,
        make::Preset::HoverMedia,
        make::Preset::Video,
    ] {
        convert(&mut s, preset);
        let n = address::list(&s, &parent).unwrap()[0].clone();
        let Node::Element { attrs, .. } = &n else {
            panic!("{n:?}")
        };
        let get = |name: &str| {
            attrs
                .iter()
                .find(|a| a.name == name)
                .and_then(|a| a.value.clone())
        };
        assert!(
            get("class").is_some_and(|c| c.split_whitespace().any(|x| x == "film-7x2k")),
            "{preset:?} {n:?}"
        );
        assert_eq!(
            get("data-revel-appear").as_deref(),
            Some("fade dur=1"),
            "{preset:?}"
        );
        assert_eq!(
            get(revel_model::LAYER_NAME_ATTR).as_deref(),
            Some("Film"),
            "{preset:?}"
        );
        assert_eq!(
            make::media_of(&n).video.as_deref(),
            Some("/media/film.mp4"),
            "{preset:?}"
        );
    }
}

#[test]
fn fonction_d_un_outil_garde_le_cadre_video() {
    // Même règle pour la vidéo, le lecteur et le média au survol : classes, animation, nom du
    // calque gardés d'une forme à l'autre (aller-retour compris).
    let mut s = sample();
    let parent = Parent::of(&at(&s, "main"), Branch::Children);
    apply(
        &mut s,
        &Command::InsertPreset {
            parent: parent.clone(),
            index: 0,
            preset: make::Preset::Video,
            text: String::new(),
            per_layer: false,
        },
    )
    .unwrap();
    let id = match &address::list(&s, &parent).unwrap()[0] {
        Node::Element { id, .. } => id.clone().unwrap(),
        n => panic!("{n:?}"),
    };
    let t = Target {
        owner: parent.owner.clone(),
        node: id,
    };
    for (name, value) in [
        ("class", "film-hero wide"),
        ("data-revel-appear", "fade dur=1"),
        (revel_model::LAYER_NAME_ATTR, "Film"),
        ("src", "/media/film.mp4"),
    ] {
        apply(
            &mut s,
            &Command::SetAttr {
                at: t.clone(),
                name: name.into(),
                value: Some(value.into()),
            },
        )
        .unwrap();
    }
    let keep = |n: &Node| {
        let Node::Element { attrs, .. } = n else {
            panic!("{n:?}")
        };
        let get = |k: &str| {
            attrs
                .iter()
                .find(|a| a.name == k)
                .and_then(|a| a.value.clone())
        };
        assert!(
            get("class").is_some_and(|c| c.contains("film-hero") && c.contains("wide")),
            "{attrs:?}"
        );
        assert_eq!(get("data-revel-appear").as_deref(), Some("fade dur=1"));
        assert_eq!(get(revel_model::LAYER_NAME_ATTR).as_deref(), Some("Film"));
    };
    for p in [
        make::Preset::VideoPlayer,
        make::Preset::HoverMedia,
        make::Preset::Video,
    ] {
        apply(
            &mut s,
            &Command::ConvertPreset {
                parent: parent.clone(),
                index: 0,
                preset: p,
                text: String::new(),
            },
        )
        .unwrap();
        keep(&address::list(&s, &parent).unwrap()[0]);
    }
}

#[test]
fn composant_copie_et_composant_vide() {
    // D-196 : « Coller » un composant copié (nouveaux identifiants, nom « (copie) ») et
    // « Nouveau composant » (cadre vide).
    let mut s = sample();
    s.components.push(Component::new(
        "carte",
        vec![el("article", &[], vec![el("h3", &[], vec![text("Titre")])])],
    ));
    s.ensure_ids();
    let copy = make::duplicate_component(&s, "carte", "copie").unwrap();
    assert_eq!(copy.id, "carte-copie");
    assert_eq!(copy.name.as_deref(), Some("carte (copie)"));
    let ids = s.node_ids();
    let mut fresh = Vec::new();
    revel_model::ids::walk(&copy.body, &mut |n| {
        fresh.extend(node_id(n).map(str::to_string))
    });
    assert_eq!(fresh.len(), 2);
    assert!(fresh.iter().all(|i| !ids.contains(i)), "{fresh:?}");
    apply(
        &mut s,
        &Command::AddComponent {
            component: copy,
            index: None,
        },
    )
    .unwrap();
    let empty = make::empty_component(&s, "Bandeau promo");
    assert_eq!(empty.id, "bandeau-promo");
    assert_eq!(empty.name.as_deref(), Some("Bandeau promo"));
    assert!(
        matches!(empty.body.as_slice(), [Node::Element { tag, children, .. }] if tag == "div" && children.is_empty())
    );
    apply(
        &mut s,
        &Command::AddComponent {
            component: empty,
            index: None,
        },
    )
    .unwrap();
    assert!(make::duplicate_component(&s, "absent", "copie").is_err());
}

#[test]
fn lien_ajoute_et_renomme() {
    // Audit M6 : « Ajouter un lien » pose un lien vers une page choisie (plus une copie du
    // dernier), et un lien se renomme depuis la liste.
    let mut s = sample();
    s.pages[0].body = vec![el(
        "nav",
        &[],
        vec![
            el(
                "a",
                &[("href", "/"), ("class", "lien")],
                vec![text("Accueil")],
            ),
            el(
                "a",
                &[
                    ("href", "/projets/"),
                    ("class", "lien"),
                    ("aria-current", "page"),
                ],
                vec![el("span", &[], vec![text("Projets")])],
            ),
        ],
    )];
    s.ensure_ids();
    let owner = Owner::Page(s.pages[0].id.clone());
    let nav = Target {
        owner: owner.clone(),
        node: node_id(&s.pages[0].body[0]).unwrap().to_string(),
    };
    let (cmd, id) = make::add_link_item(&s, &nav, "Contact", "/contact/").unwrap();
    apply(&mut s, &cmd).unwrap();
    let json = serde_json::to_string(&s.pages[0].body).unwrap();
    assert!(
        json.contains(r#""value":"/contact/""#) && json.contains("Contact"),
        "{json}"
    );
    assert_eq!(json.matches("aria-current").count(), 1, "{json}");
    assert_eq!(json.matches("Projets").count(), 1, "{json}");
    let added = Target {
        owner: owner.clone(),
        node: id,
    };
    let cmd = make::rename_link_item(&s, &added, "Nous écrire").unwrap();
    apply(&mut s, &cmd).unwrap();
    let json = serde_json::to_string(&s.pages[0].body).unwrap();
    assert!(
        json.contains("Nous écrire") && !json.contains("Contact\""),
        "{json}"
    );
    assert!(json.contains(r#""tag":"span""#), "{json}");
}

#[test]
fn champs_de_formulaire() {
    // Audit M7 : liste des champs d'un formulaire, champ ajouté avant le bouton d'envoi avec
    // les classes des champs déjà là, valeurs d'une liste déroulante.
    use crate::formfields::{self, FieldKind};
    let mut s = sample();
    s.pages[0].body = vec![el(
        "form",
        &[("class", "formulaire")],
        vec![
            el(
                "div",
                &[],
                vec![el(
                    "label",
                    &[("class", "champ")],
                    vec![
                        el("span", &[("class", "champ__libelle")], vec![text("Nom")]),
                        el(
                            "input",
                            &[
                                ("class", "champ__saisie"),
                                ("type", "text"),
                                ("name", "nom"),
                                ("required", ""),
                            ],
                            vec![],
                        ),
                    ],
                )],
            ),
            el("button", &[("type", "submit")], vec![text("Envoyer")]),
        ],
    )];
    s.ensure_ids();
    let owner = Owner::Page(s.pages[0].id.clone());
    let form = Target {
        owner: owner.clone(),
        node: node_id(&s.pages[0].body[0]).unwrap().to_string(),
    };
    let list = formfields::fields(&s.pages[0].body[0]);
    assert_eq!(list.len(), 1);
    assert_eq!(
        (list[0].label.as_str(), list[0].kind, list[0].required),
        ("Nom", FieldKind::Text, true)
    );
    let (cmd, _) = formfields::add_field(
        &s,
        &form,
        FieldKind::Dropdown,
        "Sujet",
        &["Devis".to_string(), "Autre".to_string()],
    )
    .unwrap();
    apply(&mut s, &cmd).unwrap();
    let (cmd, _) = formfields::add_field(&s, &form, FieldKind::Email, "Nom", &[]).unwrap();
    apply(&mut s, &cmd).unwrap();
    let list = formfields::fields(&s.pages[0].body[0]);
    assert_eq!(
        list.iter()
            .map(|f| (f.label.as_str(), f.kind, f.name.as_str()))
            .collect::<Vec<_>>(),
        vec![
            ("Nom", FieldKind::Text, "nom"),
            ("Sujet", FieldKind::Dropdown, "sujet"),
            ("Nom", FieldKind::Email, "nom_2"),
        ]
    );
    assert_eq!(list[1].options, vec!["Devis", "Autre"]);
    // Avant le bouton d'envoi, avec les classes du champ d'origine.
    let Node::Element { children, .. } = &s.pages[0].body[0] else {
        panic!()
    };
    assert!(matches!(children.last(), Some(Node::Element { tag, .. }) if tag == "button"));
    let json = serde_json::to_string(&children[1]).unwrap();
    assert!(
        json.contains("champ__libelle")
            && json.contains("champ__saisie")
            && json.contains(r#""value":"champ""#),
        "{json}"
    );
    // Valeurs remplacées, champ rendu obligatoire.
    let select = Target {
        owner: owner.clone(),
        node: list[1].control.clone(),
    };
    let cmd = formfields::set_options(&s, &select, &["A".into(), "B".into(), "C".into()]).unwrap();
    apply(&mut s, &cmd).unwrap();
    apply(&mut s, &formfields::set_required(&select, true)).unwrap();
    let f = &formfields::fields(&s.pages[0].body[0])[1];
    assert_eq!(f.options, vec!["A", "B", "C"]);
    assert!(f.required);
    // Case et boutons radio.
    for (k, n) in [(FieldKind::Checkbox, 4), (FieldKind::Radio, 5)] {
        let (cmd, _) =
            formfields::add_field(&s, &form, k, "Accord", &["Oui".into(), "Non".into()]).unwrap();
        apply(&mut s, &cmd).unwrap();
        let l = formfields::fields(&s.pages[0].body[0]);
        assert_eq!(l.len(), n);
        assert_eq!(l[n - 1].kind, k);
    }
}

#[test]
fn filtres_de_liste_relies_a_un_champ() {
    // D-202 : groupe relié à une liste de la page et à un champ ; boutons tirés du champ, liste
    // marquée, étiquettes posées ; « Tout » renommé puis retiré ; plusieurs valeurs.
    use crate::listfilters::{self, MULTI};
    let mut s = sample();
    let col = "projets";
    s.pages[0].body = revel_markup::parse(
        &format!(
            r#"<div class="filtres" data-revel-filters="filtre"><button class="filtre" type="button" data-revel-filter="">Tout</button><button class="filtre" type="button" data-revel-filter="option-1">1</button></div><div class="grille">{{% for item in collections.{col} %}}<article class="carte">{{{{ item.data.title }}}}</article>{{% endfor %}}</div>"#
        ),
        &Default::default(),
    )
    .unwrap()
    .nodes;
    s.ensure_ids();
    let owner = Owner::Page(s.pages[0].id.clone());
    let id = |n: &Node| node_id(n).unwrap().to_string();
    let group = Target {
        owner: owner.clone(),
        node: id(&s.pages[0].body[0]),
    };
    let lists = listfilters::lists(&s, &owner);
    assert_eq!(lists.len(), 1);
    assert_eq!(
        (lists[0].collection.as_str(), lists[0].item.as_str()),
        (col, "item")
    );
    let st = listfilters::state(&s, &group).unwrap();
    assert_eq!(
        (
            st.all.as_deref(),
            st.written,
            st.field.clone(),
            st.list.clone()
        ),
        (Some("Tout"), 1, None, None)
    );
    let cmd = listfilters::bind(&s, &group, &lists[0].each, "discipline", None).unwrap();
    apply(&mut s, &cmd).unwrap();
    let st = listfilters::state(&s, &group).unwrap();
    assert_eq!(st.field.as_deref(), Some("discipline"));
    assert_eq!(st.list.as_deref(), Some(lists[0].each.as_str()));
    assert_eq!((st.all.as_deref(), st.written), (Some("Tout"), 0));
    let html = serde_json::to_string(&s.pages[0].body).unwrap();
    for part in [
        r#""expr":"collections.projets | filter_values(\"discipline\")","item":"v""#,
        r#"{"name":"data-revel-filter","value":"{{ v.value }}"}"#,
        r#"{"node":"out","expr":"v.label"}"#,
        r#"{"name":"data-revel-filter-scope","value":"filtre"}"#,
        r#"{"name":"data-revel-tags","value":"{{ item | filter_tags('discipline') }}"}"#,
    ] {
        assert!(html.contains(part), "{part}\n{html}");
    }
    // « Tout » renommé, retiré, remis ; plusieurs valeurs.
    let cmd = listfilters::set_all(&s, &group, Some("Tous")).unwrap();
    apply(&mut s, &cmd).unwrap();
    assert_eq!(
        listfilters::state(&s, &group).unwrap().all.as_deref(),
        Some("Tous")
    );
    let cmd = listfilters::set_all(&s, &group, None).unwrap();
    apply(&mut s, &cmd).unwrap();
    assert_eq!(listfilters::state(&s, &group).unwrap().all, None);
    let cmd = listfilters::set_all(&s, &group, Some("All")).unwrap();
    apply(&mut s, &cmd).unwrap();
    assert_eq!(
        listfilters::state(&s, &group).unwrap().all.as_deref(),
        Some("All")
    );
    apply(&mut s, &listfilters::set_multi(&group, true)).unwrap();
    assert!(listfilters::state(&s, &group).unwrap().multi);
    assert!(
        serde_json::to_string(&s.pages[0].body)
            .unwrap()
            .contains(MULTI)
    );
}

#[test]
fn filtres_de_liste_sur_un_composant() {
    // D-202 : contenu de la liste dessiné par un composant : étiquettes posées sur l'utilisation.
    use crate::listfilters;
    let mut s = sample();
    s.pages[0].body = revel_markup::parse(
        r#"<div data-revel-filters="f"><button data-revel-filter="">Tout</button></div><div class="grille">{% for p in collections.projets %}{% set _ = 0 %}{% endfor %}</div>"#,
        &Default::default(),
    )
    .unwrap()
    .nodes;
    s.ensure_ids();
    // Contenu remplacé par une utilisation de composant.
    if let Node::Element { children, .. } = &mut s.pages[0].body[1]
        && let Node::Each { children: kids, .. } = &mut children[0]
    {
        *kids = vec![Node::Use {
            id: Some("u1".into()),
            component: "carte".into(),
            args: Default::default(),
            variant: None,
            attrs: Vec::new(),
            children: Vec::new(),
        }];
    }
    let owner = Owner::Page(s.pages[0].id.clone());
    let group = Target {
        owner: owner.clone(),
        node: node_id(&s.pages[0].body[0]).unwrap().to_string(),
    };
    let list = listfilters::lists(&s, &owner)[0].each.clone();
    let cmd = listfilters::bind(&s, &group, &list, "categorie", None).unwrap();
    apply(&mut s, &cmd).unwrap();
    let json = serde_json::to_string(&s.pages[0].body).unwrap();
    assert!(json.contains(r#""id":"u1","component":"carte","attrs":[{"name":"data-revel-tags","value":"{{ p | filter_tags('categorie') }}"}]"#) || json.contains(r#"{"name":"data-revel-tags","value":"{{ p | filter_tags('categorie') }}"}"#), "{json}");
}

/// Pastille de panier (D-209) : lien vers la page du panier, icône et nombre, allure propre de Revel.
#[test]
fn pastille_de_panier() {
    let mut s = sample();
    let parent = Parent::of(&at(&s, "main"), Branch::Children);
    apply(
        &mut s,
        &Command::InsertPreset {
            parent,
            index: 0,
            preset: make::Preset::CartBadge,
            text: "Panier".into(),
            per_layer: true,
        },
    )
    .unwrap();
    let html = serde_json::to_string(&s.pages[0].body).unwrap();
    assert!(html.contains("\"data-revel-base\""), "{html}");
    assert!(html.contains("\"cart-badge\""), "{html}");
    assert!(html.contains("\"data-revel-cart-count\""), "{html}");
    assert!(html.contains("\"/panier/\""), "{html}");
    assert!(html.contains("\"aria-label\""), "{html}");
    assert!(!html.contains("pastille-panier"), "{html}");
}

#[test]
fn defilement_textes_icones_et_separateur() {
    // D-217 : éléments texte et icône ajoutés à la fin (copie du dernier du même genre, avant le
    // séparateur), séparateur texte puis icône puis retiré, classe commune posée sur les éléments.
    let mut s = Site::new("Essai", "fr");
    s.pages.push(Page {
        id: "accueil".into(),
        path: "/".into(),
        layout: None,
        props: Default::default(),
        computed: Default::default(),
        body: vec![el(
            "div",
            &[("data-revel-loop", "ticker speed=60")],
            vec![
                el("span", &[("class", "mot mot-1")], vec![text("Un")]),
                el("span", &[("class", "mot mot-2")], vec![text("Deux")]),
            ],
        )],
        draft: false,
        code: Default::default(),
        name: None,
    });
    s.ensure_ids();
    let before = s.clone();
    let host = Target {
        owner: Owner::Page("accueil".into()),
        node: node_id(&s.pages[0].body[0]).unwrap().to_string(),
    };
    let kids = |s: &Site| match &s.pages[0].body[0] {
        Node::Element { children, .. } => children.clone(),
        _ => panic!(),
    };
    // Séparateur texte, à la fin, caché aux lecteurs d'écran.
    let cmds =
        crate::make::set_separator(&s, &host, &crate::make::Separator::Text("✺".into())).unwrap();
    for c in &cmds {
        apply(&mut s, c).unwrap();
    }
    let k = kids(&s);
    assert_eq!(k.len(), 3);
    assert!(revel_model::is_separator(&k[2]));
    assert_eq!(crate::make::text_of(&k[2]), "✺");
    assert_eq!(
        crate::make::separator_of(&s.pages[0].body[0]),
        crate::make::Separator::Text("✺".into())
    );
    // Texte ajouté : copie du dernier texte (classe gardée), rangé avant le séparateur.
    let (c, id) = crate::make::add_ticker_item(&s, &host, Some("Trois"), None).unwrap();
    apply(&mut s, &c).unwrap();
    let k = kids(&s);
    assert_eq!(node_id(&k[2]), Some(id.as_str()));
    assert_eq!(crate::make::text_of(&k[2]), "Trois");
    assert!(
        matches!(&k[2], Node::Element { attrs, .. } if attrs.iter().any(|a| a.name == "class" && a.value.as_deref() == Some("mot mot-2")))
    );
    assert!(revel_model::is_separator(&k[3]));
    // Icône ajoutée.
    let (c, _) = crate::make::add_ticker_item(&s, &host, None, Some("etoile")).unwrap();
    apply(&mut s, &c).unwrap();
    let k = kids(&s);
    assert!(matches!(&k[3], Node::Element { tag, .. } if tag == "svg"));
    assert!(revel_model::is_separator(&k[4]));
    // Séparateur icône, puis retiré.
    for c in crate::make::set_separator(&s, &host, &crate::make::Separator::Icon("etoile".into()))
        .unwrap()
    {
        apply(&mut s, &c).unwrap();
    }
    assert_eq!(
        crate::make::separator_of(&s.pages[0].body[0]),
        crate::make::Separator::Icon("etoile".into())
    );
    assert_eq!(
        kids(&s)
            .iter()
            .filter(|k| revel_model::is_separator(k))
            .count(),
        1
    );
    for c in crate::make::set_separator(&s, &host, &crate::make::Separator::None).unwrap() {
        apply(&mut s, &c).unwrap();
    }
    assert!(!kids(&s).iter().any(revel_model::is_separator));
    // Classe commune : aucune (l'icône n'a pas celle des mots) -> `ticker-item` posée sur chaque
    // élément, puis retrouvée sans commande.
    let (c, class, ids) = crate::make::ticker_items_class(&s, &host).unwrap();
    assert_eq!(class, "ticker-item");
    assert_eq!(ids.len(), 4);
    apply(&mut s, &c.unwrap()).unwrap();
    let (c, class, _) = crate::make::ticker_items_class(&s, &host).unwrap();
    assert_eq!(class, "ticker-item");
    assert!(c.is_none());
    let _ = before;
}

#[test]
fn repere_des_utilisations_de_composant() {
    // D-217 : repère écrit à la main, sinon propriétés choisies, sinon propriétés texte qui
    // diffèrent à chaque utilisation (les nombres seuls écartés).
    let mut s = Site::new("Essai", "fr");
    let mut c = Component::new("salle", vec![el("h2", &[], vec![out("titre")])]);
    let prop = |n: &str| revel_model::PropDef {
        name: n.into(),
        label: None,
        kind: revel_model::PropKind::Text,
        default: None,
        collection: None,
        options: Vec::new(),
    };
    c.props = vec![prop("numero"), prop("genre"), prop("titre"), prop("accent")];
    s.components.push(c);
    let use_of = |n: &str, g: &str, t: &str, a: &str| Node::Use {
        id: None,
        component: "salle".into(),
        args: [("numero", n), ("genre", g), ("titre", t), ("accent", a)]
            .into_iter()
            .map(|(k, v)| (k.to_string(), format!("\"{v}\"")))
            .collect(),
        variant: None,
        attrs: Vec::new(),
        children: Vec::new(),
    };
    s.pages.push(Page {
        id: "accueil".into(),
        path: "/".into(),
        layout: None,
        props: Default::default(),
        computed: Default::default(),
        body: vec![
            use_of("01", "Salle", "Quatre", "moments."),
            use_of("02", "Salle", "Prière de", "toucher."),
        ],
        draft: false,
        code: Default::default(),
        name: None,
    });
    s.ensure_ids();
    assert_eq!(
        crate::make::default_label_props(&s, "salle"),
        vec!["titre".to_string()]
    );
    let first = s.pages[0].body[0].clone();
    assert_eq!(
        crate::make::use_label(&s, &first).as_deref(),
        Some("Quatre")
    );
    s.components[0].label_from = vec!["titre".into(), "accent".into()];
    assert_eq!(
        crate::make::use_label(&s, &first).as_deref(),
        Some("Quatre moments.")
    );
    s.components[0].label_from = vec!["genre".into(), "numero".into()];
    assert_eq!(
        crate::make::use_label(&s, &first).as_deref(),
        Some("Salle 01")
    );
    if let Node::Use { attrs, .. } = &mut s.pages[0].body[0] {
        attrs.push(revel_model::Attr {
            name: revel_model::LABEL_ATTR.into(),
            value: Some("Arrivée".into()),
            when: None,
        });
    }
    let first = s.pages[0].body[0].clone();
    assert_eq!(
        crate::make::use_label(&s, &first).as_deref(),
        Some("Arrivée")
    );
}

/// Données écrites dans le document (informations du site, menus) : proposées à la traduction
/// avec leur chemin, traduites comme les textes des pages (même clé), adresses laissées.
#[test]
fn donnees_du_document_traduites() {
    let mut s = sample();
    s.data.insert(
        "site".into(),
        serde_json::json!({
            "address": "Paris, France",
            "email": "hello@exemple.invalid",
            "menus": { "main": [ { "label": "Œuvres", "url": "/oeuvres/" } ] }
        }),
    );
    let mut texts = std::collections::BTreeMap::new();
    texts.insert("Œuvres".to_string(), "Works".to_string());
    let list = crate::locale::document_data_texts(&s, &texts);
    let k = |x: &str| crate::canvas::Seg::Key(x.into());
    let label = list.iter().find(|t| t.source == "Œuvres").unwrap();
    assert_eq!(
        label.path,
        vec![
            k("site"),
            k("menus"),
            k("main"),
            crate::canvas::Seg::Index(0),
            k("label")
        ]
    );
    assert!(label.doc && label.text.as_deref() == Some("Works"));
    assert_eq!(label.key(), "text:Œuvres");
    let address = list.iter().find(|t| t.source == "Paris, France").unwrap();
    assert!(address.text.is_none() && !address.done(&Default::default()));
    assert!(
        !list
            .iter()
            .any(|t| t.source.contains('@') || t.source.starts_with('/'))
    );
    let en = crate::locale::translate_site(&s, &texts);
    assert_eq!(en.data["site"]["menus"]["main"][0]["label"], "Works");
    assert_eq!(en.data["site"]["menus"]["main"][0]["url"], "/oeuvres/");
    assert_eq!(en.data["site"]["address"], "Paris, France");
}
