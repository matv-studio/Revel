//! Évaluation des expressions, portée des variables et rendu des nœuds.

use crate::html::{VOID, escape, escape_attr, escape_text};
use crate::{BuildInput, DocKind, ImageArgs, Job, RenderError};
use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use minijinja::value::{Object, Rest};
use minijinja::{Environment, Error, ErrorKind, State, UndefinedBehavior, Value};
use revel_edit::canvas::{Binding, Seg, Shown, Slot, Source, VarValue, path_expr, source_path};
use revel_edit::{Branch, Owner, Parent};
use revel_model::{Layout, Node, Site};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

type Frame = Arc<BTreeMap<String, Value>>;
pub(crate) type FrameRef = Frame;

/// Origines des variables d'une portée (éditeur seulement).
type Origins = Option<Arc<BTreeMap<String, Binding>>>;

/// Pile de portées. La première est celle des données globales. En mode éditeur, chaque portée
/// garde aussi l'origine de ses variables (D-19).
#[derive(Clone)]
pub(crate) struct Scope {
    frames: Vec<Frame>,
    origins: Vec<Origins>,
}

#[derive(Debug)]
struct ScopeView(Vec<Frame>);

impl Object for ScopeView {
    fn get_value(self: &Arc<Self>, key: &Value) -> Option<Value> {
        let k = key.as_str()?;
        self.0.iter().rev().find_map(|f| f.get(k).cloned())
    }
}

impl Scope {
    pub(crate) fn new(globals: Frame, data: BTreeMap<String, Value>) -> Self {
        Self {
            frames: vec![globals, Arc::new(data)],
            origins: vec![None, None],
        }
    }

    /// Origines des données globales et de la page.
    fn with_origins(
        mut self,
        globals: BTreeMap<String, Binding>,
        data: BTreeMap<String, Binding>,
    ) -> Self {
        self.origins = vec![Some(Arc::new(globals)), Some(Arc::new(data))];
        self
    }

    pub(crate) fn push(&mut self, m: BTreeMap<String, Value>) {
        self.frames.push(Arc::new(m));
        self.origins.push(None);
    }

    fn push_with(&mut self, m: BTreeMap<String, Value>, o: BTreeMap<String, Binding>) {
        self.frames.push(Arc::new(m));
        self.origins.push((!o.is_empty()).then(|| Arc::new(o)));
    }

    pub(crate) fn pop(&mut self) {
        self.frames.pop();
        self.origins.pop();
    }

    pub(crate) fn get(&self, k: &str) -> Option<Value> {
        self.frames.iter().rev().find_map(|f| f.get(k).cloned())
    }

    /// Origine de la variable `k` (portée la plus proche qui la définit).
    fn origin(&self, k: &str) -> Option<&Binding> {
        let i = self.frames.iter().rposition(|f| f.contains_key(k))?;
        self.origins.get(i)?.as_ref()?.get(k)
    }

    /// Met à jour la variable existante la plus proche, sinon la crée dans la portée courante.
    pub(crate) fn set(&mut self, k: &str, v: Value, origin: Option<Binding>) {
        let n = self.frames.len();
        let i = (1..n)
            .rev()
            .find(|&i| self.frames[i].contains_key(k))
            .unwrap_or(n - 1);
        Arc::make_mut(&mut self.frames[i]).insert(k.to_string(), v);
        let slot = &mut self.origins[i];
        match (origin, slot.as_mut()) {
            (Some(o), Some(m)) => {
                Arc::make_mut(m).insert(k.to_string(), o);
            }
            (Some(o), None) => *slot = Some(Arc::new(BTreeMap::from([(k.to_string(), o)]))),
            (None, Some(m)) => {
                Arc::make_mut(m).remove(k);
            }
            (None, None) => {}
        }
    }

    fn view(&self) -> Value {
        Value::from_object(ScopeView(self.frames.clone()))
    }
}

/// Emplacement de la liste de nœuds rendue (repères de l'éditeur).
#[derive(Clone)]
pub(crate) struct At {
    owner: Option<Owner>,
    parent: Option<String>,
    branch: Branch,
    /// Repères écrits (faux dans un attribut, un bloc capturé `{% set %}`, `<title>`…).
    mark: bool,
}

impl At {
    pub(crate) const NONE: At = At {
        owner: None,
        parent: None,
        branch: Branch::Children,
        mark: false,
    };

    pub(crate) fn root(owner: Owner) -> At {
        At {
            owner: Some(owner),
            parent: None,
            branch: Branch::Children,
            mark: true,
        }
    }

    /// Branche d'un nœud : sans identifiant, ses textes ne sont pas adressables.
    fn child(&self, id: Option<&str>, branch: Branch, mark: bool) -> At {
        At {
            owner: self.owner.clone(),
            parent: id.map(str::to_string),
            branch,
            mark: self.mark && mark && id.is_some(),
        }
    }

    fn parent(&self) -> Option<Parent> {
        Some(Parent {
            owner: self.owner.clone()?,
            node: self.parent.clone(),
            branch: self.branch,
        })
    }
}

/// Éléments dont le contenu est du texte brut (un commentaire y serait affiché).
const RAW_TEXT: &[&str] = &[
    "title",
    "textarea",
    "script",
    "style",
    "noscript",
    "xmp",
    "iframe",
    "noembed",
    "noframes",
    "plaintext",
];

/// Types de `<script>` qui ne s'exécutent pas (gardés dans le canevas).
const DATA_SCRIPTS: &[&str] = &["application/ld+json", "application/json", "text/plain"];

/// État du rendu pour l'éditeur.
pub(crate) struct Editor {
    pub(crate) slots: RefCell<Vec<Slot>>,
    /// Valeurs des affectations `{% set %}` (panneau Variables), dans l'ordre d'exécution.
    pub(crate) vars: RefCell<Vec<VarValue>>,
    /// Branches rendues de chaque condition (D-182) : (identifiant, « si » rendu, « sinon »
    /// rendu) ; les deux pour une condition dans une liste dont les éléments diffèrent.
    pub(crate) branches: RefCell<Vec<(String, bool, bool)>>,
    /// Scripts du site exécutés dans le canevas.
    pub(crate) scripts: bool,
    /// Éléments de collection : `fileSlug` -> (dossier, fichier, adresse).
    pub(crate) entries: HashMap<String, Vec<(String, String, Value)>>,
}

/// Mode de sortie : règles d'échappement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Html,
    Xml,
    Text,
    /// Valeur d'attribut : le texte littéral est aussi échappé.
    Attr,
}

/// Langues du rendu (3.8).
#[derive(Debug, Clone, Default)]
pub(crate) struct Lang {
    /// Autre langue rendue (`None` : langue principale).
    pub(crate) current: Option<String>,
    /// Langues des pages : (code, nom affiché, préfixe d'adresse `""` ou `/en`), la principale
    /// d'abord. Vide ou une seule : site sans autre langue.
    pub(crate) all: Vec<(String, String, String)>,
    /// Autre langue : en-tête de la langue principale de chaque contenu (dossier de la langue,
    /// fichier). L'adresse d'un contenu en est calculée : même adresse dans chaque langue,
    /// préfixe mis à part.
    pub(crate) primary_data: HashMap<(String, String), serde_json::Value>,
}

impl Lang {
    /// Préfixe des adresses de la langue rendue (`/en`), vide pour la langue principale.
    pub(crate) fn prefix(&self) -> String {
        self.current
            .as_ref()
            .map(|c| format!("/{c}"))
            .unwrap_or_default()
    }

    /// Code de la langue rendue.
    pub(crate) fn code<'s>(&'s self, site: &'s Site) -> &'s str {
        self.current.as_deref().unwrap_or(&site.default_locale)
    }

    /// Adresse de la langue principale d'une page de la langue rendue.
    pub(crate) fn primary_url<'u>(&self, url: &'u str) -> &'u str {
        match &self.current {
            Some(c) => url
                .strip_prefix('/')
                .and_then(|r| r.strip_prefix(c.as_str()))
                .filter(|r| r.is_empty() || r.starts_with('/'))
                .map(|r| if r.is_empty() { "/" } else { r })
                .unwrap_or(url),
            None => url,
        }
    }
}

pub(crate) struct Builder<'a> {
    site: &'a Site,
    pub(crate) lang: Lang,
    env: Environment<'static>,
    input: &'a BuildInput<'a>,
    warnings: RefCell<Vec<String>>,
    attr_cache: RefCell<HashMap<String, Vec<Node>>>,
    /// Composants en cours de rendu (un composant utilisé dans lui-même est ignoré).
    using: RefCell<Vec<String>>,
    /// Contenu propre des utilisations en cours de rendu (D-118) : nœuds et adresse dans la page,
    /// placés dans l'emplacement (`data-revel-slot`) du composant.
    slots_in: RefCell<Vec<(Vec<Node>, At)>>,
    /// Profondeur dans un `<picture>` écrit (images publiées telles qu'écrites, D-226).
    in_picture: std::cell::Cell<u32>,
    /// Icône carrée produite pour le site (D-241), décidée une fois par génération.
    favicon: std::cell::OnceCell<bool>,
    pub(crate) editor: Option<Editor>,
}

impl<'a> Builder<'a> {
    /// `/assets/favicon.svg` produit pour ce site (D-241).
    pub(crate) fn adaptive_favicon(&self) -> bool {
        *self
            .favicon
            .get_or_init(|| crate::favicon::adaptive(self.site, &*self.input.hooks).is_some())
    }

    pub(crate) fn new(input: &'a BuildInput<'a>) -> Self {
        let mut env = Environment::new();
        env.set_undefined_behavior(UndefinedBehavior::Chainable);
        register_filters(&mut env, input);
        for (name, f) in &input.site.settings.filters {
            let f = f.clone();
            env.add_filter(
                name.clone(),
                move |state: &State, value: Value, args: Rest<Value>| -> Result<Value, Error> {
                    let mut ctx: BTreeMap<String, Value> = BTreeMap::new();
                    if let Some(p) = f.params.first() {
                        ctx.insert(p.clone(), value);
                    }
                    for (p, a) in f.params.iter().skip(1).zip(args.iter()) {
                        ctx.insert(p.clone(), a.clone());
                    }
                    state
                        .env()
                        .compile_expression(&f.expr)?
                        .eval(Value::from(ctx))
                },
            );
        }
        Self {
            site: input.site,
            env,
            input,
            warnings: RefCell::new(Vec::new()),
            attr_cache: RefCell::new(HashMap::new()),
            using: RefCell::new(Vec::new()),
            slots_in: RefCell::new(Vec::new()),
            in_picture: std::cell::Cell::new(0),
            favicon: std::cell::OnceCell::new(),
            editor: None,
            lang: Lang::default(),
        }
    }

