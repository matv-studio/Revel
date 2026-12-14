# Revel — mémoire de l'app

Éditeur visuel de sites (Rust, Tauri 2, interface Leptos). Dépôt public `matv-studio/Revel`.

## Reprise
1. Lire `docs/ETAT.md` (section « Reprise », puis la dernière entrée datée) et `docs/DECISIONS.md`
   (D-01 à D-240). Les décisions récentes priment sur les anciennes qu'elles remplacent.
2. Environnement, scripts de vérification et pièges : `docs/ETAT.md` § 3, 4 et 6.

## Règles propres à l'app
- Une seule branche : `main`. Auteur des commits : `matv-studio
  <285979032+matv-studio@users.noreply.github.com>`. Messages en français, `[skip ci]` à chaque
  envoi ; terminer par les lignes `Co-Authored-By` et `Claude-Session`.
- Avant chaque envoi : fmt (racine et `apps/revel-ui`), clippy (espace de travail et interface en
  wasm32), tests, essais de bout en bout (`docs/ETAT.md` § 4).
- **Lancer les flux GitHub comme Cleis** (demande de l'utilisateur du 01/12/2026) : par l'API REST,
  la session ne pousse pas d'étiquette elle-même (proxy) :
  - CI du dernier commit : `gh api -X POST repos/matv-studio/Revel/actions/workflows/ci.yml/dispatches
    -f ref=main -f 'inputs[systemes]=tous'` ; suivi : `gh api "repos/matv-studio/Revel/actions/runs?head_sha=<sha>"`.
  - Version, une fois la CI verte : notes **en anglais** dans `docs/notes/vX.Y.Z.md` (et
    `docs/RELEASE-NOTES.md`) avant l'étiquette ; puis `gh api -X POST
    repos/matv-studio/Revel/actions/workflows/tag.yml/dispatches -f ref=main -f 'inputs[tag]=vX.Y.Z'
    -f 'inputs[sha]=<sha>' -f 'inputs[message]=Revel X.Y.Z'` : `tag.yml` pose l'étiquette (refusée si
    elle ne correspond pas à la version du commit ou si le commit n'est pas sur `main`) et lance
    `release.yml` sur elle (toutes les plateformes) ; le brouillon reprend `docs/notes/vX.Y.Z.md`.
  - Notes à corriger après coup : `notes.yml` (`-f 'inputs[version]=vX.Y.Z'`).
  - L'étiquette se pose sur le dernier commit de `main` (un commit dont `.github/workflows/` diffère de
    `main` est refusé).
  - Si l'API refuse le lancement : le dire, et donner à l'utilisateur le lancement à faire dans
    l'onglet Actions (ou `gh workflow run …` depuis son ordinateur).
- Jamais de publication de version, de réglage, de secret ni de clé du dépôt : le brouillon est publié
  par l'utilisateur.
- Interface : 15 langues (`crates/revel-i18n/locales`), aucune phrase d'explication visible
  (info-bulles), maquette validée avant toute fonction d'interface, maquettes et captures en **thème sombre seulement**
  (demande du 14/12/2026).
- Sortes de nœuds (D-223) : un réglage rangé en attribut se lit et s'écrit par `Node::attrs()` /
  `attrs_mut()` / `attr()` et les commandes `SetAttr`/`RemoveAttr` (élément, utilisation de composant,
  image optimisée), jamais par un `match Node::Element { attrs, .. }` propre à l'outil. Tout outil d'image
  s'essaie sur une image écrite ET une image optimisée (`{% image %}`, celle d'Insertion › Image et des
  sites importés) ; `tools/parity-e2e.mjs` doit passer (d'abord sans les classes, mode par défaut,
  puis avec `PARITY_CLASSES=1`), et une nouvelle sorte « jumelle » s'y ajoute. Le mode sans classes est
  prioritaire pour toute compatibilité (demande du 12/12/2026).
- **Instructions du MCP à jour** (demande du 13/12/2026) : tout outil, réglage, attribut ou règle de
  construction ajouté ou changé est décrit dans le même lot dans `crates/revel-mcp/src/tools.rs`
  (`INSTRUCTIONS` et descriptions des outils), pour qu'un assistant construise avec les outils actuels.
- **Balayage avant livraison** (13/12/2026, après D-231) : un réglage ajouté à un outil est cherché sur
  toutes ses jumelles (même fonction sur une autre sorte de nœud) et chaque champ qui peut afficher une
  valeur reliée est couvert par l'essai « aucune expression visible » (`tools/sweep-e2e.mjs`) ; pas
  seulement le cas demandé. Liste des jumelles : `docs/JUMELLES.md`.
- Modèles : sources `templates/` (Nunjucks), catalogue compilé `catalog/` (`revel templates-compile
  templates catalog`), `revel audit` à 0 pour chaque modèle (D-214, D-215).