    /// Source des données globales : dossier de données, ou celui de la langue rendue.
    fn data_source(&self) -> Source {
        match &self.lang.current {
            Some(c) => Source::LocaleData { locale: c.clone() },
            None => Source::Data,
        }
    }

    fn marking(&self, at: &At) -> bool {
        at.mark && self.editor.is_some()
    }

    /// Valeur d'une affectation exécutée (la première est gardée ; `varies` si une autre
    /// exécution donne une valeur différente).
    fn record_var(&self, parent: Parent, index: usize, v: &Value) {
        let Some(e) = self.editor.as_ref() else {
            return;
        };
        let value = shown(v);
        let mut vars = e.vars.borrow_mut();
        match vars
            .iter_mut()
            .find(|x| x.index == index && x.parent == parent)
        {
            Some(x) => x.varies |= x.value != value,
            None => vars.push(VarValue {
                parent,
                index,
                value,
                varies: false,
            }),
        }
    }

    /// Ajoute un repère ; renvoie son numéro.
    fn slot(&self, s: Slot) -> usize {
        let e = self.editor.as_ref().expect("mode éditeur");
        let mut v = e.slots.borrow_mut();
        v.push(s);
        v.len() - 1
    }

    /// Origine d'une expression qui se réduit à un chemin.
    fn origin_of(&self, scope: &Scope, expr: &str) -> Option<Binding> {
        self.editor.as_ref()?;
        let (head, segs) = path_expr(expr)?;
        scope.origin(&head)?.extend(&segs)
    }

    /// Repère d'un attribut relié (D-229) : valeur entière `{{ chemin }}` d'une donnée qu'on peut
    /// écrire (contenu, données, variable, propriété) ; indice du repère, sinon `None`.
    fn attr_slot(&self, scope: &Scope, name: &str, value: &str, ctx: &str) -> Option<usize> {
        self.editor.as_ref()?;
        let v = value.trim();
        let inner = v.strip_prefix("{{")?.strip_suffix("}}")?.trim();
        if inner.contains("{{") || inner.contains("}}") {
            return None;
        }
        let binding = match source_path(inner) {
            Some((head, segs, false)) => scope.origin(&head).and_then(|o| o.extend(&segs)),
            _ => self.origin_of_entry_path(scope, inner, ctx),
        }?;
        Some(self.slot(Slot::Attr {
            name: name.to_string(),
            expr: inner.to_string(),
            binding,
        }))
    }

    /// Origine d'un champ d'un contenu choisi par filtre (D-191) :
    /// `(collections.c | by_slug("x")).data.titre`.
    fn origin_of_entry_path(&self, scope: &Scope, expr: &str, ctx: &str) -> Option<Binding> {
        self.editor.as_ref()?;
        let e = expr.trim();
        if !e.starts_with('(') {
            return None;
        }
        let mut depth = 0usize;
        let mut end = None;
        for (i, c) in e.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(i);
                        break;
                    }
                }
                _ => {}
            }
        }
        let end = end?;
        let segs: Vec<Seg> = e[end + 1..]
            .strip_prefix('.')?
            .split('.')
            .map(|k| revel_model::valid_prop_name(k).then(|| Seg::Key(k.to_string())))
            .collect::<Option<_>>()?;
        let v = self.eval(scope, &e[1..end], ctx).ok()?;
        self.origin_of_value(&v)?.extend(&segs)
    }

    /// Origine d'un élément de collection, retrouvé par son `fileSlug` et son adresse.
    fn entry_item(&self, item: &Value) -> Option<Binding> {
        let e = self.editor.as_ref()?;
        let slug = item.get_attr("fileSlug").ok()?;
        let cands = e.entries.get(slug.as_str()?)?;
        let url = item.get_attr("url").unwrap_or(Value::UNDEFINED);
        let (folder, file, _) = match cands.as_slice() {
            [one] => one,
            many => many.iter().find(|(_, _, u)| *u == url)?,
        };
        Some(Binding::new(Source::EntryItem {
            folder: folder.clone(),
            file: file.clone(),
        }))
    }

    /// Origine d'une valeur obtenue autrement que par un chemin (filtre, recherche) : élément de
    /// collection reconnu, ou objet présent une seule fois dans les données globales.
    fn origin_of_value(&self, v: &Value) -> Option<Binding> {
        self.editor.as_ref()?;
        if v.kind() != minijinja::value::ValueKind::Map {
            return None;
        }
        if let Some(b) = self.entry_item(v) {
            return Some(b);
        }
        let target = serde_json::to_value(v).ok()?;
        let mut found: Vec<Vec<Seg>> = Vec::new();
        fn search(
            j: &serde_json::Value,
            target: &serde_json::Value,
            path: &mut Vec<Seg>,
            found: &mut Vec<Vec<Seg>>,
        ) {
            if found.len() > 1 {
                return;
            }
            if j == target {
                found.push(path.clone());
                return;
            }
            match j {
                serde_json::Value::Object(m) => {
                    for (k, x) in m {
                        path.push(Seg::Key(k.clone()));
                        search(x, target, path, found);
                        path.pop();
                    }
                }
                serde_json::Value::Array(a) => {
                    for (i, x) in a.iter().enumerate() {
                        path.push(Seg::Index(i));
                        search(x, target, path, found);
                        path.pop();
                    }
                }
                _ => {}
            }
        }
        for (k, j) in &self.site.data {
            let mut path = vec![Seg::Key(k.clone())];
            search(j, &target, &mut path, &mut found);
        }
        match found.as_slice() {
            [one] => Some(Binding {
                source: self.data_source(),
                path: one.clone(),
            }),
            _ => None,
        }
    }

    /// Origines des données globales (fichiers du dossier de données).
    pub(crate) fn global_origins(&self) -> BTreeMap<String, Binding> {
        self.site
            .data
            .keys()
            .map(|k| {
                (
                    k.clone(),
                    Binding {
                        source: self.data_source(),
                        path: vec![Seg::Key(k.clone())],
                    },
                )
            })
            .collect()
    }

    pub(crate) fn take_warnings(&self) -> Vec<String> {
        std::mem::take(&mut self.warnings.borrow_mut())
    }

    pub(crate) fn warn(&self, w: String) {
        let mut ws = self.warnings.borrow_mut();
        if !ws.contains(&w) {
            ws.push(w);
        }
    }

    /// Données globales sans les collections (pour les filtres et chemins de collection).
    pub(crate) fn base_globals(&self) -> Frame {
        Arc::new(self.globals_map(BTreeMap::new()))
    }

    pub(crate) fn globals(&self, collections: BTreeMap<String, Vec<Value>>) -> Frame {
        let cols: BTreeMap<String, Value> = collections
            .into_iter()
            .map(|(k, v)| (k, Value::from(v)))
            .collect();
        Arc::new(self.globals_map(cols))
    }

    fn globals_map(&self, collections: BTreeMap<String, Value>) -> BTreeMap<String, Value> {
        let mut g: BTreeMap<String, Value> = self
            .site
            .data
            .iter()
            .map(|(k, v)| (k.clone(), crate::eval::from_json(v)))
            .collect();
        g.insert("collections".into(), Value::from(collections));
        let mut env: BTreeMap<String, Value> = BTreeMap::new();
        if let Some(serde_json::Value::Object(m)) =
            self.site.settings.environments.get(&self.input.environment)
        {
            for (k, v) in m {
                env.insert(k.clone(), crate::eval::from_json(v));
            }
        }
        env.insert("name".into(), Value::from(self.input.environment.clone()));
        g.insert("env".into(), Value::from(env));
        g.insert("version".into(), Value::from(self.input.version.clone()));
        // Langue de la page rendue (3.8).
        g.entry("locale".into())
            .or_insert_with(|| Value::from(self.lang.code(self.site).to_string()));
        g
    }

    /// Langues de la page (sélecteur de langue) : `{ code, name, url, current }`, la principale
    /// d'abord ; vide sans autre langue ou pour une page qui n'existe que dans la langue
    /// principale.
    fn page_locales(&self, url: &str) -> Vec<Value> {
        if self.lang.all.len() < 2 || !crate::localizable(url) {
            return Vec::new();
        }
        let primary = self.lang.primary_url(url);
        let current = self.lang.code(self.site);
        self.lang
            .all
            .iter()
            .map(|(code, name, prefix)| {
                let mut m: BTreeMap<String, Value> = BTreeMap::new();
                m.insert("code".into(), Value::from(code.clone()));
                m.insert("name".into(), Value::from(name.clone()));
                m.insert("url".into(), Value::from(format!("{prefix}{primary}")));
                m.insert("current".into(), Value::from(code == current));
                Value::from(m)
            })
            .collect()
    }

    pub(crate) fn eval(&self, scope: &Scope, expr: &str, ctx: &str) -> Result<Value, RenderError> {
        let e = self
            .env
            .compile_expression(expr)
            .map_err(|e| RenderError::Expr {
                context: ctx.into(),
                expr: expr.into(),
                msg: e.to_string(),
            })?;
        e.eval(scope.view()).map_err(|e| RenderError::Expr {
            context: ctx.into(),
            expr: expr.into(),
            msg: e.to_string(),
        })
    }

    /// Rendu d'une chaîne contenant des `{{ }}` (chemins de collection) : texte brut.
    pub(crate) fn render_inline(
        &self,
        scope: &Scope,
        src: &str,
        ctx: &str,
    ) -> Result<String, RenderError> {
        let nodes = self.template_nodes(src)?;
        let mut out = String::new();
        let mut s = scope.clone();
        self.nodes(&nodes, &mut s, &mut out, Mode::Text, ctx, &At::NONE)?;
        Ok(out)
    }

    /// Filtres propres au site (paramètres du site).
    pub(crate) fn site_filters(&self) -> BTreeMap<String, revel_model::CustomFilter> {
        self.site.settings.filters.clone()
    }

    /// Valeur d'attribut écrite avec des expressions (`card {{ x }}`), rendue en texte.
    pub(crate) fn render_attr(
        &self,
        scope: &mut Scope,
        src: &str,
        ctx: &str,
    ) -> Result<String, RenderError> {
        let nodes = self.template_nodes(src)?;
        let mut out = String::new();
        self.nodes(&nodes, scope, &mut out, Mode::Text, ctx, &At::NONE)?;
        Ok(out)
    }

    /// Nœuds rendus en HTML (bloc capturé `{% set %}…{% endset %}`).
    pub(crate) fn render_html(
        &self,
        nodes: &[Node],
        scope: &mut Scope,
        ctx: &str,
    ) -> Result<String, RenderError> {
        let mut out = String::new();
        self.nodes(nodes, scope, &mut out, Mode::Html, ctx, &At::NONE)?;
        Ok(out)
    }

    fn template_nodes(&self, src: &str) -> Result<Vec<Node>, RenderError> {
        if let Some(n) = self.attr_cache.borrow().get(src) {
            return Ok(n.clone());
        }
        let parsed = revel_markup::parse(
            src,
            &revel_markup::Options {
                mode: revel_markup::Mode::Text,
                ..Default::default()
            },
        )
        .map_err(|e| RenderError::Markup(format!("« {src} » : {e}")))?;
        self.attr_cache
            .borrow_mut()
            .insert(src.to_string(), parsed.nodes.clone());
        Ok(parsed.nodes)
    }

    /// « Do not optimize » (D-226) : réglé sur l'image (attribut de l'outil) ou sur son fichier dans
    /// les médias.
    fn native(&self, attrs: &[revel_model::Attr], src: &str) -> bool {
        attrs
            .iter()
            .any(|a| a.name == revel_model::NATIVE_ATTR && a.when.is_none())
            || self.site.library.native.contains(src.trim())
    }

    /// Image écrite (`<img>`) optimisée à la publication (D-226) : `srcset` (WebP en tailles réduites
    /// et fichier d'origine) et `sizes` à ajouter, ou `None` : canevas, image d'un `<picture>` écrit
    /// (ses sources sont celles de l'auteur), `srcset` déjà écrit, média au survol (le script change
    /// `src`), « Do not optimize », fichier que la publication ne traite pas.
    fn written_srcset(
        &self,
        attrs: &[revel_model::Attr],
        scope: &mut Scope,
        ctx: &str,
    ) -> Result<Option<(String, Option<String>)>, RenderError> {
        if self.editor.is_some() || self.in_picture.get() > 0 {
            return Ok(None);
        }
        let has = |n: &str| attrs.iter().any(|a| a.name.eq_ignore_ascii_case(n));
        if has("srcset") || has("data-revel-hover-media") {
            return Ok(None);
        }
        let Some(v) = attrs
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case("src") && a.when.is_none())
            .and_then(|a| a.value.as_deref())
        else {
            return Ok(None);
        };
        let src = if v.contains("{{") || v.contains("{%") {
            let nodes = self.template_nodes(v)?;
            let mut buf = String::new();
            self.nodes(&nodes, scope, &mut buf, Mode::Text, ctx, &At::NONE)?;
            buf
        } else {
            v.to_string()
        };
        let src = src.trim();
        if src.is_empty() || self.native(attrs, src) {
            return Ok(None);
        }
        Ok(self.input.hooks.srcset(src).map(|(set, w)| {
            // Sans `sizes` écrit : largeur du fichier au plus, comme l'image d'origine (pas
            // d'agrandissement d'une image sans largeur réglée).
            let sizes = (!has("sizes")).then(|| format!("(max-width: {w}px) 100vw, {w}px"));
            (set, sizes)
        }))
    }

    /// Attributs d'une image optimisée évalués (valeurs échappées), comme ceux d'un élément : nom
    /// de calque jamais écrit, cadrage changé en style hors du canevas (D-180), conditions
    /// respectées ; ceux que tient le raccourci (`src`, `alt`…) sont laissés de côté (D-223).
    fn image_attrs(
        &self,
        attrs: &[revel_model::Attr],
        scope: &mut Scope,
        ctx: &str,
    ) -> Result<Vec<(String, Option<String>)>, RenderError> {
        let mut out = Vec::new();
        for a in attrs {
            let own = revel_model::IMAGE_OWN_ATTRS
                .iter()
                .any(|n| n.eq_ignore_ascii_case(&a.name));
            if own
                || a.name == revel_model::LAYER_NAME_ATTR
                || a.name == revel_model::HIDDEN_ATTR
                || a.name == revel_model::NATIVE_ATTR
            {
                continue;
            }
            if let Some(w) = &a.when
                && !self.eval(scope, w, ctx)?.is_true()
            {
                continue;
            }
            let value = match &a.value {
                Some(v) if v.contains("{{") || v.contains("{%") => {
                    let nodes = self.template_nodes(v)?;
                    let mut buf = String::new();
                    self.nodes(&nodes, scope, &mut buf, Mode::Attr, ctx, &At::NONE)?;
                    Some(buf)
                }
                Some(v) => Some(escape_attr(v)),
                None => None,
            };
            if a.name == revel_model::CROP_ATTR {
                let style = value
                    .as_deref()
                    .and_then(revel_model::Crop::parse)
                    .map(|c| c.style());
                if self.editor.is_some() {
                    out.push((a.name.clone(), value));
                }
                if let Some(c) = style {
                    out.push(("style".into(), Some(escape_attr(&c))));
                }
                continue;
            }
            out.push((a.name.clone(), value));
        }
        Ok(out)
    }

    pub(crate) fn layout_chain(&self, first: Option<&str>) -> Result<Vec<&'a Layout>, RenderError> {
        let mut chain = Vec::new();
        let mut cur = first.map(str::to_string);
        while let Some(id) = cur {
            let l = self
                .site
                .layout(&id)
                .ok_or_else(|| RenderError::MissingLayout(id.clone()))?;
            if chain.iter().any(|c: &&Layout| c.id == l.id) {
                break;
            }
            chain.push(l);
            cur = l.parent.clone();
        }
        Ok(chain)
    }

    pub(crate) fn render_job(
        &self,
        globals: &Frame,
        j: &Job,
        kind: DocKind,
        _warnings: &mut Vec<String>,
    ) -> Result<String, RenderError> {
        let mode = match kind {
            DocKind::Html => Mode::Html,
            DocKind::Xml => Mode::Xml,
            DocKind::Text => Mode::Text,
        };
        let chain = self.layout_chain(j.layout.as_deref())?;
        let mut data = j.data.clone();
        let mut origins = j.origins.clone();
        // Variables des gabarits : priorité la plus faible (le plus proche de la page l'emporte).
        for l in &chain {
            // Propriétés du gabarit sans valeur donnée par la page : valeur par défaut.
            let defaults = l
                .fields
                .iter()
                .filter_map(|f| f.default.as_ref().map(|d| (&f.name, d)))
                .filter(|(k, _)| !l.props.contains_key(*k));
            for (k, v) in l.props.iter().chain(defaults) {
                if !data.contains_key(k) {
                    data.insert(k.clone(), crate::eval::from_json(v));
                    origins.insert(
                        k.clone(),
                        Binding {
                            source: Source::Layout {
                                layout: l.id.clone(),
                            },
                            path: vec![Seg::Key(k.clone())],
                        },
                    );
                }
            }
        }
        let mut page: BTreeMap<String, Value> = BTreeMap::new();
        page.insert("url".into(), Value::from(j.url.clone()));
        page.insert("fileSlug".into(), Value::from(j.file_slug.clone()));
        page.insert(
            "date".into(),
            j.data.get("date").cloned().unwrap_or(Value::UNDEFINED),
        );
        page.insert(
            "outputPath".into(),
            Value::from(crate::output_path(&j.url).unwrap_or_default()),
        );
        data.insert("page".into(), Value::from(page));
        origins.remove("page");
        // Langues de la page, sauf si le site a déjà une variable de ce nom.
        if self.lang.all.len() > 1
            && !data.contains_key("locales")
            && !self.site.data.contains_key("locales")
        {
            data.insert("locales".into(), Value::from(self.page_locales(&j.url)));
        }
        let global_origins = if self.editor.is_some() {
            self.global_origins()
        } else {
            BTreeMap::new()
        };
        let scope_for = |d: BTreeMap<String, Value>, o: &BTreeMap<String, Binding>| {
            let s = Scope::new(globals.clone(), d);
            if self.editor.is_some() {
                s.with_origins(global_origins.clone(), o.clone())
            } else {
                s
            }
        };
        let ctx = format!("page {}", j.url);
        let mut content = match (j.body, &j.content) {
            (Some(body), _) => {
                let mut scope = scope_for(data.clone(), &origins);
                let mut out = String::new();
                let at = match &j.page_id {
                    Some(id) => At::root(Owner::Page(id.clone())),
                    None => At::NONE,
                };
                self.nodes(body, &mut scope, &mut out, mode, &ctx, &at)?;
                out
            }
            (None, Some(c)) => c.clone(),
            (None, None) => String::new(),
        };
        origins.remove("content");
        for l in chain {
            let mut d = data.clone();
            d.insert("content".into(), Value::from_safe_string(content));
            let mut scope = scope_for(d, &origins);
            let mut out = String::new();
            self.nodes(
                &l.body,
                &mut scope,
                &mut out,
                mode,
                &format!("{ctx} (gabarit {})", l.id),
                &At::root(Owner::Layout(l.id.clone())),
            )?;
            content = out;
        }
        Ok(content)
    }

    fn nodes(
        &self,
        nodes: &[Node],
        scope: &mut Scope,
        out: &mut String,
        mode: Mode,
        ctx: &str,
        at: &At,
    ) -> Result<(), RenderError> {
        for (i, n) in nodes.iter().enumerate() {
            self.node(n, i, scope, out, mode, ctx, at)?;
        }
        Ok(())
    }

    /// Écrit `body` entouré des repères d'un [`Slot`].
    fn wrapped(
        &self,
        out: &mut String,
        slot: Slot,
        body: impl FnOnce(&mut String) -> Result<(), RenderError>,
    ) -> Result<(), RenderError> {
        let n = self.slot(slot);
        out.push_str(&format!("<!--rv:{n}-->"));
        body(out)?;
        out.push_str(&format!("<!--/rv:{n}-->"));
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn node(
        &self,
        n: &Node,
        index: usize,
        scope: &mut Scope,
        out: &mut String,
        mode: Mode,
        ctx: &str,
        at: &At,
    ) -> Result<(), RenderError> {
        let marking = self.marking(at) && mode == Mode::Html;
        // Calque masqué : absent du site (le canevas et l'aperçu le cachent par une règle).
        if self.editor.is_none() && revel_model::is_hidden(n) {
            return Ok(());
        }
        match n {
            Node::Element {
                id,
                tag,
                attrs,
                children,
            } => {
                out.push('<');
                out.push_str(tag);
                if marking && let Some(id) = id {
                    out.push_str(" data-rv=\"");
                    out.push_str(&escape_attr(id));
                    out.push('"');
                }
                // Emplacement rempli par l'utilisation (canevas) : son contenu est de la page.
                let slot = matches!(at.owner, Some(Owner::Component(_)))
                    && attrs.iter().any(|a| a.name == revel_model::SLOT_ATTR);
                if slot
                    && self.editor.is_some()
                    && self
                        .slots_in
                        .borrow()
                        .last()
                        .is_some_and(|(own, _)| !own.is_empty())
                {
                    out.push_str(" data-rv-slot-filled");
                }
                // Canevas : scripts du site neutralisés (sauf données JSON).
                let lower = tag.to_ascii_lowercase();
                let neutralize = lower == "script"
                    && self.editor.as_ref().is_some_and(|e| !e.scripts)
                    && !attrs.iter().any(|a| {
                        a.name.eq_ignore_ascii_case("type")
                            && a.value.as_deref().is_some_and(|v| {
                                DATA_SCRIPTS.contains(&v.trim().to_ascii_lowercase().as_str())
                            })
                    });
                if neutralize {
                    out.push_str(" type=\"text/plain\" data-rv-script");
                }
                // Attributs reliés à une donnée (D-229) : repère pour le panneau.
                if marking {
                    let mut marks = Vec::new();
                    for a in attrs {
                        if a.when.is_none()
                            && let Some(v) = &a.value
                            && let Some(n) = self.attr_slot(scope, &a.name, v, ctx)
                        {
                            marks.push(n.to_string());
                        }
                    }
                    if !marks.is_empty() {
                        out.push_str(" data-rv-a=\"");
                        out.push_str(&marks.join(","));
                        out.push('"');
                    }
                }
                // Image écrite optimisée à la publication (D-226).
                let srcset = if lower == "img" {
                    self.written_srcset(attrs, scope, ctx)?
                } else {
                    None
                };
                // Cadrage sans perte d'une image (D-180) : style ajouté à celui de l'élément.
                let crop = attrs
                    .iter()
                    .find(|a| a.name == revel_model::CROP_ATTR && a.when.is_none())
                    .and_then(|a| a.value.as_deref())
                    .and_then(revel_model::Crop::parse)
                    .map(|c| c.style());
                // Allure du lecteur vidéo (D-230) : ses variables, pour la couverture sans script.
                let skin = attrs
                    .iter()
                    .find(|a| a.name == revel_model::player::SKIN_ATTR && a.when.is_none())
                    .and_then(|a| a.value.as_deref())
                    .and_then(|n| {
                        let opts = attrs
                            .iter()
                            .find(|a| a.name == revel_model::player::SKIN_OPTS_ATTR)
                            .and_then(|a| a.value.as_deref());
                        revel_model::player::Skin::parse(n.trim(), opts)
                    })
                    .map(|s| s.css_vars());
                let mut crop_left = match (crop, skin) {
                    (Some(c), Some(k)) => Some(format!("{c};{k}")),
                    (c, k) => c.or(k),
                };
                for a in attrs {
                    if a.name == revel_model::LAYER_NAME_ATTR
                        || a.name == revel_model::NATIVE_ATTR
                        || ((a.name == revel_model::SLOT_ATTR
                            || a.name == revel_model::WIDGET_ATTR
                            || a.name == revel_model::CROP_ATTR)
                            && self.editor.is_none())
                    {
                        continue;
                    }
                    if let Some(w) = &a.when
                        && !self.eval(scope, w, ctx)?.is_true()
                    {
                        continue;
                    }
                    if a.name.eq_ignore_ascii_case("style")
                        && let Some(c) = crop_left.take()
                    {
                        out.push_str(" style=\"");
                        if let Some(v) = &a.value {
                            if v.contains("{{") || v.contains("{%") {
                                let nodes = self.template_nodes(v)?;
                                self.nodes(&nodes, scope, out, Mode::Attr, ctx, &At::NONE)?;
                            } else {
                                out.push_str(&escape_attr(v));
                            }
                            if !v.trim().is_empty() && !v.trim_end().ends_with(';') {
                                out.push(';');
                            }
                        }
                        out.push_str(&escape_attr(&c));
                        out.push('"');
                        continue;
                    }
                    out.push(' ');
                    if neutralize && a.name.eq_ignore_ascii_case("type") {
                        out.push_str("data-rv-type");
                    } else {
                        out.push_str(&a.name);
                    }
                    if let Some(v) = &a.value {
                        out.push_str("=\"");
                        if v.contains("{{") || v.contains("{%") {
                            let nodes = self.template_nodes(v)?;
                            self.nodes(&nodes, scope, out, Mode::Attr, ctx, &At::NONE)?;
                        } else {
                            out.push_str(&escape_attr(v));
                        }
                        out.push('"');
                    }
                }
                if let Some(c) = crop_left {
                    out.push_str(" style=\"");
                    out.push_str(&escape_attr(&c));
                    out.push('"');
                }
                if let Some((set, sizes)) = srcset {
                    out.push_str(" srcset=\"");
                    out.push_str(&escape_attr(&set));
                    out.push('"');
                    if let Some(z) = sizes {
                        out.push_str(" sizes=\"");
                        out.push_str(&escape_attr(&z));
                        out.push('"');
                    }
                }
                // XML : élément vide écrit `<x/>`.
                if mode == Mode::Xml && children.is_empty() {
                    out.push_str("/>");
                    return Ok(());
                }
                out.push('>');
                let void = mode == Mode::Html && VOID.contains(&lower.as_str());
                if !void {
                    let inner = at.child(
                        id.as_deref(),
                        Branch::Children,
                        !RAW_TEXT.contains(&lower.as_str()),
                    );
                    // Emplacement d'un composant (D-118) : contenu propre de l'utilisation s'il y
                    // en a un, sinon contenu par défaut de l'emplacement.
                    let own = if slot {
                        self.slots_in.borrow_mut().pop()
                    } else {
                        None
                    };
                    // Image d'un `<picture>` écrit : ses sources sont celles de l'auteur (D-226).
                    let picture = lower == "picture";
                    if picture {
                        self.in_picture.set(self.in_picture.get() + 1);
                    }
                    match own {
                        Some((nodes, own_at)) => {
                            let r = if nodes.is_empty() {
                                self.nodes(children, scope, out, mode, ctx, &inner)
                            } else {
                                self.nodes(&nodes, scope, out, mode, ctx, &own_at)
                            };
                            self.slots_in.borrow_mut().push((nodes, own_at));
                            r?;
                        }
                        // Défilement à séparateur (D-217) : le séparateur, écrit une fois dans
                        // le document, est posé après chaque élément.
                        None => match ticker_separator(attrs, children) {
                            Some(sep) => {
                                for (i, c) in children.iter().enumerate() {
                                    if i == sep {
                                        continue;
                                    }
                                    self.node(c, i, scope, out, mode, ctx, &inner)?;
                                    if is_ticker_item(c) {
                                        self.node(
                                            &children[sep],
                                            sep,
                                            scope,
                                            out,
                                            mode,
                                            ctx,
                                            &inner,
                                        )?;
                                    }
                                }
                            }
                            None => self.nodes(children, scope, out, mode, ctx, &inner)?,
                        },
                    }
                    if picture {
                        self.in_picture.set(self.in_picture.get() - 1);
                    }
                    out.push_str("</");
                    out.push_str(tag);
                    out.push('>');
                }
            }
            Node::Text { text } => {
                let write = |out: &mut String| {
                    match mode {
                        Mode::Html | Mode::Xml => out.push_str(&escape_text(text)),
                        Mode::Attr => out.push_str(&escape_attr(text)),
                        Mode::Text => out.push_str(text),
                    }
                    Ok(())
                };
                match at.parent().filter(|_| marking && !text.trim().is_empty()) {
                    Some(parent) => self.wrapped(out, Slot::Text { parent, index }, write)?,
                    None => write(out)?,
                }
            }
            Node::Html { html } => match mode {
                Mode::Attr => out.push_str(&escape_attr(html)),
                _ => out.push_str(html),
            },
            Node::Out { expr } => {
                let v = self.eval(scope, expr, ctx)?;
                // Champ « choix » d'un contenu affiché tel quel : son libellé (audit P5, D-200).
                // Texte de la page seulement : un attribut (adresse, classe) garde la valeur.
                let label = choice_label_expr(expr)
                    .filter(|_| matches!(mode, Mode::Html))
                    .filter(|_| v.kind() == minijinja::value::ValueKind::String)
                    .and_then(|l| self.eval(scope, &l, ctx).ok())
                    .filter(|l| l.as_str().is_some_and(|t| !t.is_empty()));
                let labeled = label.is_some();
                let v = label.unwrap_or(v);
                let shown = display(&v, true);
                match at.parent().filter(|_| marking && !shown.is_empty()) {
                    Some(parent) => {
                        // Seule une valeur simple (texte, nombre) lue telle quelle est reliée
                        // à sa source.
                        let simple = matches!(
                            v.kind(),
                            minijinja::value::ValueKind::String
                                | minijinja::value::ValueKind::Number
                        );
                        let path_origin = |e: &str| match source_path(e) {
                            Some((head, segs, transformed)) => (
                                scope.origin(&head).and_then(|o| o.extend(&segs)),
                                transformed,
                            ),
                            None => (None, false),
                        };
                        // Libellé affiché : le modifier dans le canevas écrirait le libellé à la
                        // place de la valeur ; pas de liaison.
                        let simple = simple && !labeled;
                        let (binding, transformed) = if !simple {
                            (None, false)
                        } else if let Some((p, e)) = source_path(expr)
                            .is_none()
                            .then(|| revel_edit::overrides::split(expr))
                            .flatten()
                        {
                            // Champ remplaçable (`p or champ`, D-179) : relié au remplacement
                            // s'il est écrit, sinon au champ du contenu.
                            let set = self.eval(scope, p, ctx).is_ok_and(|v| v.is_true());
                            path_origin(if set { p } else { e })
                        } else {
                            path_origin(expr)
                        };
                        let slot = Slot::Expr {
                            parent,
                            index,
                            expr: expr.clone(),
                            transformed: transformed && binding.is_some(),
                            binding,
                            html: v.is_safe(),
                        };
                        self.wrapped(out, slot, |o| {
                            o.push_str(&shown);
                            Ok(())
                        })?;
                    }
                    None => out.push_str(&shown),
                }
            }
            Node::If {
                id,
                cond,
                then,
                otherwise,
            } => {
                let on = self.eval(scope, cond, ctx)?.is_true();
                if let (Some(e), Some(id)) = (self.editor.as_ref(), id.as_deref()) {
                    let mut b = e.branches.borrow_mut();
                    match b.iter_mut().find(|x| x.0 == id) {
                        Some(x) => {
                            x.1 |= on;
                            x.2 |= !on;
                        }
                        None => b.push((id.to_string(), on, !on)),
                    }
                }
                if on {
                    let inner = at.child(id.as_deref(), Branch::Then, true);
                    self.nodes(then, scope, out, mode, ctx, &inner)?;
                } else {
                    let inner = at.child(id.as_deref(), Branch::Otherwise, true);
                    self.nodes(otherwise, scope, out, mode, ctx, &inner)?;
                }
            }
            Node::Each {
                id,
                expr,
                item,
                children,
                empty,
            } => {
                let v = self.eval(scope, expr, ctx)?;
                let names: Vec<&str> = item.split(',').map(str::trim).collect();
                let items: Vec<Value> = if v.is_undefined() || v.is_none() {
                    Vec::new()
                } else {
                    match v.try_iter() {
                        Ok(it) => it.collect(),
                        Err(e) => {
                            return Err(RenderError::Expr {
                                context: ctx.into(),
                                expr: expr.clone(),
                                msg: e.to_string(),
                            });
                        }
                    }
                };
                if items.is_empty() {
                    let inner = at.child(id.as_deref(), Branch::Empty, true);
                    return self.nodes(empty, scope, out, mode, ctx, &inner);
                }
                let base = self.origin_of(scope, expr);
                let is_map = v.kind() == minijinja::value::ValueKind::Map;
                let inner = at.child(id.as_deref(), Branch::Children, true);
                let len = items.len();
                for (i, it) in items.into_iter().enumerate() {
                    let mut f: BTreeMap<String, Value> = BTreeMap::new();
                    let mut o: BTreeMap<String, Binding> = BTreeMap::new();
                    if names.len() >= 2 {
                        // Dictionnaire : clé, valeur.
                        let val = v.get_item(&it).unwrap_or(Value::UNDEFINED);
                        if let Some(b) = it
                            .as_str()
                            .and_then(|k| base.as_ref()?.extend(&[Seg::Key(k.to_string())]))
                        {
                            o.insert(names[1].to_string(), b);
                        }
                        f.insert(names[0].to_string(), it);
                        f.insert(names[1].to_string(), val);
                    } else {
                        if self.editor.is_some() {
                            let b = match &base {
                                Some(b) if !is_map => b.extend(&[Seg::Index(i)]),
                                Some(b) => it
                                    .as_str()
                                    .and_then(|k| b.extend(&[Seg::Key(k.to_string())])),
                                None => self.origin_of_value(&it),
                            };
                            if let Some(b) = b {
                                o.insert(names[0].to_string(), b);
                            }
                        }
                        f.insert(names[0].to_string(), it);
                    }
                    let mut lp: BTreeMap<&str, Value> = BTreeMap::new();
                    lp.insert("index", Value::from(i + 1));
                    lp.insert("index0", Value::from(i));
                    lp.insert("first", Value::from(i == 0));
                    lp.insert("last", Value::from(i + 1 == len));
                    lp.insert("length", Value::from(len));
                    lp.insert("revindex", Value::from(len - i));
                    f.insert("loop".into(), Value::from(lp));
                    scope.push_with(f, o);
                    let r = self.nodes(children, scope, out, mode, ctx, &inner);
                    scope.pop();
                    r?;
                }
            }
            Node::Set { name, expr } => {
                let v = self.eval(scope, expr, ctx)?;
                if marking && let Some(parent) = at.parent() {
                    self.record_var(parent, index, &v);
                }
                let origin = match path_expr(expr) {
                    Some(_) => self.origin_of(scope, expr),
                    None => self.origin_of_value(&v),
                };
                scope.set(name, v, origin);
            }
            Node::SetBlock { name, children, .. } => {
                // Contenu capturé dans une variable : sans repères.
                let mut s = String::new();
                self.nodes(children, scope, &mut s, mode, ctx, &At::NONE)?;
                scope.set(name, Value::from_safe_string(s), None);
            }
            Node::Slot => {
                if let Some(c) = scope.get("content") {
                    out.push_str(&display(&c, false));
                }
            }
            Node::Use {
                id,
                component,
                args,
                variant,
                attrs,
                children: own,
            } => match self.site.component(component) {
                Some(_) if self.using.borrow().contains(component) => self.warn(format!(
                    "{ctx} : composant « {component} » utilisé dans lui-même, ignoré"
                )),
                Some(c) => {
                    let ctx = format!("{ctx} (composant {component})");
                    // Propriétés : valeur de l'utilisation (évaluée ici), sinon par défaut. Dans
                    // l'éditeur, une valeur écrite (texte) est reliée à l'utilisation, une valeur
                    // lue ailleurs (contenu, données) à sa source.
                    let mut values = BTreeMap::new();
                    let mut origins = BTreeMap::new();
                    for p in &c.props {
                        let here = match (&at.owner, id) {
                            (Some(owner), Some(id)) => Some(Binding::new(Source::Prop {
                                owner: owner.clone(),
                                node: id.clone(),
                                name: p.name.clone(),
                            })),
                            _ => None,
                        };
                        let (v, origin) = match args.get(&p.name) {
                            Some(e) => {
                                let v = self.eval(scope, e, &ctx)?;
                                let o = if revel_edit::canvas::literal(e).is_some() {
                                    here
                                } else {
                                    // Contenu choisi par filtre (`by_slug`) : retrouvé par sa valeur.
                                    self.origin_of(scope, e)
                                        .or_else(|| self.origin_of_entry_path(scope, e, &ctx))
                                        .or_else(|| self.origin_of_value(&v))
                                };
                                (v, o)
                            }
                            // Propriété « Contenu » (D-174) : contenu par défaut de sa collection.
                            None if p.kind == revel_model::PropKind::Entry => {
                                let slug = p.default.as_ref().and_then(|d| d.as_str());
                                let v = match p.entry_expr(slug) {
                                    Some(e) => {
                                        self.eval(scope, &e, &ctx).unwrap_or(Value::UNDEFINED)
                                    }
                                    None => Value::UNDEFINED,
                                };
                                let o = self.origin_of_value(&v);
                                (v, o)
                            }
                            None => (prop_default(p), here),
                        };
                        if let Some(o) = origin.filter(|_| self.editor.is_some()) {
                            origins.insert(p.name.clone(), o);
                        }
                        values.insert(p.name.clone(), v);
                    }
                    // Variante choisie et attributs de cette utilisation (animations) : posés sur
                    // l'élément racine du composant.
                    // Attributs écrits avec des expressions (étiquettes d'un filtre de liste,
                    // D-202) : évalués ici, où le contenu de la liste est connu.
                    // Repère des calques (D-217) : jamais écrit dans le site.
                    let mut own_attrs: Vec<revel_model::Attr> = attrs
                        .iter()
                        .filter(|a| a.name != revel_model::LABEL_ATTR)
                        .cloned()
                        .collect();
                    for a in own_attrs.iter_mut() {
                        if let Some(v) = a
                            .value
                            .as_deref()
                            .filter(|v| v.contains("{{") || v.contains("{%"))
                        {
                            let r = self.render_attr(scope, v, &ctx)?;
                            a.value = Some(r);
                        }
                    }
                    let patched = c.patched_body(variant.as_deref(), &own_attrs);
                    let nodes: &[Node] = patched.as_deref().unwrap_or(&c.body);
                    let own_at = At {
                        owner: at.owner.clone(),
                        parent: id.clone(),
                        branch: Branch::Children,
                        mark: at.mark && id.is_some(),
                    };
                    let body = |out: &mut String| {
                        scope.push_with(values, origins);
                        self.using.borrow_mut().push(c.id.clone());
                        self.slots_in.borrow_mut().push((own.clone(), own_at));
                        let inner = At {
                            mark: at.mark,
                            ..At::root(Owner::Component(c.id.clone()))
                        };
                        let r = self.nodes(nodes, scope, out, mode, &ctx, &inner);
                        self.slots_in.borrow_mut().pop();
                        self.using.borrow_mut().pop();
                        scope.pop();
                        r
                    };
                    match (marking, &at.owner, id) {
                        (true, Some(owner), Some(id)) => self.wrapped(
                            out,
                            Slot::Block {
                                owner: owner.clone(),
                                node: id.clone(),
                                component: Some(c.id.clone()),
                            },
                            body,
                        )?,
                        _ => body(out)?,
                    }
                }
                None => self.warn(format!("{ctx} : composant introuvable « {component} »")),
            },
            Node::Image(img) => {
                let s = |e: &Option<String>, scope: &Scope| -> Result<String, RenderError> {
                    match e {
                        Some(e) => Ok(display(&self.eval(scope, e, ctx)?, false)),
                        None => Ok(String::new()),
                    }
                };
                let args = ImageArgs {
                    src: display(&self.eval(scope, &img.src, ctx)?, false),
                    alt: s(&img.alt, scope)?,
                    sizes: s(&img.sizes, scope)?,
                    class: s(&img.class, scope)?,
                    ratio: s(&img.ratio, scope)?,
                    loading: s(&img.loading, scope)?,
                    widths: s(&img.widths, scope)?
                        .split(',')
                        .filter_map(|w| w.trim().parse().ok())
                        .collect(),
                    native: false,
                };
                // « Do not optimize » (D-226) : réglé sur l'image, ou sur le fichier dans les médias.
                let args = ImageArgs {
                    native: self.native(&img.attrs, &args.src),
                    ..args
                };
                if img.optional && args.src.is_empty() {
                    return Ok(());
                }
                let mut extra = self.image_attrs(&img.attrs, scope, ctx)?;
                // Adresse et texte alternatif reliés à une donnée (D-229) : repères sur l'`<img>`.
                if self.marking(at) {
                    let mut marks: Vec<String> = Vec::new();
                    if let Some(n) =
                        self.attr_slot(scope, "src", &format!("{{{{ {} }}}}", img.src), ctx)
                    {
                        marks.push(n.to_string());
                    }
                    if let Some(alt) = img.alt.as_deref()
                        && revel_edit::canvas::literal(alt).is_none()
                        && let Some(n) =
                            self.attr_slot(scope, "alt", &format!("{{{{ {alt} }}}}"), ctx)
                    {
                        marks.push(n.to_string());
                    }
                    if !marks.is_empty() {
                        extra.push(("data-rv-a".into(), Some(marks.join(","))));
                    }
                }
                match self.input.hooks.image(&args) {
                    Some(html) => {
                        let html = if img.hidden {
                            with_attr(&html, revel_model::HIDDEN_ATTR)
                        } else {
                            html
                        };
                        // Attributs de l'image (interactions, animations, cadrage…, D-223) : sur
                        // l'`<img>` lui-même.
                        let html = with_img_attrs(&html, &extra);
                        // Canevas : l'image optimisée se reconnaît (attributs reportés sur son
                        // `<img>` quand le repère est sur `<picture>`).
                        let html = if marking && img.id.is_some() {
                            with_attr(&html, "data-rv-image")
                        } else {
                            html
                        };
                        match (marking, &img.id) {
                            (true, Some(id)) => out.push_str(&with_marker(&html, id)),
                            _ => out.push_str(&html),
                        }
                    }
                    None => {
                        if let Some(c) = self.site.component("image-placeholder") {
                            let mut f: BTreeMap<String, Value> = BTreeMap::new();
                            f.insert("src".into(), Value::from(args.src.clone()));
                            f.insert("alt".into(), Value::from(args.alt.clone()));
                            f.insert("ratio".into(), Value::from(args.ratio.clone()));
                            f.insert("class".into(), Value::from(args.class.clone()));
                            let body = |out: &mut String| {
                                scope.push(f);
                                let inner = At {
                                    mark: at.mark,
                                    ..At::root(Owner::Component(c.id.clone()))
                                };
                                let r = self.nodes(&c.body, scope, out, mode, ctx, &inner);
                                scope.pop();
                                r
                            };
                            match (marking, &at.owner, &img.id) {
                                (true, Some(owner), Some(id)) => self.wrapped(
                                    out,
                                    Slot::Block {
                                        owner: owner.clone(),
                                        node: id.clone(),
                                        component: None,
                                    },
                                    body,
                                )?,
                                _ => body(out)?,
                            }
                        } else if let (true, Some(id)) = (marking, &img.id) {
                            // Canevas : image sans fichier gardée (vide) pour la voir et la
                            // sélectionner ; rien sur le site publié.
                            let class = args.class.trim();
                            let html = if class.is_empty() {
                                "<img alt=\"\">".to_string()
                            } else {
                                format!(
                                    "<img class=\"{}\" alt=\"\">",
                                    class.replace('&', "&amp;").replace('"', "&quot;")
                                )
                            };
                            out.push_str(&with_marker(&html, id));
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

/// Ajoute un attribut sans valeur à la première balise d'un fragment HTML.
fn with_attr(html: &str, name: &str) -> String {
    match html.find('<').and_then(|i| {
        html[i..]
            .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
            .map(|j| i + j)
    }) {
        Some(end) => format!("{} {name}{}", &html[..end], &html[end..]),
        None => html.to_string(),
    }
}

/// Ajoute des attributs (valeurs déjà échappées) à la balise `<img>` d'un fragment (première
/// balise sinon) : un attribut déjà présent est remplacé, sauf `style`, ajouté à la suite.
fn with_img_attrs(html: &str, attrs: &[(String, Option<String>)]) -> String {
    if attrs.is_empty() {
        return html.to_string();
    }
    let Some(start) = html.find("<img").or_else(|| html.find('<')) else {
        return html.to_string();
    };
    let Some(len) = html[start..].find('>') else {
        return html.to_string();
    };
    let end = start + len;
    let mut tag = html[start..end]
        .trim_end_matches('/')
        .trim_end()
        .to_string();
    for (name, value) in attrs {
        let at = attr_span(&tag, name);
        match (at, value) {
            (Some((a, b, Some(old))), Some(v)) if name.eq_ignore_ascii_case("style") => {
                let old = old.trim().trim_end_matches(';');
                let joined = if old.is_empty() {
                    v.clone()
                } else {
                    format!("{old};{v}")
                };
                tag.replace_range(a..b, &format!(" {name}=\"{joined}\""));
            }
            // Classes calculées d'une image optimisée : ajoutées à celle du raccourci.
            (Some((a, b, Some(old))), Some(v)) if name.eq_ignore_ascii_case("class") => {
                let joined = format!("{} {}", old.trim(), v.trim()).trim().to_string();
                tag.replace_range(a..b, &format!(" class=\"{joined}\""));
            }
            (Some((a, b, _)), _) => {
                let new = match value {
                    Some(v) => format!(" {name}=\"{v}\""),
                    None => format!(" {name}"),
                };
                tag.replace_range(a..b, &new);
            }
            (None, Some(v)) => tag.push_str(&format!(" {name}=\"{v}\"")),
            (None, None) => tag.push_str(&format!(" {name}")),
        }
    }
    format!("{}{tag}{}", &html[..start], &html[end..])
}

/// Position (espaces avant compris) et valeur de l'attribut `name` dans une balise ouvrante
/// (`<img a="1" b>` sans le `>`), lue attribut par attribut (un nom dans une valeur ne compte pas).
fn attr_span(tag: &str, name: &str) -> Option<(usize, usize, Option<String>)> {
    let b = tag.as_bytes();
    let mut i = tag.find(|c: char| c.is_whitespace())?;
    while i < b.len() {
        let space = i;
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let n0 = i;
        while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'=' {
            i += 1;
        }
        if n0 == i {
            break;
        }
        let this = &tag[n0..i];
        let mut value = None;
        if i < b.len() && b[i] == b'=' {
            i += 1;
            match b.get(i) {
                Some(&q) if q == b'"' || q == b'\'' => {
                    let close = tag[i + 1..].find(q as char).map_or(b.len(), |c| i + 1 + c);
                    value = Some(tag[i + 1..close.min(b.len())].to_string());
                    i = (close + 1).min(b.len());
                }
                _ => {
                    let v0 = i;
                    while i < b.len() && !b[i].is_ascii_whitespace() {
                        i += 1;
                    }
                    value = Some(tag[v0..i].to_string());
                }
            }
        }
        if this.eq_ignore_ascii_case(name) {
            return Some((space, i, value));
        }
    }
    None
}

/// Ajoute `data-rv` à la première balise d'un fragment HTML (`<picture …>`, `<img …>`).
fn with_marker(html: &str, id: &str) -> String {
    let Some(start) = html.find('<') else {
        return html.to_string();
    };
    let name_end = html[start + 1..]
        .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
        .map(|i| start + 1 + i);
    match name_end {
        Some(e) if e > start + 1 => format!(
            "{} data-rv=\"{}\"{}",
            &html[..e],
            escape_attr(id),
            &html[e..]
        ),
        _ => html.to_string(),
    }
}

/// Valeur affichée : rien pour `none`/indéfini ; échappée sauf valeur sûre (`| safe`).
/// Résumé d'une valeur pour le panneau Variables.
pub(crate) fn shown(v: &Value) -> Shown {
    use minijinja::value::ValueKind;
    const MAX: usize = 160;
    match v.kind() {
        ValueKind::Undefined | ValueKind::None => Shown::Empty,
        ValueKind::Bool | ValueKind::Number => Shown::Literal {
            text: v.to_string(),
        },
        ValueKind::String => {
            let s = v.as_str().unwrap_or_default();
            if s.trim().is_empty() {
                return Shown::Empty;
            }
            let mut text: String = s.chars().take(MAX).collect();
            if s.chars().nth(MAX).is_some() {
                text.push('…');
            }
            Shown::Text {
                text,
                html: v.is_safe(),
            }
        }
        ValueKind::Seq | ValueKind::Iterable => Shown::List {
            len: v.len().unwrap_or(0),
        },
        _ => {
            let text = |x: Value| {
                x.as_str()
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| s.chars().take(80).collect::<String>())
            };
            let label = ["title", "name", "label"]
                .iter()
                .find_map(|k| v.get_attr(k).ok().and_then(text))
                .or_else(|| {
                    v.get_attr("data")
                        .ok()
                        .and_then(|d| d.get_attr("title").ok())
                        .and_then(text)
                });
            Shown::Object {
                len: v.len().unwrap_or(0),
                label,
            }
        }
    }
}

pub(crate) fn display(v: &Value, escape_unsafe: bool) -> String {
    if v.is_undefined() || v.is_none() {
        return String::new();
    }
    let s = v.to_string();
    if escape_unsafe && !v.is_safe() {
        escape(&s)
    } else {
        s
    }
}

// ------------------------------------------------------------------ filtres

pub(crate) fn absolute_url(url: &str, base: &str) -> String {
    if url.is_empty() {
        return base.to_string();
    }
    match url::Url::parse(base).and_then(|b| b.join(url)) {
        Ok(u) => u.to_string(),
        Err(_) => url.to_string(),
    }
}

/// Date ISO (avec ou sans heure/fuseau) ou horodatage -> UTC.
pub(crate) fn parse_date(s: &str) -> Option<DateTime<Utc>> {
    let s = s.trim();
    if let Ok(d) = DateTime::parse_from_rfc3339(s) {
        return Some(d.with_timezone(&Utc));
    }
    for f in [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M",
    ] {
        if let Ok(d) = NaiveDateTime::parse_from_str(s, f) {
            return Some(d.and_utc());
        }
    }
    if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        return d.and_hms_opt(0, 0, 0).map(|d| d.and_utc());
    }
    s.parse::<i64>()
        .ok()
        .and_then(DateTime::from_timestamp_millis)
}

/// Date en toutes lettres (filtre `date_text`).
pub(crate) fn date_text(d: &DateTime<Utc>, locale: &str, style: &str) -> String {
    use chrono::Datelike;
    revel_edit::dates::text(d.year(), d.month(), d.day(), locale, style)
}

fn items_of(v: &Value) -> Vec<Value> {
    if v.is_undefined() || v.is_none() {
        return Vec::new();
    }
    v.try_iter().map(|i| i.collect()).unwrap_or_default()
}

/// Lit un chemin `a.b.c` dans une valeur.
fn path(v: &Value, p: &str) -> Value {
    let mut cur = v.clone();
    for part in p.split('.') {
        cur = cur.get_attr(part).unwrap_or(Value::UNDEFINED);
    }
    cur
}

fn register_filters(env: &mut Environment<'static>, input: &BuildInput) {
    let now = input.now;
    env.add_function("now", move || Value::from(now.to_rfc3339()));
    // Comme Nunjucks : longueur d'une valeur absente = 0 (au lieu d'une erreur).
    env.add_filter("length", |v: Value| -> Result<Value, Error> {
        if v.is_undefined() || v.is_none() {
            return Ok(Value::from(0));
        }
        v.len()
            .map(Value::from)
            .ok_or_else(|| Error::new(ErrorKind::InvalidOperation, "longueur indisponible"))
    });
    env.add_filter("limit", |v: Value, n: usize| {
        Value::from(items_of(&v).into_iter().take(n).collect::<Vec<_>>())
    });
    env.add_filter("without", |v: Value, url: Value| {
        Value::from(
            items_of(&v)
                .into_iter()
                .filter(|i| i.get_attr("url").ok().as_ref() != Some(&url))
                .collect::<Vec<_>>(),
        )
    });
    // Contenu voisin dans une collection, avec les noms d'Eleventy : `page` (la page ou son
    // adresse) ; `wrap` : du dernier au premier et du premier au dernier (liens « précédent »,
    // « suivant » d'une page de contenu).
    for (name, step) in [
        ("getNextCollectionItem", 1isize),
        ("getPreviousCollectionItem", -1isize),
    ] {
        env.add_filter(name, move |v: Value, page: Value, wrap: Option<bool>| {
            let items = items_of(&v);
            let url = if page.as_str().is_some() {
                page.clone()
            } else {
                path(&page, "url")
            };
            let Some(i) = items.iter().position(|it| path(it, "url") == url) else {
                return Value::UNDEFINED;
            };
            let n = items.len() as isize;
            let j = i as isize + step;
            let j = if wrap.unwrap_or(false) {
                j.rem_euclid(n)
            } else if (0..n).contains(&j) {
                j
            } else {
                return Value::UNDEFINED;
            };
            items[j as usize].clone()
        });
    }
    // Outil « Previous / Next » (D-218, nom de Framer) : contenu voisin en liste d'un élément (ou
    // vide), pour qu'une boucle le montre avec les champs de ce contenu et disparaisse aux bouts.
    // `collections.pieces | neighbor(page, "next", true)` ; `true` : du dernier au premier.
    env.add_filter(
        "neighbor",
        |v: Value, page: Value, dir: Option<String>, wrap: Option<bool>| {
            let items = items_of(&v);
            let url = if page.as_str().is_some() {
                page.clone()
            } else {
                path(&page, "url")
            };
            let Some(i) = items.iter().position(|it| path(it, "url") == url) else {
                return Value::from(Vec::<Value>::new());
            };
            let step: isize = if dir.as_deref() == Some("previous") {
                -1
            } else {
                1
            };
            let n = items.len() as isize;
            let j = i as isize + step;
            let j = if wrap.unwrap_or(false) {
                j.rem_euclid(n)
            } else if (0..n).contains(&j) {
                j
            } else {
                return Value::from(Vec::<Value>::new());
            };
            // Une collection d'un seul contenu ne se montre pas comme son propre voisin.
            if j as usize == i {
                return Value::from(Vec::<Value>::new());
            }
            Value::from(vec![items[j as usize].clone()])
        },
    );
    // Contenu d'une collection par son identifiant (outil « Champ CMS » hors d'une liste, D-196) :
    // `entry("projets", "atlas").data.client`. Écrit sans filtre ni parenthèse autour, pour que
    // les réglages d'un texte relié le lisent comme un champ.
    env.add_function(
        "entry",
        |state: &minijinja::State, collection: String, slug: Value| {
            let list = state
                .lookup("collections")
                .and_then(|c| c.get_attr(&collection).ok())
                .unwrap_or(Value::UNDEFINED);
            items_of(&list)
                .into_iter()
                .find(|i| path(i, "data.slug") == slug)
                .unwrap_or(Value::UNDEFINED)
        },
    );
    env.add_filter("by_slug", |v: Value, slug: Value| {
        items_of(&v)
            .into_iter()
            .find(|i| path(i, "data.slug") == slug)
            .unwrap_or(Value::UNDEFINED)
    });
    // Champ de référence simple (texte) ou multiple (liste) : contenus désignés, dans l'ordre.
    env.add_filter("by_slugs", |v: Value, slugs: Value| {
        let items = items_of(&v);
        let slugs = if slugs.as_str().is_some() {
            vec![slugs]
        } else {
            items_of(&slugs)
        };
        Value::from(
            slugs
                .iter()
                .filter_map(|s| items.iter().find(|i| &path(i, "data.slug") == s).cloned())
                .collect::<Vec<_>>(),
        )
    });
    // Numéro de téléphone écrit pour un lien `tel:` (« +33 (0)4 72 27 03 74 » -> « +33472270374 ») :
    // le « (0) » d'un numéro international retiré, seuls le `+` initial et les chiffres gardés.
    env.add_filter("tel", |v: Value| {
        let text = if v.is_undefined() || v.is_none() {
            String::new()
        } else {
            v.to_string()
        };
        Value::from(tel_link(&text))
    });
    // Adresse écrite pour un lien vers un plan : rue, code postal, ville (sinon toutes les valeurs
    // de l'objet), séparés par des espaces et encodés pour une adresse web.
    env.add_filter("map_query", |v: Value| Value::from(map_query(&v)));
    // Mots entre astérisques mis en valeur (`*mot*` -> `<em class="accent">mot</em>`), le reste
    // échappé : texte court d'un champ avec un mot en couleur.
    env.add_filter("emphasis", |v: Value, cls: Option<String>| {
        let text = if v.is_undefined() || v.is_none() {
            String::new()
        } else {
            v.to_string()
        };
        // Apostrophes gardées telles quelles : la typographie du texte les rend courbes.
        let esc = crate::html::escape_text(&text).replace('"', "&quot;");
        let re = regex::Regex::new(r"\*([^*]+)\*").expect("regex");
        let class = cls.unwrap_or_else(|| "accent".into());
        let class = crate::html::escape(&class);
        Value::from_safe_string(
            re.replace_all(&esc, format!("<em class=\"{class}\">$1</em>").as_str())
                .into_owned(),
        )
    });
    // Dessin d'une icône de Revel d'après son nom (variable « Icône » d'un composant, D-196) :
    // contenu de son `<svg>` ; nom inconnu : rien.
    env.add_filter("icon", |v: Value| {
        let name = v.as_str().unwrap_or_default().to_string();
        Value::from_safe_string(
            revel_edit::icons::icon(&name)
                .unwrap_or_default()
                .to_string(),
        )
    });
    // Filtres de liste reliés à un champ (D-202) : boutons (`collections.c |
    // filter_values("discipline")` : `value` comparée, `label` affiché) et étiquettes d'un
    // contenu (`item | filter_tags("discipline")`), comparées par clé (`slugify`).
    env.add_filter("filter_values", |v: Value, field: String| {
        let items = items_of(&v);
        let raw = items.iter().flat_map(|i| {
            let d = serde_json::to_value(path(i, &format!("data.{field}"))).unwrap_or_default();
            let label = path(i, &format!("labels.{field}"))
                .as_str()
                .map(str::to_string);
            let single = !d.is_array();
            revel_model::field_strings(&d)
                .into_iter()
                .map(move |s| (s, if single { label.clone() } else { None }))
        });
        Value::from(
            revel_model::filter_values(raw)
                .into_iter()
                .map(|(value, label)| {
                    let mut m = BTreeMap::new();
                    m.insert("value".to_string(), Value::from(value));
                    m.insert("label".to_string(), Value::from(label));
                    Value::from(m)
                })
                .collect::<Vec<_>>(),
        )
    });
    env.add_filter("filter_tags", |v: Value, field: String| {
        let d = serde_json::to_value(path(&v, &format!("data.{field}"))).unwrap_or_default();
        let mut keys: Vec<String> = Vec::new();
        for k in revel_model::field_strings(&d)
            .iter()
            .map(|s| revel_model::slugify(s))
        {
            if !k.is_empty() && !keys.contains(&k) {
                keys.push(k);
            }
        }
        Value::from(keys.join(" "))
    });
    // Texte cherché d'un contenu par l'outil « Search » de portée Liste (D-237) : champs choisis
    // (`content` : texte de la page du contenu, sans balises), repliés comme dans le script
    // (minuscules, sans accents), séparés par une espace.
    env.add_filter("search_text", |v: Value, fields: String| {
        static TAGS: std::sync::LazyLock<regex::Regex> =
            std::sync::LazyLock::new(|| regex::Regex::new(r"(?s)<[^>]*>").expect("regex"));
        let mut out: Vec<String> = Vec::new();
        for f in fields.split(',').map(str::trim).filter(|f| !f.is_empty()) {
            let raw = if f == "content" {
                path(&v, "content")
                    .as_str()
                    .map(|h| TAGS.replace_all(h, " ").to_string())
                    .unwrap_or_default()
            } else {
                let d = serde_json::to_value(path(&v, &format!("data.{f}"))).unwrap_or_default();
                revel_model::field_strings(&d).join(" ")
            };
            let t = revel_model::search::fold(&raw, false);
            if !t.is_empty() {
                out.push(t);
            }
        }
        Value::from(out.join(" "))
    });
    // Contenus désignés mis en premier (dans l'ordre des adresses), puis les autres.
    env.add_filter(
        "pick_first",
        |v: Value, slugs: Value, min: Option<usize>, without: Option<Value>| {
            let items = items_of(&v);
            // Contenu affiché retiré de ceux qui complètent (un contenu choisi reste).
            let kept = |i: &Value| {
                without
                    .as_ref()
                    .is_none_or(|u| u.is_undefined() || u.is_none() || path(i, "url") != *u)
            };
            // Champ vide ou absent : aucun contenu mis en premier.
            let slugs: Vec<Value> = if slugs.as_str().is_some() {
                vec![slugs]
            } else {
                items_of(&slugs)
            }
            .into_iter()
            .filter(|s| s.as_str().is_some_and(|x| !x.is_empty()))
            .collect();
            let mut out: Vec<Value> = slugs
                .iter()
                .filter_map(|s| items.iter().find(|i| &path(i, "data.slug") == s).cloned())
                .collect();
            // Pas assez de contenus désignés : la liste ordinaire.
            if min.is_some_and(|m| out.len() < m) {
                return Value::from(items.into_iter().filter(|i| kept(i)).collect::<Vec<_>>());
            }
            for i in items {
                if !slugs.contains(&path(&i, "data.slug")) && kept(&i) {
                    out.push(i);
                }
            }
            Value::from(out)
        },
    );
    env.add_filter(
        "where_contains",
        |v: Value, field: String, needle: Value| {
            Value::from(
                items_of(&v)
                    .into_iter()
                    .filter(|i| items_of(&path(i, &field)).contains(&needle))
                    .collect::<Vec<_>>(),
            )
        },
    );
    env.add_filter("find_by", |v: Value, field: String, needle: Value| {
        items_of(&v)
            .into_iter()
            .find(|i| path(i, &field) == needle)
            .unwrap_or(Value::UNDEFINED)
    });
    env.add_filter("date", |v: Value, fmt: String| -> Result<Value, Error> {
        if v.is_undefined() || v.is_none() {
            return Ok(Value::from(""));
        }
        Ok(Value::from(
            parse_date(&v.to_string())
                .map(|d| d.format(&fmt).to_string())
                .unwrap_or_default(),
        ))
    });
    // Date écrite en toutes lettres dans la langue donnée (D-73) : `long` (16 octobre 2026),
    // `month` (octobre 2026), `short` (16 oct. 2026).
    env.add_filter(
        "date_text",
        |v: Value, locale: Option<String>, style: Option<String>| -> Value {
            if v.is_undefined() || v.is_none() {
                return Value::from("");
            }
            Value::from(
                parse_date(&v.to_string())
                    .map(|d| {
                        date_text(
                            &d,
                            locale.as_deref().unwrap_or("fr"),
                            style.as_deref().unwrap_or("long"),
                        )
                    })
                    .unwrap_or_default(),
            )
        },
    );
    env.add_filter("iso_date", |v: Value| {
        Value::from(
            parse_date(&v.to_string())
                .map(|d| d.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string())
                .unwrap_or_default(),
        )
    });
    env.add_filter("utc_string", |v: Value| {
        Value::from(
            parse_date(&v.to_string())
                .map(|d| d.format("%a, %d %b %Y %H:%M:%S GMT").to_string())
                .unwrap_or_default(),
        )
    });
    env.add_filter("strip_tags", |v: Value| {
        let s = if v.is_undefined() || v.is_none() {
            String::new()
        } else {
            v.to_string()
        };
        let re = regex::Regex::new(r"<[^>]+>").expect("regex");
        let t = re.replace_all(&s, " ");
        Value::from(t.split_whitespace().collect::<Vec<_>>().join(" "))
    });
    // Temps de lecture en minutes (D-172) : mots de tout le texte de la valeur (chaîne, liste,
    // objet : blocs d'un contenu par exemple), balises retirées, 200 mots par minute, 1 au moins.
    env.add_filter("reading_time", |v: Value, wpm: Option<u32>| {
        fn words(v: &Value, n: &mut usize) {
            if let Some(s) = v.as_str() {
                let re = regex::Regex::new(r"<[^>]+>").expect("regex");
                *n += re.replace_all(s, " ").split_whitespace().count();
            } else if let Ok(it) = v.try_iter() {
                let map = v.kind() == minijinja::value::ValueKind::Map;
                for k in it {
                    if map {
                        if let Ok(x) = v.get_item(&k) {
                            words(&x, n);
                        }
                    } else {
                        words(&k, n);
                    }
                }
            }
        }
        let mut n = 0;
        words(&v, &mut n);
        let wpm = wpm.unwrap_or(200).max(1) as usize;
        Value::from(n.div_ceil(wpm).max(1))
    });
    env.add_filter("truncate", |v: Value, n: Option<usize>| {
        let s = v.to_string();
        let n = n.unwrap_or(160);
        let chars: Vec<char> = s.chars().collect();
        if chars.len() <= n {
            return Value::from(s);
        }
        let cut: String = chars[..n.saturating_sub(1)].iter().collect();
        let re = regex::Regex::new(r"\s+\S*$").expect("regex");
        Value::from(format!("{}…", re.replace(&cut, "")))
    });
    env.add_filter("json", |v: Value| -> Result<Value, Error> {
        serde_json::to_string(&v)
            .map(Value::from)
            .map_err(|e| Error::new(ErrorKind::InvalidOperation, e.to_string()))
    });
    env.add_filter("absolute_url", |v: Value, base: String| {
        let u = if v.is_undefined() || v.is_none() {
            String::new()
        } else {
            v.to_string()
        };
        Value::from(absolute_url(&u, &base))
    });
    env.add_filter(
        "regex_replace",
        |v: Value, pattern: String, rep: String| -> Result<Value, Error> {
            let re = regex::Regex::new(&pattern)
                .map_err(|e| Error::new(ErrorKind::InvalidOperation, e.to_string()))?;
            let safe = v.is_safe();
            let s = if v.is_undefined() || v.is_none() {
                String::new()
            } else {
                v.to_string()
            };
            let r = re.replace_all(&s, rep.as_str()).into_owned();
            Ok(if safe {
                Value::from_safe_string(r)
            } else {
                Value::from(r)
            })
        },
    );
    env.add_filter(
        "regex_capture",
        |v: Value, pattern: String, group: Option<usize>| -> Result<Value, Error> {
            let re = regex::Regex::new(&pattern)
                .map_err(|e| Error::new(ErrorKind::InvalidOperation, e.to_string()))?;
            let s = if v.is_undefined() || v.is_none() {
                String::new()
            } else {
                v.to_string()
            };
            Ok(re
                .captures(&s)
                .and_then(|c| c.get(group.unwrap_or(1)))
                .map(|m| Value::from(m.as_str()))
                .unwrap_or(Value::from("")))
        },
    );
    let hooks = input.hooks.clone();
    env.add_filter("media_exists", move |v: Value| {
        Value::from(!v.is_undefined() && !v.is_none() && hooks.media_exists(&v.to_string()))
    });
    let hooks = input.hooks.clone();
    env.add_filter("share_image", move |v: Value, base: String| {
        let s = if v.is_undefined() || v.is_none() {
            String::new()
        } else {
            v.to_string()
        };
        Value::from(hooks.share_image(&s, &base))
    });
}

/// Valeur JSON -> valeur d'expression.
pub(crate) fn from_json(v: &serde_json::Value) -> Value {
    Value::from(minijinja::value::Serde(v))
}

/// Valeur d'une propriété sans valeur à l'utilisation : sa valeur par défaut, sinon vide (texte,
/// image, lien) ou faux (visibilité).
fn prop_default(p: &revel_model::PropDef) -> Value {
    match &p.default {
        Some(d) => from_json(d),
        None if p.kind == revel_model::PropKind::Switch => Value::from(false),
        None if p.kind == revel_model::PropKind::List => Value::from(Vec::<Value>::new()),
        None => Value::from(""),
    }
}

/// Numéro de téléphone d'un lien `tel:` : `(0)` retiré, `+` initial et chiffres gardés.
pub(crate) fn tel_link(text: &str) -> String {
    let t = text.replace("(0)", "");
    let t = t.trim();
    let mut out = String::new();
    for (i, c) in t.chars().enumerate() {
        if c.is_ascii_digit() || (c == '+' && i == 0) {
            out.push(c);
        }
    }
    out
}

/// Adresse d'un lien vers un plan (`7%20rue%20Transversale%2069009%20Lyon`).
pub(crate) fn map_query(v: &Value) -> String {
    let text = |x: Option<Value>| -> Option<String> {
        x.filter(|x| !x.is_undefined() && !x.is_none())
            .map(|x| x.to_string())
            .filter(|s| !s.trim().is_empty())
    };
    let parts: Vec<String> = if v.as_str().is_some() || v.as_object().is_none() {
        text(Some(v.clone())).into_iter().collect()
    } else {
        let known: Vec<String> = [
            "street",
            "address",
            "postcode",
            "zip",
            "postal_code",
            "city",
        ]
        .iter()
        .filter_map(|k| text(v.get_attr(k).ok()))
        .collect();
        if known.is_empty() {
            v.try_iter()
                .map(|it| it.filter_map(|k| text(v.get_item(&k).ok())).collect())
                .unwrap_or_default()
        } else {
            known
        }
    };
    let joined = parts.join(" ");
    let mut out = String::new();
    for b in joined.bytes() {
        match b {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'!'
            | b'~'
            | b'*'
            | b'\''
            | b'('
            | b')' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Expression du libellé d'un champ « choix » lu tel quel (`item.data.discipline` ->
/// `item.labels.discipline`, aussi `entry("c", "s").data.x` et `collections.c[0].data.x`) ;
/// expression filtrée ou calculée : `None`.
fn choice_label_expr(expr: &str) -> Option<String> {
    let e = expr.trim();
    let (base, field) = e.rsplit_once(".data.")?;
    let ident = |t: &str| {
        !t.is_empty()
            && t.chars().all(|c| c.is_alphanumeric() || c == '_')
            && !t.starts_with(|c: char| c.is_ascii_digit())
    };
    if !ident(field) || base.contains('|') || base.contains(' ') && !base.starts_with("entry(") {
        return None;
    }
    let plain = base.starts_with("entry(") && base.ends_with(')')
        || base
            .split('.')
            .all(|p| ident(p.split('[').next().unwrap_or_default()));
    plain.then(|| format!("{base}.labels.{field}"))
}

/// Rang du séparateur d'un défilement (D-217), s'il en a un.
fn ticker_separator(attrs: &[revel_model::Attr], children: &[Node]) -> Option<usize> {
    if revel_model::tool_of(attrs) != Some("ticker") {
        return None;
    }
    children.iter().position(revel_model::is_separator)
}

/// Élément d'un défilement (suivi d'un séparateur) : tout sauf les blancs et les commentaires.
fn is_ticker_item(n: &Node) -> bool {
    match n {
        Node::Text { text } => !text.trim().is_empty(),
        Node::Html { html } => !html.trim().is_empty() && !html.trim_start().starts_with("<!--"),
        Node::Set { .. } | Node::SetBlock { .. } => false,
        _ => true,
    }
}

#[cfg(test)]
mod img_attr_tests {
    use super::with_img_attrs;
    fn v(n: &str, x: Option<&str>) -> (String, Option<String>) {
        (n.into(), x.map(str::to_string))
    }

    /// Attributs d'une image optimisée posés sur son `<img>` (D-223) : style ajouté à celui du
    /// raccourci, attribut existant remplacé, nom présent dans une valeur ignoré.
    #[test]
    fn attributs_sur_l_img() {
        let html = r#"<picture style="display:contents"><source srcset="a.webp"><img src="a.jpg" alt="un id ici" style="aspect-ratio:4/3" loading="lazy"></picture>"#;
        let out = with_img_attrs(
            html,
            &[
                v("style", Some("object-fit:cover")),
                v("loading", Some("eager")),
                v("id", Some("x")),
                v("hidden", None),
            ],
        );
        assert!(
            out.starts_with(r#"<picture style="display:contents"><source srcset="a.webp"><img "#),
            "{out}"
        );
        assert!(
            out.contains(r#"style="aspect-ratio:4/3;object-fit:cover""#),
            "{out}"
        );
        assert!(
            out.contains(r#"loading="eager""#) && !out.contains("lazy"),
            "{out}"
        );
        assert!(
            out.contains(r#"alt="un id ici""#) && out.contains(r#" id="x""#),
            "{out}"
        );
        assert!(out.ends_with(" hidden></picture>"), "{out}");
        assert_eq!(
            with_img_attrs("<img src=\"a\"/>", &[v("id", Some("y"))]),
            "<img src=\"a\" id=\"y\">"
        );
    }
}

#[cfg(test)]
mod tel_tests {
    #[test]
    fn numeros() {
        assert_eq!(super::tel_link("+33 (0)4 72 27 03 74"), "+33472270374");
        assert_eq!(super::tel_link("04.72.27.03.74"), "0472270374");
        let addr = minijinja::Value::from(minijinja::value::Serde(serde_json::json!({
            "street": "7 rue Transversale", "postcode": "69009", "city": "Lyon", "country": "FR"
        })));
        assert_eq!(
            super::map_query(&addr),
            "7%20rue%20Transversale%2069009%20Lyon"
        );
    }
}
