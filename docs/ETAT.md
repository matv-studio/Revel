# Revel — état du projet (copie publique de la note de passation)

Copie de la note tenue par Claude dans le projet claude.ai « Revel » (`claude/revel-etat.md`), pour
reprendre le travail depuis n'importe quel compte ou chat : modifications faites, problèmes rencontrés,
solutions, méthodes et pièges. Les emplacements propres à l'ordinateur de l'utilisateur sont remplacés par
`<dossier Revel du PC>` ; l'adresse du chat en cours est donnée par le rappel système de chaque nouveau chat.
Produite par `tools/etat-public.py`, mise à jour en même temps que la note (règle de la section « Reprise »).

Mis à jour le 17/12/2026 (version 1.0.6 : D-243 à D-248 ; dépôt public : exemples fictifs à la place des données réelles, D-248 ; référence simple, « Add tag if », points et fondu du diaporama, relevé du contenu choisi, D-244 à D-247 ; passage aux calques : état « Active » des outils et code du site, D-243 ; version 1.0.5 : icône du site lisible par Google, D-241 ; outil Search, D-237 ; accent de Cleis, D-238 ; tailles des panneaux par état, D-239 ; passe d'animations, D-240 ; couleurs du site dans le lecteur, site modifié hors de Revel, D-236 ; lecteur vidéo absent des sites construits sous Windows, D-235 ; version 1.0.4 : édition du texte par lettre, D-233 ; balayage des valeurs reliées, D-234 ; import par calque, D-232 ; vidéo de la page, D-231 ; version 1.0.3 : liens vers une section dans une colonne qui défile, visionneuse, rien de nouveau dans les décisions ; fichiers d'une version allégés, SHA256SUMS.txt, D-224 ; images optimisées au niveau des autres images, essai de parité, version 1.0.2, D-223 ; vignette de l'accueil reprise à la publication et à la synchronisation, vidéos dans Médias, média au clic, version 1.0.1, D-222 ; publication dans `docs/` de la branche des sources, compte gardé, corrections de la 1.0.1, D-221 ; accordéon de MATV, volets ouverts par la sélection, D-220 ; essais de l'éditeur sur Eyecandy et défauts corrigés, D-219 ; relecture MATV, noms des icônes traduits, outil Previous / Next, import des collections, détails mineurs, D-218 ; outils d'Eyecandy refaits, aperçus du référencement, suppression définitive, D-217 ; suppression d'un site sous Windows, titre partagé, maquettes D-216 ; modèles par calque, D-214 ; Eyecandy Demo et site de démonstration, D-215 ; version 0.9.0). Section « Reprise » ajoutée le 21/10/2026 pour continuer
dans un nouveau chat du projet « Sites Webs » sans perdre la façon de travailler.

## 17/12/2026 (soir) : version 1.0.6

- **Demande** : construire la 1.0.6 pour mettre en ligne le site de l'agence repris (il lui faut le fondu,
  les points et la correction des états, D-243 à D-247).
- Numéro de version (Cargo, Tauri, interface ; préversion du simulateur passée à 1.0.7-beta.1, plus récente que la version courante, et `editor-e2e.mjs`), notes en anglais
  (`docs/notes/v1.0.6.md`, `docs/RELEASE-NOTES.md`), CI verte, puis étiquette `v1.0.6` par `tag.yml` ;
  le brouillon est publié par l'utilisateur.

## 17/12/2026 (après-midi) : dépôt public neutralisé (D-248)

- **Demande** : relire le dépôt public (README, fichiers, historique) : aucune adresse, coordonnée ou nom
  de société révélé, aucune clé ni secret en clair. Option retenue : fichiers actuels seulement.
- Aucun secret trouvé. Données réelles remplacées par des exemples fictifs (agence « Lumen »,
  `lumen.example`, voir D-248) dans le code, les essais, le simulateur et les notes ; captures gardées telles quelles (décision de
  l'utilisateur).
- Le site de l'agence et son dépôt privé sont nommés dans la note de passation du PC, plus ici.
- **Règle** : tout nouvel exemple, essai ou capture utilise des données fictives (`*.example`, noms
  inventés) ; avant un envoi, `git grep -i` sur les noms réels listés dans la note du PC doit être vide.

## 17/12/2026 : relevé à 0 pour le site de l'agence, outils D-244 à D-247

- **Demande** : traiter ce que `revel audit` relève encore sur le site (109 après la conversion), en créant
  les outils qui manquent. Maquettes validées le 17/12 (référence simple, « Add tag if », points du
  diaporama).
- Revel : contenu choisi par une utilisation reconnu par le relevé, et superposition du fondu par l'outil
  (D-244) ; référence simple lue comme une liste d'un seul (D-245) ; étiquettes ajoutées selon un oui/non
  (D-246) ; panneau du diaporama pour une piste placée plus bas, fondu et réglages des points (D-247).
- Site : scripts de reprise hors dépôt (`reprise1.py`, `reprise2.py` du dossier de travail), relevé à 0.
  HTML produit identique au site envoyé le 16/12, sauf les variables des points et la feuille.
  Comparaison : 90 vues (écarts seulement dans des photos) et 40 interactions identiques.
- Essai de bout en bout `tools/refs-e2e.mjs` (site Blog neuf complété par `--prepare`, données fictives),
  ajouté à la CI avec `revel audit` vide sur le site d'essai.
- **Pièges** : `crate::blocks::collections(ed)` renvoie un signal vide qui se remplit plus tard ; pour une
  lecture immédiate, prendre `textfield::cached_cols()`. Dans le canevas, le script des diaporamas ne
  tourne pas : il n'y a pas de points à mesurer (l'essai en pose un).
- Le site repris demande une version de Revel postérieure à la 1.0.5 (fondu, points, D-243).

## 16/12/2026 : site de l'agence sans classes, passage aux calques corrigé (D-243)

- **Demande** : conversion sans classes du site de l'agence (dépôt privé), reprise avec les nouveaux outils,
  puis comparaison avec le site en ligne à plusieurs largeurs, en français, clair et sombre, avant tout envoi.
- Conversion par le CLI : `revel refine` (couleurs et tailles en variables, classes regroupées),
  `revel flatten`, `revel layers` répété (624 calques, 39 styles de texte). Seul `site.revel.json` change
  (`assets/site.css` importé n'est plus lu).
- **Défauts de Revel trouvés en usage** (capture fixe identique) : état `.is-active` figé sur le filtre
  « Tous », ligne active du sommaire perdue, classe lue par Paramètres › Code renommée. Corrigés dans
  `revel_edit::convert` (D-243) ; 16 modèles du catalogue recompilés (`templates-compile --only`).
- **Comparaison** (outils de travail `cmp.mjs`, `pixdiff.py`, `inter.mjs`, hors dépôt) : origine / converti
  / site en ligne, 9 pages × 1440, 1100, 900, 700, 390 px × clair et sombre (`localStorage rv-theme`),
  mouvement réduit, images forcées et décodées avant capture (sinon faux écarts). Écarts seulement dans
  l'anticrénelage de photos ; interactions identiques (filtres, sommaire, copier le lien, menu, thème,
  survol, diaporama).
- **Pièges** : la vérification de la cascade de `revel layers` ne rejoue que l'état normal ; toujours
  essayer les interactions après une conversion. Les essais de bout en bout de la CI tournent sur des sites
  neufs (`revel new … --template eyecandy`, `editor-e2e.mjs --prepare`), plus sur le cobaye.
- Suite le 17/12 : relevé `revel audit` du site traité (D-244 à D-247), voir l'entrée du 17/12.

## 14/12/2026 (soir) : 1.0.5 — icône du site lisible par Google (D-241), info-bulle `next` cachée avant le script (D-242), build relancé

- Signalé sur portfolio.example : globe à la place de l'icône dans Google. SVG de l'icône non carrés (281,2 × 219,5).
  `revel-render::favicon` écrit `/assets/favicon.svg` (carré, clair et sombre alternés à l'intérieur),
  liens réordonnés (repli d'abord, icône principale en dernier), contrôle avant publication
  `CheckKind::SearchIcon`. Essais : `favicon.rs` (3), `icone_carree_pour_google`, `checks::icone_pour_google`,
  editor-e2e (groupe « search-icon » et son info-bulle).
- Build de la 1.0.5 (run 49317964386) annulé à la demande pour inclure le correctif ; brouillon et
  étiquette v1.0.5 supprimés par l'utilisateur ; étiquette reposée sur le nouveau commit.
- Barre des langages du site MATV refaite par le MCP (libellé « Code », info-bulle par segment, plus de
  focus sur la ligne) : défauts de Revel relevés et corrigés, D-242 (cible `next` cachée avant le script,
  `set_attributes` `null` qui retire l'attribut).
- Site MATV : titres et descriptions SEO FR de l'accueil vides (le champ existe en passant l'éditeur en
  Français) ; ancien site matv.framer.website hors ligne (404).

## 14/12/2026 : 1.0.5 — outil Search, accent de Cleis, panneaux par état, animations (D-236 à D-240)

- **Demandes** : « continue la 1.0.5, ne lance pas de build avant d'être demandé » ; outil de recherche
  (maquettes 1 à 4 validées, 5 écartée) ; tailles des panneaux mémorisées par type/état, animées,
  double-clic animé ; passe globale d'animations ; couleur par défaut de Cleis, accent « Étendue ».
- **Fait** : D-236 (couleurs du site dans le lecteur, Progress / Background ; fichier modifié hors de Revel
  relu avant chaque commande ; `selectattr | neighbor` modifiable ; info-bulle au clavier) ; D-237 (outil
  Search : modèle `revel-model::search`, construction `revel-edit::search`, script `search.js` et index par
  langue `revel-render::search`, panneau `apps/revel-ui/src/search.rs`, MCP `set_search`) ; D-238 (accent
  `#494a6a`, `--accent-line` relevé à 3,6:1) ; D-239 (largeurs par état `Layout::widths`, fenêtres par
  panneau, volet du CMS par état, animées) ; D-240 (`styles/motion.css`, `motion.js`).
- **Essais** : `tools/search-e2e.mjs` (46), `tools/motion-e2e.mjs` (17), ajoutés à `run-e2e.sh` (site
  « docs » neuf, pont avec MCP sur 8177/8178).
- **Reste** : transitions de survol anciennes à retirer (charte 10.2) ; filtre d'une liste Précédent / Suivant
  à choisir dans le panneau (maquette) ; index de recherche découpé pour les très grands sites.

## 13/12/2026 (soir) : 1.0.5 — lecteur absent des sites construits sous Windows (D-235)

- Signalé sur le site MATV publié avec Revel 1.0.4 (Windows) : commandes du navigateur au lieu du lecteur
  Minimal. Cause : fins de ligne `\r\n` de l'extraction Windows de la CI, marque `/*@player*/` non
  trouvée, `revel-actions.js` sans le lecteur. Corrigé (remplacement indépendant de la fin de ligne,
  `.gitattributes` `eol=lf`, essai `lecteur_dans_le_script`).
- Site MATV (portfolio de l'utilisateur, hors dépôt) : collection `manuals` à part, vidéos des projets en
  boucle sans le son, allure Minimal, avancement au vert du site (`accent:var(--available)`).
- Relevé pour la suite : couleurs du site refusées par les couleurs du lecteur (le panneau n'écrit qu'un
  code ; choisir une couleur du site ne fait rien) ; « Bar » à nommer « Background » ; fichier du site
  modifié hors de Revel pendant l'édition écrasé par la modification suivante (pas de contrôle de date à
  l'application) ; listes `selectattr | neighbor` non modifiables ; outil de recherche (maquette d'abord).

## 13/12/2026 (fin) : 1.0.4 — édition du texte par lettre, balayage, import par calque (D-232 à D-234)

- **Demandes** : erreurs de valeurs reliées passées au travers des essais (« sur le reste des outils »), import
  qui n'utilise pas les outils de Revel (site Framer `able-kangaroo-355317`), import construit en styles
  par calque sans les classes ; champ d'édition du texte refait (canevas et panneau Styles), mise en forme
  par lettre (gras, italique, taille, police…) ; instructions du MCP à jour avec chaque outil.
- **Fait** : D-232 (import par calque : `revel_core::rebuild_imported` après chaque import, styles de texte
  nommés par rôle, rien si le rendu changerait) ; D-234 (essai `tools/sweep-e2e.mjs`, valeurs reliées en
  clair partout, sélection des vidéos et cadres dans le canevas, vidéos de Framer, `docs/JUMELLES.md`) ;
  D-233 (barre de mise en forme de l'interface au-dessus des lettres, `styles/textbar.rs` ; panneau Styles
  en portée « Sélection » ; champ Texte refait, `textfield.rs` ; parties rangées en `span`/`strong`/`em` à
  classe propre par `revel_edit::inline::set_inline_at` / `set_text_pieces` ; pas de calque pour elles ;
  `set_text` du MCP avec `parts`).
- **Aperçu** : « Recharger » réparé (le cadre était réutilisé sans recharger ; la page de l'aperçu se
  recharge maintenant à la demande de l'interface).
- **Essais** : `tools/text-e2e.mjs` (site Blog neuf, pont à part, deux thèmes, 32 vérifications) ;
  `editor-e2e.mjs` clique le gras dans la barre de l'interface (`.text-bar [data-format=bold]`) et vérifie
  « Recharger » de l'aperçu. Script local : la section de `run-e2e.sh` doit se placer dans
  `/tmp/e2e/run` avant de créer ses sites (sinon ils naissent dans le dépôt).
- **Reste** : image d'attente des vidéos de Framer, variantes de Framer vers les états de calque, allure du
  lecteur d'une vidéo agrandie dans la visionneuse (D-234) ; mise en forme des lettres d'un texte dans une
  autre langue (textes traduits un par un, sans parties).

## 13/12/2026 (suite) : 1.0.4 — vidéo de la page (D-231)

- **Demande** : vidéo d'un projet MATV reliée au CMS : `{{ video }}` encore visible, pas d'allure du lecteur
  (fonction « Video »). Allure réglée dans chaque vidéo (choix de l'utilisateur).
- **Fait** : D-231 (adresse en clair et un seul champ, allure sur `<video controls>`, lecteur partagé
  `player.js` entre le site et le canevas).
- **Essais** : `canvas-e2e.mjs` ajouté au `run-e2e.sh` du bloc-notes de session (il n'était lancé que par la CI).

## 13/12/2026 : 1.0.3 terminée (D-225 à D-230)

- **Consigne** : les cinq derniers points faits en autonomie, CI lancée seulement à la fin, puis
  construction de la 1.0.3 (brouillon publié par l'utilisateur).
- **Fait** : D-225 (canevas, visionneuse, langue, synchronisation, calques, panneaux) ; D-226 (« Do not
  optimize », images écrites optimisées) ; D-227 (sélection multiple et suppression dans Médias) ; D-228
  (fichiers de plus de 100 Mo à l'envoi, message de GitHub) ; D-229 (valeurs reliées en clair, écrites là
  où elles sont rangées) ; D-230 (allure du lecteur vidéo).
- **Essais** : `tools/values-e2e.mjs` ajouté (site Blog neuf, pont à part) ; `run-e2e.sh` du bloc-notes de
  session à compléter de la même façon ; `tools/fixtures/essai.webm` sert au lecteur (`runtime-e2e.mjs`).
- **Site de l'utilisateur** : publication de MATV bloquée par `film.mp4` (228 Mo) dans 4 versions locales ;
  commandes données le 13/12 (`git reset --soft origin/main` puis une version) ; la 1.0.3 le fait seule.
- **Pièges** : mémoire (6 Go par commande) : `trunk build` avec `CARGO_INCREMENTAL=0
  CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_STRIP=true CARGO_PROFILE_DEV_OPT_LEVEL=1`, seul ; disque : retirer
  `target/debug/incremental`, `target/debug/examples`, `apps/revel-ui/target/wasm32-unknown-unknown/debug/incremental`.
  Copier une feuille modifiée dans `dist` casse l'empreinte SRI (`index.html`) : reconstruire.

## 12/12/2026 (fin) : version 1.0.3 — liens dans une colonne qui défile, visionneuse

- **Contexte** : travail sur le site MATV (manuels de Revel et de Cleis, boutons « Back » et « retour en
  haut » collés dans chaque colonne). Deux défauts de Revel trouvés en l'essayant.
- **Défilement doux** (`crates/revel-render/src/scroll.rs`, script `SMOOTH`) : un lien vers une section
  placée dans une colonne à défilement propre ne faisait rien sous Windows et Linux (le script visait
  toujours la page et annulait le saut du navigateur). Il fait maintenant glisser la colonne qui contient la
  cible ; un lien vers la colonne elle-même la remet en haut. Sur Mac (script laissé au navigateur) le saut
  natif marchait déjà.
- **Visionneuse** (`actions.js`, D-222) : une image déjà chargée plus large que la fenêtre s'ouvrait plus
  grande que l'écran (colonne implicite de la grille `.rv-zm` à la largeur propre de l'image) :
  `grid-template-columns: minmax(0, 1fr)` et `min-width: 0` sur la scène.
- **Essais** : `tools/runtime-e2e.mjs` (37 essais) : deux colonnes avec liens vers leur haut, vers une
  section, vers la colonne ; image de 3000 px agrandie. Les deux échouent sans la correction.
- **Aide intégrée** : liste des hébergeurs de Publier (Netlify n'est pas un préréglage) : OVHcloud, o2switch,
  Infomaniak, Hostinger, IONOS, tout SFTP, GitHub Pages.
- **Simulateur** : version 1.0.3 (`app_info` était resté à 0.7.8), mises à jour proposées 1.0.4.
- **Pièges** : disque plein (2 Go libres) → `cargo test` échoue sur des essais de `revel-core` qui écrivent
  (catalogue, site de démonstration, synchronisation, import) sans message clair ; vérifier `df -h /` et
  retirer `target/debug/incremental` (5,7 Go) avant de chercher plus loin. `run-e2e.sh` arrête tous les
  `revel` (ponts de captures compris). Section 5 (livrer une version) : `README.md` ne porte plus de numéro
  de version (retiré de la liste).

## 12/12/2026 (suite) : fichiers d'une version allégés, SHA256SUMS.txt (D-224)

- **Demande** : moins de fichiers dans les versions ; signatures regroupées (« un seul SHA256SUMS.txt ») ;
  garder .exe, AppImage, deux .dmg ; retirer .msi, .deb, .rpm (contrepartie acceptée, voir D-224).
- **Fait** : `bundle.targets` sans msi/deb/rpm ; `release.yml` (`uploadUpdaterSignatures: false`,
  `updaterJsonPreferNsis: true`, appel de `assets.yml`) ; `assets.yml` (retire .sig/.msi/.deb/.rpm, réécrit
  latest.json, ajoute SHA256SUMS.txt ; lançable à la main : `gh api -X POST
  repos/matv-studio/Revel/actions/workflows/assets.yml/dispatches -f ref=main -f 'inputs[version]=vX.Y.Z'`) ;
  README, politique de signature.
- **Piège** : la session ne peut ni supprimer ni ajouter un fichier de version (HTTP 403 du proxy) : passer
  par un flux GitHub (`assets.yml`, `notes.yml`).
- **`canvas-check`** (vu sur le site MATV) : les repères `data-rv-image` (D-223) et `data-revel-widget`
  (accordéon) n'étaient pas retirés avant la comparaison, d'où de faux écarts ; retirés dans
  `strip_editor_marks` (aperçu compris, où le site publié ne les a pas non plus) ; essai
  `canevas_d_une_image_optimisee_identique`. Reste sur MATV : la page `/qdfwvvs/` (image vide montrée en
  vignette d'attente dans l'éditeur seulement).

## 12/12/2026 : images optimisées au niveau des autres images, essai de parité, version 1.0.2 (D-223)

- **Demandes** : « Revel 1.0.1 pourquoi n'ais je pas les options "on clic" ? » (image de MATV), puis
  « assure toi que ce genre de problème ne se reproduise pas avec d'autres outils ».
- **Cause** : les images optimisées (`{% image %}` : Insertion › Image, sites importés) n'avaient pas
  d'attributs ; chaque outil lisait ceux des éléments par son propre `match`.
- **Fait** : `ImageNode.attrs` + accès commun `Node::attrs()/attrs_mut()/attr()` ; commandes d'attributs,
  rendu (attributs sur le `<img>`), canevas (`data-rv-image`, `rvMedia`), gabarits (8ᵉ argument JSON),
  parcours d'expressions et de classes ; interface : Au clic, animations, glisser, actions, cadrage,
  Paramètres avancés, vignette Image commune, liaison de la source pour les deux sortes ; MCP.
- **Garde-fou** : `tools/parity-e2e.mjs` (sans les classes, mode par défaut : site `par`, pont 8197 ;
  avec : `PARITY_CLASSES=1`, site `parc`, pont 8198 ; dans `run-e2e.sh` et la CI) ; essai exhaustif du
  modèle (`attrs_tests`) ; règle dans CLAUDE.md.
- **Essais** : `d222-e2e.mjs` (images optimisées : au clic, visionneuse), image d'essai fictive
  `tools/fixtures/essai.jpg`.
- **Pièges** :
  - une image `{% image %}` dont la source est une adresse en ligne ne produit rien dans le site (seuls
    les fichiers du site sont optimisés) : les essais importent un fichier ;
  - les relevés des essais qui ne gardent que les nœuds à `attrs` ratent les images optimisées
    (`findNode` corrigé) ;
  - un script qui découpe du Rust par accolades se trompe sur `"{{"` dans une chaîne ;
  - `audit-c` « ressort » lisait la rangée Durée avant que l'interface se redessine : l'essai attend
    maintenant qu'elle disparaisse (échec intermittent depuis D-222).

## 11/12/2026 (fin) : vignette reprise, vidéos dans Médias, média au clic, version 1.0.1 (D-222)

- **Demande** : maquettes validées (vidéos, au clic) sauf la capture, qui reste dans l'accueil (« c'est juste
  la logique à implémenter ») ; puis la 1.0.1 en brouillon.
- **Fait** : vignette jamais choisie = page d'accueil, reprise après publication et synchronisation ;
  miniatures, lecture sur place et lecteur des vidéos ; format lu dans le fichier (`mediaprobe.rs`) ; section
  « Au clic » (Agrandir, Ouvrir le fichier, Lien) et visionneuse du site (`actions.js`) ; aide (fr, en) ;
  charte (§ 6, § 10.5, § 16 ; canevas : planches « Ajouts D-221, D-222 ») ; version 1.0.1, notes
  `docs/notes/v1.0.1.md`.
- **Essais** : `tools/d222-e2e.mjs` (vidéo fictive `tools/fixtures/essai.webm`), ajouté à
  `/home/claude/work/run-e2e.sh` (site `ec22`, pont 8196).
- **Méthodes** : `/home/claude/work/v101/zoomtest.mjs` (visionneuse sur une page statique, script du site
  débarrassé de ses commentaires comme `strip`), `video.mjs` (vignettes et lecteur) ; maquettes
  `tools/maquettes/lot-d221.mjs`.
- **Pièges** :
  - Chromium de Playwright lit le H.264 ici (`canPlayType` : « probably ») ;
  - `muted` posé en attribut sur une vidéo créée par le script ne coupe pas le son : `prop:muted` ;
  - une liste à clé (`For`) ne redessine pas une ligne dont un champ hors de la clé change (marque du calque) ;
  - le pont de développement ne répondait pas aux demandes de morceaux : déplacement impossible dans une
    vidéo (corrigé, `Range`) ;
  - un nœud sans attributs n'a pas de clé `attrs` dans le document (essais).

## 11/12/2026 (suite) : site MATV perdu à la publication, corrections de la 1.0.1 (D-221)

- **Demande** : compte GitHub et hébergement perdus depuis la 1.0, publication « réussie » sans déploiement,
  site disparu de l'accueil ; puis la liste de la 1.0.1 (onglets séparés par défaut, menus sous l'interface,
  vignettes sans images, sous-dossier, états dans le canevas, réglages de page qui suivent la colonne).
- **Fait** : sources de MATV remises (`53c19cf`), site généré dans `docs/` (`e7d1ce1`) ; Revel publie dans
  `docs/` quand la branche porte les sources ; accueil et état de Revel ne perdent plus un site ; jeton GitHub
  renouvelé un à la fois ; corrections d'interface et de vignettes (détail dans D-221).
- **À faire par l'utilisateur** : Settings › Pages du dépôt `Portfolio-matv` sur `main` et `/docs`, domaine
  `portfolio.example` ; réimporter le site (Import › Dépôt Git) ou le rouvrir après synchronisation.
- **Méthodes** (`/home/claude/work/v101/`) : `compstate.mjs` (état dans le canevas d'un composant, survol de
  l'ancêtre), `ui.mjs` (menu Aperçu par `elementFromPoint`, sous-dossiers, volet des réglages de page et
  poignée de largeur), `shot.mjs` (vignette prise comme l'accueil : cadre caché 1280×800, message `shot`),
  `shot2.mjs` (même capture avec une option de modern-screenshot changée, sans reconstruire la CLI).
- **Pièges** :
  - un pont `canvas-serve` lancé avant une reconstruction sert l'ancien `canvas.js` (inclus à la
    compilation) : le relancer, sinon le nouveau lancement échoue sur le port occupé sans rien dire ;
  - disque presque plein après plusieurs constructions : retirer `target/debug/incremental` et
    `apps/revel-ui/target/release` ;
  - une construction `trunk` lancée en même temps qu'une autre construction est tuée (mémoire, `SIGKILL`).

## 11/12/2026 : accordéon des outils de MATV, volets ouverts par la sélection, glissement (D-220)

- **Demande** : refaire l'accordéon des outils de MATV avec les outils actuels (éléments modifiables hors
  d'un composant, états ouvert et fermé visibles dans l'éditeur) ; animations d'ouverture, de fermeture et de
  survol ; tout envoyer sur GitHub au fur et à mesure.
- **Revel** : `canvas.js` (`openAround`, `toggleNow`, `reveal` qui fait défiler les zones de la page qui
  défilent seules) ; `toolcss` (`accordion-group` : `::details-content` en grille `0fr → 1fr`) ; essai
  ajouté dans `tools/editor-e2e.mjs` (volet choisi ouvert puis refermé, glissement présent) ; aide et notes.
- **MATV** : `de69381` sur `matv-studio/Portfolio-matv` (détail dans D-220).
- **Méthodes** :
  - `/home/claude/work/acc/` : `shot.mjs` (section Outils fermée, survolée, ouverte), `frames.mjs` (mouvement
    ralenti par `Animation.setPlaybackRate` du protocole de Chrome, images à intervalles), `editor.mjs`
    (essais de l'éditeur sur une copie de MATV, pont sur 8191), `dbg.mjs` ;
  - forme exacte d'un outil : test Rust temporaire qui imprime `Preset::<outil>.node()` en JSON (retiré ensuite).
- **Pièges** :
  - dans un outil fermé, une image posée directement dans une partie n'a pas de ligne dans les calques : la
    mettre dans un calque ordinaire (ici `toolset-label`) ;
  - le panneau ne règle pas `visibility` (relevé par `revel audit`) ;
  - le canevas ne bascule pas un `details` au clic (clic intercepté).

## 10/12/2026 (suite) : essais de l'éditeur sur Eyecandy, défauts corrigés (D-219)

- **Demande** : point 4, porter `tools/editor-e2e.mjs` sur Eyecandy (le site d'essai importé n'existe
  plus), régler les problèmes trouvés, puis construire la 1.0.
- **Résultat** : 415 vérifications réussies sur un site Eyecandy neuf, 4 « sans objet » (fonctions des
  sites importés : champ HTML, blocs, tri par date et références du schéma, réglages lisibles des fichiers
  `_data`). Étape ajoutée à la CI et à `/home/claude/work/run-e2e.sh`.
- **Défauts corrigés** (détail dans D-219) : barre de l'aperçu cachée par la barre de l'éditeur
  (`shell.css`, couche 46) ; 59 libellés tronqués dans treize langues (`ftl.py` +
  `/home/claude/work/i18n/d219-short.json`) ; message du motif d'un champ (`CmsField.pattern_message`,
  `cmsfields::problem`) ; données du document traduisibles (`locale::document_data_texts`,
  `DataText.doc`/`key()`/`done()`, `translate_site` sur `site.data`, `Project::locale_data_texts`,
  `locales.rs`, `autotr` par `Unit::Text`) ; `panels-e2e.mjs` mis au bouton « Import » de D-218.
- **Méthodes** :
  - `bash /home/claude/work/run-editor.sh` : site Eyecandy neuf (`/tmp/e2e/editor/cobaye`), `--prepare`,
    pont 8162 et assistants 8163, puis comparaison avec la copie d'avant (les seules différences sont l'ordre
    des clés réécrites) ; environ 7 minutes ;
  - `/home/claude/work/trunc.mjs UI PONT [propositions.json]` : libellés tronqués du panneau Styles dans les
    quinze langues, place et largeur de chaque proposition à la police de l'élément ;
  - un essai sans objet sur le site se déclare par `skip(nom, raison)` (compté à part).
- **Version 1.0.0** préparée (versions, README, `docs/notes/v1.0.0.md`) ; brouillon d'une version stable
  plus marqué préversion (`release.yml`), sinon la mise à jour (`releases/latest`) ne l'aurait pas vu.
- **Revel 1.0.0** : CI verte sur `c835d2e` (essai 48553132713, tous systèmes), étiquette `v1.0.0` posée
  par `tag.yml` (un premier lancement a reçu une erreur 500 de l'API, le second est passé), installateurs
  construits par `release.yml` (essai 48557892787) : brouillon « Revel v1.0.0 », 17 fichiers (Windows
  setup et MSI, macOS Intel et Apple Silicon, deb, rpm, AppImage, signatures, `latest.json`), non marqué
  préversion. **À publier par l'utilisateur** dans GitHub › Releases.
- **CI de la 1.0** (D-219, fin) : Geist cyrillique livré, 30 libellés raccourcis avec une marge
  (`/home/claude/work/slack.mjs UI PONT [seuil]` : place maximale de chaque libellé moins largeur du
  texte, dans les quinze langues), horloge d'un bloc gardée telle quelle, trunk sans bash sur Windows.
- **Pièges** :
  - un libellé qui tient à un pixel près en local peut être tronqué dans la CI : viser 4 à 5 px de marge ;
  - le canevas a la hauteur de la fenêtre : un texte sous la ligne de flottaison n'est pas trouvé par
    `slotPoint` tant qu'il n'est pas amené dans le cadre ;
  - la sélection d'un texte en capitales (`text-transform`) se lit en capitales (`Selection.toString()`) ;
  - `.pages.yml` d'Eyecandy écrit les champs simples en une ligne (`- { name: … }`) : choisir un champ écrit
    en bloc pour les essais qui lisent ses lignes ;
  - une barre de mise en forme collée au bord gauche du canevas n'est plus centrée sur le mot.

## 10/12/2026 : MATV relu, icônes traduites, Previous / Next, import des collections, détails mineurs (D-218)

- **Demande** : relire le portfolio MATV ; traduire les noms des icônes ; contenu voisin « nomenclature de
  Framer » ; import des collections du CMS et de leurs pages ; détails mineurs ; puis porter
  `tools/editor-e2e.mjs` sur un site Eyecandy (point 4) et construire la 1.0. Maquettes D-218
  (`docs/maquettes/2026-12-10/`) validées le 10/12.
- **Code** (détail dans D-218) :
  - commits `69d0361` (relecture MATV : repère, aperçu `aria-label`, `span` vide) et `204cd01` (noms des
    icônes : `names::icon_label`, `icon_matches`, 95 clés `icon-*`) ;
  - rendu : filtre `neighbor` (`eval.rs`) ; nom ajouté aux filtres connus de l'import Eleventy ;
  - édition : `collection::Neighbor` (`Query.neighbor`), `make::Preset::PrevNext` et `make::prev_next`,
    commande `SetCollectionDef`, `merge.rs` (collections, gabarits, renommages), `cssnum.rs` (longueur CSS en
    pixels) ;
  - protocole : `ImportList.collections`, `ImportItem.entries`, `ImportChoice.collections`,
    `ImportPlan.{collections, entries, layouts}`, `known_icon_license` ;
  - cœur : `transfer.rs` (`cms_items`, `taken_folders`, `rewrite_urls`, contenus copiés avant la
    collection) ; `icons.rs` (licence connue) ; `canvas.js` (règle qui l'emporte, `--rv-win`) ;
  - interface : `transfer.rs` (sections, collection lue cochée d'office), `blocks.rs`
    (`prev_next_settings`), `insert.rs`, `layers.rs`, `names.rs`, `textstyles.rs` (poignée, tailles
    calculées), `styles/ctx.rs` (`beaten`), `styles/controls.rs` (alerte) ; MCP : `collections` de
    `import_into_site`, `prev_next` ;
  - Eyecandy : bloc « Next piece » refait avec l'outil (titre de l'œuvre suivante, en boucle).
- **Méthodes** :
  - `ftl.py` accepte un pluriel (`{"one": …, "few": …, "other": …}`) ;
  - `templates-compile` renouvelle les identifiants de tous les modèles : ne garder que le modèle modifié
    (`git checkout` des autres) ;
  - essais `tools/d218-e2e.mjs` (Eyecandy en anglais + un second site Eyecandy comme source d'import ;
    `REVEL_SITE_DIR` : dossier du site ouvert) ajoutés à `run-e2e.sh`.
- **Pièges** :
  - Insert : un clic n'ajoute rien, c'est le double-clic (comme Webflow) ;
  - un gabarit identique des deux côtés mais qui lit une collection renommée doit être apporté à part :
    références renommées avant de comparer ;
  - le champ `.sel-chip.is-on` donne la classe réglée ; l'élément cliqué peut être un enfant.
- **Vérifié** : fmt, clippy (espace de travail, interface en wasm32) ; tests Rust 535+, interface 45 ;
  e2e modèles 26/26, panneaux 46/46, audit 22/22, audit-b 16/16, audit-c 12/12, audit-d 19/19, D-217 24/24,
  D-218 27/27 (sombre et clair), scripts 31/31, animations 17/17 ; Eyecandy `revel audit` 0.
- **Charte** : `charte-design-apps.md` (§ 3, § 6 : « Valeur battue », « Valeur calculée », « Liste à cocher
  en sections », § 14) dans les documents du projet et dans `_memoire` ; canevas : planches « Ajouts D-217,
  D-218 » (sombre, clair) sur la page Composants.
- **Suite** : point 4, `tools/editor-e2e.mjs` sur un site Eyecandy ; puis version 1.0.0.

## 09/12/2026 (suite) : maquettes D-216 réalisées, Eyecandy refait (D-217)

- **Demandes** : maquettes validées (« tu peux lancer le code », puis `open-11` et `copy-12`) ; dans le SEO,
  l'aperçu Google et l'édition du titre, de la description, de l'image, de l'icône.
- **Code** (détail dans D-217) :
  - modèle : `tool_of`, `SEPARATOR_PART`, `Component.label_from`, `LABEL_ATTR` ;
  - rendu : séparateur répété (`eval.rs`), horloge `yearonly`/`tz`/`lang` (`clock.rs`), `actions.js`
    (zone de glisser, défilement de côté `hs*`, texte et icône à l'ouverture, texte copié), `toolcss.rs` ;
  - édition : `make.rs` (Preset `HScroll`, `DragZone`, `Separator`, `set_separator`, `ticker_items_class`,
    `use_label`), commande `SetComponentLabel` ;
  - cœur : `CoreError::NoTrash`, `Core::delete_site_forever` ; commande Tauri `delete_site_forever`
    (simulateur : `notrash=1`) ;
  - interface : `seoview.rs` (nouveau), `livetools.rs` (horloge, défilement de côté, zone), `interactions.rs`
    (Ticker, Drag, aspect à l'ouverture), `items.rs`, `layers.rs`, `names.rs`, `components.rs`, `dialog.rs`
    (`with_extra`, `with_help`), `home.rs` (`no_trash`), `settings.rs` + `dock.rs`
    (`set_individual_assets`, `Dock::title`) ;
  - Eyecandy : `templates/eyecandy` (composants `stat`, `showing`, `tile`), `catalog/eyecandy`.
- **Cause trouvée** de « rien ne se passe » à la suppression : panique de lecture d'un `StoredValue` créé
  sous le menu contextuel, détruit avant la confirmation.
- **Méthodes** :
  - interface : `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_DEV_STRIP=true
    CARGO_PROFILE_DEV_OPT_LEVEL=1 trunk build` seul (sinon rustc ou wasm-bindgen tué : 245 Mo de wasm) ;
  - disque presque plein (1,3 Go) : `target/debug/incremental` et
    `apps/revel-ui/target/wasm32-unknown-unknown/debug/incremental` supprimés (inutiles avec
    `CARGO_INCREMENTAL=0`) ;
  - site d'essai en anglais : `revel new ec --lang en --template eyecandy` ;
  - serveur SFTP d'essai relancé : utilisateur `revelsftp`, `/home/revelsftp/www`, configuration dans le
    dossier de travail (`sshd -f …/sshd_config`, port 2222).
- **Pièges** :
  - une surimpression au centre passe au-dessus de tout (couche des popovers) : un bouton de la barre qui
    change de texte à l'ouverture ne se voit qu'avec « Next to it » ;
  - un clic de Playwright au coin (4, 4) d'un élément arrondi touche son parent ;
  - le pont change le document avant que l'interface ne se redessine : attendre l'état affiché.
- **Vérifié** :
  - fmt ; clippy (espace de travail et interface en wasm32) ;
  - tests Rust 524, tests de l'interface 45 ;
  - e2e : modèles 26/26, panneaux 46/46, audit 22/22, audit-b 16/16, audit-c 12/12, audit-d 19/19,
    D-217 24/24 (sombre et clair), scripts 31/31, animations 17/17 ;
  - Eyecandy : `revel audit` 0, captures ordinateur et téléphone, clair et sombre.
- **CI** : `989b844` (flux 48398450995, tâche Windows relancée après un échec d'installation du
  runner, puis verte) et `3fe40ef` (flux 48414201774) entièrement réussis, macOS compris.
- **Suite possible** : noms des icônes intégrées traduits ; `editor-e2e.mjs` sur un site d'après un modèle.

## 09/12/2026 : portfolio MATV, suppression d'un site, maquettes des outils d'Eyecandy et du référencement (D-216)

- **Demandes** :
  - portfolio MATV passé aux styles par calque, avec ses défauts corrigés ;
  - outils d'Eyecandy en un seul menu ;
  - suppression d'un site qui ne fait rien ;
  - image de partage ;
  - aperçu Google et édition du référencement ;
  - repère des composants ;
  - onglets Components, Media, Styles séparés dans les réglages.
- **Portfolio** (`matv-studio/portfolio-matv`, nouvelle adresse `Portfolio-matv`) :
  - `c47716e` : `revel layers`, puis corrections par `pf-fix.py` dans le dossier de travail :
    - monogramme et « + » en icônes (couleur du texte, visibles en clair) ;
    - logos Framer, Unreal et Magnific adaptés au thème ;
    - fautes, dont les traductions françaises, qui suivent ;
    - écart de 16 px dans les cartes mobiles ;
    - © 2026.
  - `3251981` : icônes du site et image de partage.
  - Vérifié : `revel audit` 0 ; styles calculés avant et après (écarts limités aux corrections) ; captures
    en clair, en sombre, sur mobile et en FR.
- **Revel** :
  - `delete_site` asynchrone, `canvas_release`, `folder_free` (Windows), erreur `error-trash-in-use` ;
  - titre partagé sans doublon (`revel-render`, `head.rs`) ;
  - maquettes `docs/maquettes/2026-12-09` (`lot-d216.mjs`).
- **Méthodes** :
  - ponts sur Eyecandy créé par `revel new --template eyecandy` (port 8190), et non sur `catalog/` brut, qui
    garde les deux langues `[[fr||en]]` ;
  - portfolio copié dans `/tmp/pfc` (port 8191) ;
  - compilation croisée Windows : `rustup target add x86_64-pc-windows-gnu`, paquet
    `gcc-mingw-w64-x86-64` (`ring`), `cargo check --target x86_64-pc-windows-gnu -p revel-core --tests`,
    puis supprimer `target/x86_64-pc-windows-gnu`.
- **Pièges** :
  - une commande Tauri sans `async` tourne sur le fil de la fenêtre ;
  - le crate `trash` ne signale pas un fichier ouvert sous Windows ;
  - e2e panneaux : le dossier `modele-essai` (pages à importer) doit exister dans le dossier où tourne
    l'essai.
- **Vérifié** :
  - fmt ;
  - clippy (espace de travail et interface en wasm32) ;
  - tests Rust (43 ensembles) ;
  - e2e : modèles 26/26, panneaux 46/46, audit 22/22, audit-b 16/16, audit-c 12/12, audit-d 19/19,
    scripts 31/31, animations.

## 01/12/2026 : modèles par calque (D-214), Eyecandy Demo (D-215), version 0.9.0

- **Demandes** : modèles écrits sans classes par défaut, reconstruits ; site matv mis à jour (poussé sur
  `main` de `matv-studio/portfolio-matv`, comparatifs verts) ; nouveau modèle « Eyecandy Demo », vitrine de
  Revel « qui fasse trembler les Awwwards », préinstallé à la première installation ; puis notes de version,
  README en anglais refait, brouillon de la version.
- **Code** : `catalog/` (modèles compilés, `revel templates-compile`), `revel layers` ;
  `templates/eyecandy/` (sources), `docs/templates/eyecandy/` (33 rendus WebP) ; `animations.js`
  (`custom()` : `x`/`y` en `%`), `interactions.rs` (`set_end`, `unit_of`, info-bulle `scroll-move-help`) ;
  `Core::demo_install` (`state.demo_done`, `DEMO_TEMPLATE`, `DEMO_NAME`, `REVEL_NO_DEMO`), commande Tauri
  `demo_install`, appel au lancement dans `main.rs`, pont (`null`), simulateur (`demo=1`).
- **Rendus** : scripts dans le dossier de travail (`eye/art.js` : three.js 0.170 dans Chromium, SwiftShader
  `--enable-unsafe-swiftshader --use-angle=swiftshader` ; `render.mjs nom:variante:l:h[:1 détouré]`).
- **Vérification du modèle** : `ec-build.sh [fr]` (compile, crée, construit), `ec-shots.mjs`,
  `ec-states.mjs` (menu, fenêtre, œuvres filtrées, pages d'œuvre), images servies en local par
  interception des adresses `raw.githubusercontent.com` (les rendus n'existent en ligne qu'après l'envoi).
  `revel audit` : 0.
- **Pièges** (détail dans D-215) : couleur écrite égale à une couleur du thème clair remplacée par sa
  variable à la compilation ; règle non colorée du bloc sombre perdue ; variable non couleur/taille
  remplacée par sa valeur ; classes de `_kit/base.css` (`.contact`, `.link-arrow`) ; `mix-blend-mode`
  sans effet dans un parent animé (groupe isolé) ; Unsplash derrière une vérification anti-robot.
- **Vérifié** (01/12) : fmt, clippy (espace de travail et interface en wasm32), 520 tests Rust, essais de
  l'interface (43), e2e : modèles 26/26, panneaux 46/46 (dossiers nommés comme la CI : `modele-essai`,
  `import-essai`), audit 22/22, audit-b 16/16, audit-c 12/12, audit-d 19/19 (défilement en % ajouté),
  scripts du site 31/31, animations 17/17 ; `revel audit` du modèle : 0. Envoyé : `74894e6` (`[skip ci]`).
- **README** refait en anglais : animation `docs/readme/eyecandy.webp` (images prises au ralenti par
  `Animation.setPlaybackRate` du protocole de Chrome), captures de l'éditeur par le simulateur relié à un
  pont sur Eyecandy Demo (nom du site remplacé dans le simulateur pour la capture).
- **Livraison** : la CI du 823dc5e a été lancée à la main par l'utilisateur. Le lancement par l'API a été
  refusé une fois dans la session ; demande de l'utilisateur (01/12) : **lancer les flux comme Cleis**
  (procédure dans `CLAUDE.md`). Fait dans la foulée : `tag.yml` vérifie version et `main` puis lance
  `release.yml` sur l'étiquette ; `release.yml` recopie `docs/notes/vX.Y.Z.md` dans le brouillon ;
  nouveau flux `notes.yml` ; notes de la 0.9.0 dans `docs/notes/v0.9.0.md`.
- **Version 0.9.0** : CI entièrement réussie sur 823dc5e (flux 46596063604, lancé par l'utilisateur).
  Étiquette `v0.9.0` sur a5eb7ed par `tag.yml` lancé par l'API depuis la session (flux 46602852776,
  accepté), qui a lancé « Installateurs » (flux 46602897261, toutes plateformes) : brouillon « Revel
  v0.9.0 » (préversion, id 464474957, 17 fichiers, notes de `docs/notes/v0.9.0.md`), **à publier par
  l'utilisateur**.

## 30/11/2026 (suite 3) : audit 1.0, § 6 et § 8 (D-211, D-212) ; nouveaux logos (D-213)

- **Choix de l'utilisateur** : maquettes validées ; « Template code » rangé dans « Advanced » (option a) ;
  variables des gabarits converties à l'import quand c'est possible ; tuile du modèle au hasard gardée ;
  champs Couleur / Lien / Galerie sous une forme que Pages CMS lit (« You decide ») ; logos v11c
  fournis en cours de lot, « partout, dès le prochain build ».
- **Code** : `itemlist.rs` (liste unique : `ItemList`, `link_list`), `items.rs`, `toolparts.rs`,
  `formfields.rs`, `siteinfo.rs`, `readable.rs` ; `curve.rs` (menu Courbe, ressort) ; `interactions.rs`
  (défilement libre `custom_scroll`, zone du glisser, `overlay_settings`) ; `cmsschema.rs`,
  `cmsfields.rs`, `blocks.rs` (Couleur, Lien, Galerie) ; `revel_edit::actions` (`Act::Overlay`,
  `Act::Close`) ; `animations.js` (ressort `linear()`, défilement libre), `actions.js` (surimpressions sur
  l'API popover, zone du glisser), `revel_render::actions::wire` (surimpressions cachées avant le script) ;
  `flatten.rs` (`variable_forms`, `fold_counters`), `eleventy.rs` (`referenced_layouts`) ;
  `tools/app-icons.py` (icônes, installateur, marque de l'interface depuis les deux SVG).
- **Essais** : `tools/runtime-e2e.mjs` (scripts du site, sans serveur : surimpressions, glisser,
  défilement libre, ressort), `tools/audit-c-e2e.mjs` (§ 6), `tools/audit-d-e2e.mjs` (§ 8 : site Vitrine +
  site Blog, dossier du blog en argument pour lire `.pages.yml`).
- **Pièges** : une touche traitée par une liste (Suppr) doit être arrêtée (`stop_propagation`), sinon le
  raccourci de l'éditeur retire aussi l'élément choisi ; dans une liste dont le clic choisit l'élément,
  le premier clic d'un double-clic faisait disparaître la liste (clic simple différé de 260 ms) ; un
  champ retiré après Entrée perd ensuite le focus : lire son état par `try_get_value` ; le `::backdrop`
  d'un popover laisse passer les clics (fond posé par le script) ; trunk et une compilation `--release` de
  la CLI en même temps : processus tué (mémoire) ; `cargo fmt --all` à la racine ne touche pas
  `apps/revel-ui` (hors de l'espace de travail) : lancer `cargo fmt` dans ce dossier aussi.
- **Reste** : rien de l'audit 1.0 ; versions et installateurs à produire par l'utilisateur.

## 30/11/2026 (suite 2) : audit 1.0, lot B — réglages saisis une fois, liens du menu, filtre, plis (D-210)

- **Choix de l'utilisateur** : points 1 et 2 laissés à Claude (nom, description, adresse, langue saisis dans
  Général seulement, repris en lecture seule), 3 « dans les deux » (liens du menu dans Styles et dans
  Paramètres › Navigation), 4 accepté (texte de l'interrupteur retiré, filtre unique).
- **Code** : `revel_edit::siteinfo` (`General`, `linked`, `sync_general`, essais), `sitesettings.rs`
  (Description, report dans un `Batch`), `siteinfo.rs` (`linked_control`, `links_editor` partagé avec le
  groupe du menu de Styles), `site.rs` (interrupteur `seo-site-title`, partie « code » dans Général,
  `doc_session` relue sur `ui.doc_rev`), `blocks.rs` (filtre unique + `filter-op`, pli des onglets, rôle de
  consentement), `cmsschema.rs` (`ADVANCED`, « Advanced »), `styles/sections.rs` (pli `styles-fold-pointer`),
  `tools.rs`, `carousel.rs`, `interactions.rs`, `inspector.rs` (réglages proposés selon le contexte).
- **Essais** : `tools/audit-b-e2e.mjs` (site Vitrine + site Blog : `revel new blogb --template blog`, pont
  à part) ; `tools/audit-e2e.mjs` inchangé.
- **Piège** : chaque partie des paramètres a sa session de document ; sans relecture sur `ui.doc_rev`, une
  partie montre des valeurs périmées après un changement fait dans une autre.
- **Reste** : § 6 et § 8 de l'audit, maquettes d'abord.

## 30/11/2026 (suite) : reste de l'audit 1.0 — Insert, Assets, vocabulaire, plis, image, versions (D-209)

- **Maquettes** `docs/maquettes/2026-11-30/` (`tools/maquettes/audit3.mjs`), validées ; ajout demandé :
  ressources séparées (interrupteur « Individual assets » en bas du menu des panneaux).
- **Code** : `insert.rs` (groupes, `Item::more`, pref `insert.more`), `assets.rs` (panneau Assets, vue
  Styles du site, `media_revealer`), `dock.rs` (`PanelId::SiteStyles`, `Layout::individual_assets`,
  `set_individual`, `available`), `styles/controls.rs` (`Fold`), `inspector.rs` (`image_tile`, entrée
  « Heading » unique, plus de champ d'adresse pour la vidéo), `hovermedia.rs` (groupes repliés),
  `versions.rs` (résumé, « Technical details »), cœur : `vsummary.rs` (`summarize`), `versions_summary`
  (cœur, pont, application Tauri, simulateur), `revel_git::versions::file_at` ; `make.rs`
  (`Preset::CartBadge`), `toolcss.rs` (`cart-badge`) ; `import-check` (texte visible comparé).
- **Langues** : scripts `ftl.py` (clé simple) et `ftl_plural.py` (pluriels CLDR) du bloc-notes de session,
  JSON par lot dans `i18n/`.
- **Essais** : `tools/audit-e2e.mjs` (Insert, pastille, Assets, ressources séparées, plis, image,
  versions) ; `panels-e2e.mjs`, `templates-e2e.mjs`, `editor-e2e.mjs` passent par les vues d'Assets.
- **Reste** : § 5 (nom du site en trois endroits, description et langue, liens du menu, texte de
  l'interrupteur, filtre de liste) : fait dans D-210.

## 30/11/2026 : défauts et pannes P11, P14, P16 (D-208)

- **Barre du haut** : actions jamais sous les vues (colonnes `minmax(0,1fr) auto minmax(max-content,1fr)`),
  place d'Annuler / Rétablir gardée hors des vues qui l'affichent.
- **Hauteurs de ligne au pixel** : règle `:where(*)` dans `base.css` avec le facteur `--lh` ; ne plus
  écrire `line-height: <nombre>` dans les styles de l'interface, écrire `--lh: <nombre>`.
- **Mesure à l'encre** (centrage du texte dans les contrôles) : scripts du bloc-notes de session
  `ink2.mjs` (interface réelle), `ink3.mjs` + `ink-page.html` (page fixe), `ink2.py` (analyse) ; copier
  une feuille modifiée dans `dist` demande de refaire les empreintes SRI de `index.html` (`sri.py`).
- **P11** : classes propres aux éléments des blocs (`ready.rs`) ; **P14** : `framer_clean::Keep`,
  `kept_reads` dans la mise à plat ; comparaison au site en ligne : `p14.mjs` (proxy de Chromium avec
  `bypass: '127.0.0.1'`) ; **P16** : `sendTexts()` après la mise à jour du canevas.
- **Essais** : panels 46/46, templates 24/24, canevas 10/10 sur 2 pages, blocs, P16 5/5.
- **Pièges** : ne pas lancer `cargo test` pendant `trunk build --release` (wasm tué faute de mémoire) ;
  `tools/editor-e2e.mjs` ne tourne pas sans le site cobaye.

## 29/11/2026 : styles par calque (D-207)

- **Audit, styles par calque faits (D-207)**, maquettes validées dans `docs/maquettes/2026-11-29/` :
  états du calque montrés dans le canevas (Interactions › Survol/Appui écrits dans les états,
  `revel_edit::statefx`) ; styles de texte (`revel_edit::textstyles`, Styles › Texte, Settings › Styles ›
  Text styles) ; Settings › Styles (Text styles, Colors, Fonts, Classes ; Sizes retiré) ; thèmes
  (`revel_edit::themes` : luminance et contraste OKLCH sans dérive, thème ajouté
  `:root[data-revel-theme]`, nouveau thème réglable couleur par couleur, « Visitors see ») ; sélecteur de
  thème (bouton, menu, icônes ; script `crates/revel-render/src/theme.js`) ; passage aux styles par calque
  et retour aux classes (`revel_edit::convert`, proposé à l'ouverture d'un site à classes quand les classes
  sont désactivées, fait à la création d'un site d'après un modèle ; `revel new --classes` garde les
  classes) ; blocs posés sans classes partagées (`InsertPreset.per_layer`).
- **Méthode de vérification du passage aux calques** : site publié avant/après comparé dans Chromium
  (styles calculés de chaque élément, 3 largeurs) ; script d'essai : construire avec `revel build`, servir
  les deux dossiers, comparer élément par élément. Vitrine : 1389 éléments × largeurs, aucun écart, aussi
  après le retour aux classes (valeurs exactes).
- **Pièges** : une règle `.a .b` d'un bloc gardée telle quelle garde ses classes sur les éléments ; un
  second bloc les partagerait → les sélecteurs lisibles d'après l'arbre sont recopiés eux aussi, les
  classes d'englobants des règles gardées restent ancrées ; élément de composant ou de page dans un gabarit
  : chaque élément est lu à toutes ses places de rendu (utilisations du composant, contenu passé à son
  emplacement `data-revel-slot`, page à la place du `Slot` ou de `{{ content | safe }}` de son gabarit) ;
  règles à balise (`.faq details`) reportées aussi, sauf si elles peuvent viser un contenu en balisage.
  Bloc posé deux fois : ses classes déjà dans le site renommées avant la conversion, sinon le second
  bloc relit les règles du premier. Les règles ajoutées par un bloc portent leurs identifiants avant le
  calcul (sinon tirés à l'application, différents de la copie). Textes d'un bloc : style du site de même
  rôle repris, sinon la règle de balise du site pour un titre.
- **Essais du dépôt sur un site par calque** (les sites d'essai de la CI sont maintenant créés par
  calque) : `panels-e2e` 46/46, `templates-e2e` 24/24 ; lancer `panels-e2e` depuis le dossier qui contient
  `import-essai` et `modele-essai` (ou `REVEL_IMPORT_FIXTURES` / `REVEL_IMPORT_SITE`).
  `Enter` dans un champ de la fenêtre « New theme » enverrait le formulaire : retenu.
- **Notes de version** (anglais) : `docs/RELEASE-NOTES.md`, section « Unreleased (since v0.8.1) », à
  recopier dans la description du prochain brouillon (le flux `release.yml` écrit un texte fixe).
- **Prochaine étape de l'audit** : passe de vocabulaire ; puis CI Windows et installateur d'essai quand
  l'utilisateur le demande.

## 28/11/2026 (soir) : imports de pages et de composants (D-206), CI Windows seule

- **Audit, imports faits (D-206)** : « Import pages… » (site Revel ou fichiers HTML), « Import component… »
  (site Revel, fichier `.revel-component`, fichiers HTML), « Export component… ». Moteur commun
  `revel_edit::merge` (composants identiques réutilisés, classes en conflit renommées `-2`, variables,
  `@keyframes`/`@font-face`, médias copiés, une étape d'annulation) ; cœur `crates/revel-core/src/transfer.rs`
  (sources lues dans un dossier temporaire, gardées tant qu'elles ne changent pas) ; interface
  `apps/revel-ui/src/transfer.rs` (fenêtre unique, bilan calculé par le cœur) ; outils MCP
  `import_into_site` et `export_components`. Essais : 4 du moteur, `imports_de_pages_et_composants`
  (cœur), 6 de bout en bout dans `tools/panels-e2e.mjs` (fichiers HTML d'essai écrits par `--prepare`).
- **Piège** : l'import HTML (7.1) range le contenu commun de plusieurs pages dans un gabarit ; pour un
  import de pages ce contenu est remis dans chaque page (`unfold_layouts`), sinon il serait perdu.
- **CI à la demande de l'utilisateur (28/11)** : lancement manuel `systemes: windows` (essais Windows
  seulement, sans Linux ni macOS) et `paquet: true` (installateur Windows d'essai en artefact). Les envois
  portent `[skip ci]`, puis la CI est lancée à la main ; les vérifications Linux (format, analyse, essais)
  sont faites dans la session avant l'envoi. Builds de toutes les plateformes, brouillon et étiquette
  seulement après validation de l'installateur d'essai par l'utilisateur.
- **Prochaine étape de l'audit** : styles par calque (§3, §10.1, P4), puis passe de vocabulaire.

## 28/11/2026 : charte du 25/11, bibliothèques d'icônes (D-205), CI sans le site cobaye

- **Charte** : canevas « Charte de design des apps internes » réorganisé en quatre pages (Fondations,
  Composants, Comportements, Structure et mise en situation), sans titres datés ; `docs/DESIGN.md` : état
  « Published » en puce verte et assistant en étapes (`.fp-step`).
- **Audit, bibliothèques d'icônes faites (D-205)** : réglage « Icon libraries », menu « Library » et
  recherche dans Styles, noms puis dessins lus à l'affichage, icône copiée dans le site, outils MCP
  `find_icons` et `set_icon`. Maquettes validées dans `docs/maquettes/2026-11-24/` (aussi celles des imports,
  étape suivante). Essais : `bibliotheque_icones` (cœur), 7 essais de bout en bout dans
  `tools/panels-e2e.mjs` (40/40).
- **Site cobaye abandonné** (`lumen-revel-lab` supprimé, décision de l'utilisateur) : la CI construit un
  site du modèle Portfolio (`revel new … --template portfolio`) pour l'import HTML, le canevas et
  l'application de bureau ; job « Essais de bout en bout (sites d'après un modèle) ». `tools/editor-e2e.mjs`
  (426 essais) dépend encore du cobaye : à porter sur un site d'après un modèle (en suspens).
- **Méthode** : ne pas construire l'interface pendant la construction de `revel` (mémoire : wasm-bindgen
  tué) ; `trunk build --release` (wasm plus petit que la version de débogage, celle de la CI).
- **Prochaine étape de l'audit** : imports de pages et de composant (maquettes `import-1` à `import-3`).

## 23/11/2026 : licence MIT et politique de signature (D-192) ; audit d'interface avant la 1.0

- **Revel est sous licence MIT** depuis ce commit : `LICENSE`, `license = "MIT"` dans les manifestes, README
  (sections « Licence » et « Code signing policy »), `docs/CODE-SIGNING-POLICY.md`, `docs/LICENCES-TIERCES.md`.
  D-08 close. Voie de signature Windows : SignPath Foundation (candidature, réglages et secrets : l'utilisateur).
  Étape SignPath du workflow `release.yml` : à écrire après l'acceptation (identifiants donnés par SignPath).
- Le brouillon 0.8.1 est construit sur `28b4a85`, avant la licence : la première version sous MIT sera la suivante.
- **Audit demandé le 23/11** : parcours complet de l'interface en utilisateur venu de Framer, site d'essai
  employant presque tous les outils, comparaison avec Framer, rapport pour la 1.0 (à modifier, ajuster,
  remplacer, retirer). Aucune modification de Revel pendant l'audit.
- **Audit fait (premier passage)** : rapport `docs/AUDIT-1.0.md`, relevés bruts et captures dans
  `docs/captures/audit-1.0/`. Mené en mode sans classes (demande de l'utilisateur). Deux pannes bloquantes :
  plantage de l'interface après une animation (aperçu différé de 350 ms, `interactions.rs`), composant créé
  depuis une carte de liste sans propriété ni « Contenu ». En attente : les décisions du § 10 du rapport.
  Non couvert : import, panier, Lottie et 3D avec fichiers, versions, publication réelle, assistants IA,
  templates, traduction automatique, application de bureau réelle.
- **Second passage (23/11, soir)** : import HTML, templates, Lottie, 3D, panier, sauvegarde, publication SFTP,
  serveur des assistants, glisser-déposer, mode avec classes : rapport § 11. Historique git contrôlé, aucun
  secret (§ 12) ; coordonnées de l'agence utilisées comme exemples à remplacer si elles sont réelles. Sur le PC,
  les fichiers temporaires vont dans `_obso\<date>\` (demande de l'utilisateur).
- **Troisième passage et décisions (23/11, 17 h 40)** : imports par lien (dont un site Framer) et WordPress,
  assistant IA en session réelle, traduction automatique (paquet « fr »), glisser d'un outil : rapport § 11.
  **D-193** : cap de la 1.0 (styles par calque comme Framer, composant depuis une carte de liste, volet
  d'insertion, première publication, vocabulaire de Framer, ordre des travaux) : rapport § 10.
  **Prochaine étape** : traiter les résultats de l'audit dans l'ordre du § 10.6, en commençant par les pannes
  P1 (plantage après une animation) et P2 (composant depuis une carte de liste) ; maquette avant tout écran.
- **Compléments du § 10 (23/11, 18 h)** : conversion d'un site à classes vers le modèle par calque (principe
  au § 10.1), templates dans un dossier du dépôt lus en ligne avant la prochaine version (**D-194**, § 10.6),
  ordre des travaux validé (§ 10.7). **En attente : la discussion de l'audit avec l'utilisateur, avant tout
  travail de code.**
- **Travaux de l'audit commencés (23/11, 20 h)** : P1 corrigée (`interactions.rs` : l'aperçu différé tolère un
  panneau détruit) et P3 (info-bulles `anim-d-appear-unveil`, `anim-d-hover-follow`, `anim-d-scroll-drops` dans
  les 15 langues) ; 426 essais d'éditeur. Décisions complétées : conversion inverse par regroupement des
  valeurs proches, une seule source par template.
- **Templates sortis du programme (D-194, 23/11, 21 h)** : dossier `templates/` à la racine (index :
  `revel templates-index templates` après tout changement, contrôlé par un essai), lecture en ligne et copie
  gardée (`Core::templates_sync`, `sharing.rs` ; magasin en mémoire `templates/mod.rs`), `build.rs` supprimé.
  Écrans de « Nouveau site » : maquette à valider avant code.
- **24/11, 2 h (D-195)** : composant depuis une carte de liste (variables par champ, « Annuler »), liste des
  variables sur la racine seulement, Nouveau site (onglet Revel, état en ligne / hors connexion), molette sur
  les onglets, Ctrl+molette dans Médias. Maquettes en attente : outil « CMS field », menus du clic droit
  (Pages, Components, Assets). Essais d'interface en anglais. E2e à écrire pour ces nouveautés.
- **24/11, 5 h (D-196)** : bouton de liaison à côté des champs, variables nommées d'après le calque, types
  nombre / choix / icône ; « Content » d'une utilisation seulement si elle lit le CMS ; outil « CMS field » hors
  d'une liste (menus Collections et Field, contenu lu) ; menus du clic droit de Pages, Components, Assets ;
  `tools/panels-e2e.mjs` (23 essais, en anglais) et son étape de CI. Restent : « Import pages… », « Import
  component… » (source à définir), voir « En suspens » de D-196.
- **24/11, 11 h (D-197)** : « CMS field » sans champ « Text » ; Collection list avec le menu « Collections » à
  coches et l'état sans collection ; langue d'un nouveau site = langue de l'application. Maquettes en attente
  de validation : bibliothèques d'icônes (réglage + menu « Library »), imports de pages et de composant.
- **24/11, 14 h 30 (D-198)** : ordre de la suite fixé (pannes mineures, outils, icônes, imports, styles par
  calque, vocabulaire, puis refonte des templates et des sites Lumen et MATV) ; pannes P6, P7, P8, P9, P10,
  P12, P13, P15 corrigées. Restent P4, P5 (décision), P11, P14.
- **24/11, 17 h (D-199)** : logique des outils, premier envoi — liens de la barre de navigation (destination,
  ajout vers une page, une adresse ou une nouvelle page, renommage), champs de formulaire (liste, neuf sortes,
  obligatoire, valeurs d'une liste déroulante), section posée après la section sélectionnée. Second envoi à
  faire : après l'envoi et destinataire par formulaire, filtres de liste, assistant de publication, M3, M9,
  M10, M12, M13.
- **25/11, 17 h (D-204)** : M3 (outil posé entre les sections : dans une section faite comme ses voisines,
  outil sélectionné), M9 (titre du site vide écrit dans la page), M10 (texte du contenu parmi les champs,
  un seul éditeur pour un champ `body`), M12 (double-clic à côté des lettres ; double-clic des panneaux
  laissé tel quel), M13 (zones vides ; image posée à la place d'une image vide). Essais : éditeur 426,
  modèles 26, animations 17, panneaux 33.
- **25/11, 15 h (D-203)** : première publication gratuite sur GitHub Pages (assistant en trois étapes depuis
  « Publish » quand le site n'a pas d'hébergement, audit M11) ; champ « Published » montré comme état
  (« Published » / « Archived »). Nouveau défaut consigné : P16.
- **25/11, 13 h (D-202, `2263415`)** : filtres de liste reliés à une liste et à un champ (boutons tirés des
  valeurs, « All », plusieurs valeurs) ; archiver / désarchiver un contenu ; « Add hosting » avec dossier
  choisi après la connexion (rien d'office) ; réglages centrés à toutes les largeurs, barre de statistiques
  retirée ; « Backup » devient « Versions », restaurer depuis la liste ; charte de design mise à jour
  (document du projet « charte-design-apps » et `docs/DESIGN.md`). Essais : éditeur 426, modèles 26,
  animations 17, panneaux 32. CI : rouge seulement sur les trois tâches du cobaye supprimé.
- **25/11, 4 h (D-201)** : formulaire, « après l'envoi » (message ou page ouverte) et « Envoyer à » propres à
  chaque formulaire ; essai des panneaux : 30 vérifications. Cobaye supprimé de GitHub : copie de référence
  sur le PC (`Revel\cobaye\`), CI rouge sur ses trois tâches en attendant.
- **25/11, 1 h (D-200)** : poignée de glisser à la place des flèches dans toutes les listes ordonnées
  (liens, champs, parties d'outil, contenus choisis, menus, réseaux, CMS) ; P5 corrigée (libellé d'un choix
  affiché, valeur gardée dans les adresses et filtres).
- Outillage de l'audit (conteneur de session) : `/home/claude/sp/audit` (`lib.mjs`, scripts `a*`, `b*`, `c*`,
  `d*`, `serve.sh`, `build.sh`, site d'essai `site/`).

## Travail du 19 au 22/11/2026 : site Lumen (D-190), champs CMS dans un composant et anti-spam (D-191)

- 0.8.0 publiée par l'utilisateur le 19/11.
- **D-190** (`2ee1d8c`) : défilement natif sur Apple, diaporama `fade` / `hold=off`, filtres vides masqués ;
  site modifié sur le PC par `passation/lumen-modifs-1911.py` (non publié : il lui faut la 0.8.1).
- **D-191** : `revel-edit/src/entryprops.rs` (`convert`, tests) ; `revel-render` (`origin_of_entry_path`,
  `forms.rs` : `script(key)`, `site_key`, `fnv`) ; interface : `components.rs` (`instance_settings` section
  « Contenu », `bound_field`, `entry_prefix`, `arg_prefix`, `parse_prefix`, `convert_entry_props`,
  `prop_filling`), `textfield.rs` (`selection_entries`, bloc « Champs CMS » masqué pour ces composants),
  `layers.rs` (`.layer-preview.is-prop`), message d'information (`Failure` de clé `info-…`).
- **Pièges** : `valid_prop_name` refuse `site`, `page` (noms de champ possibles : ne pas l'employer pour un
  champ) ; le panneau est refait à chaque réglage et relit les collections (copie gardée :
  `textfield::cached_cols`) ; `gh workflow run` refusé (GraphQL), passer par `gh api … /dispatches`.
- **Essais** : PHP est disponible dans la session (`php -S`) pour essayer `revel-form.php`.
- **Reste** : 0.8.1 en brouillon ; après son installation, ouvrir le site (conversion), puis cartes de
  marque (déjà converties par la conversion : propriétés reliées à la collection Marques) et décision sur
  la collection Marques ; script des anciennes adresses ; interrupteurs `fade` / `hold` du diaporama à
  maquetter.

## Travail du 18/11/2026 (nuit) : version 0.8.0

- Lot 2 envoyé (`a743c9f`, CI verte), version 0.8.0 (`bc59d72`), étiquette `v0.8.0`, brouillon lancé
  (« Installateurs »). **À publier par l'utilisateur.**
- Ajouts de fin de lot : `| limit(n)` lu dans les listes écrites à la main ; expression masquée pour une liste
  lisible ; volet « Code » retiré d'une condition lisible (maquette F).
- Piège : `gh workflow run` passe par GraphQL (refusé) ; lancer par
  `gh api -X POST repos/matv-studio/Revel/actions/workflows/<fichier>/dispatches -f ref=main -f "inputs[x]=y"`.
- **Après installation de la 0.8.0 par l'utilisateur** : `passation/lumen-anciennes-adresses.py` (Revel
  fermé), puis cartes de marque en propriétés et retrait de la collection Marques.

## Travail du 18/11/2026 (soir) : fin du lot 2 côté application — C, D, E, date corrigée (D-189)

- **Fait** : outil « Champ CMS » (`blocks.rs` : `item_bindings` → `bindings_in`, `cms_label`,
  `cms_field_node` ; `insert.rs` ; `make.rs` : `Preset::CmsField`) ; liste Automatique / Choix manuel
  (`collection_list`, `.list-mode`, `.list-auto`) ; zones En-tête / Pied (`blocks.rs` : `zone_of`,
  `zone_place`, `zone_settings` ; `layers.rs` : pastille `.layer-badge` ; `canvas.js` : nom entier préfixé
  `=` ; `Preset::SiteHeader`, `SiteFooter`) ; section Gabarits retirée (`pagetree.rs`) ; date corrigée
  (`cms.rs`, `.cms-date-edit`, `fmt_day`).
- **Pièges** : le panneau d'un élément n'est pas refait quand seule son enveloppe change (condition ajoutée) :
  relire l'enveloppe au moment de l'action. `ed.page` est une adresse (`/agence/`), pas un identifiant :
  `ed.page_ref_untracked(..).page`. Une classe CSS `cms-feed-date` existait déjà (liste des flux).
- **Site** (PC, non publié) : projet « Animation du réseau après-vente » retiré.
- **Reste** : 0.8.0 en brouillon ; après son installation : `passation/lumen-anciennes-adresses.py`, cartes
  de marque en propriétés et retrait de la collection Marques (questions posées à l'utilisateur : champ
  `source`, filtres par marque, pied) ; retrait de « Code » du panneau de condition (maquette F).

## Travail du 18/11/2026 (après-midi, suite) : lot 2, sujet F — branches d'une condition (D-187)

- **Fait** : « Si » et « Sinon » dans les calques, branche rendue marquée (œil), l'autre estompée ; nom de
  la branche dans le repère du canevas. Fichiers : `revel-render` (`eval.rs` : `Editor.branches`,
  `lib.rs` : `EditorPage.branches`), `revel-core` (`canvas.rs` : `#rv-branches`, `canvas.js`), interface
  (`editor.rs` : `Ed::branches`, `layers.rs` : `mark_branches`). Clé `layers-branch-shown` (15 langues).
  Essai de bout en bout ajouté au bloc « condition » (415 essais).
- **Fait aussi (D-188, demande de 14h37)** : canevas libre éteint à l'ouverture ; Réglages › Éditeur ›
  Options : « Ouvrir en canevas libre », « Ouvrir avec tous les écrans » (`start_free`, `start_side` dans
  `AppSettings`) ; barre en trois zones (`.toolbar-side`, `.toolbar-center`) : page, langue, thème du site /
  écrans au milieu / règle, zoom, volets, aide, annuler, rétablir. Simulateur : paramètre `fitted` (ouverture
  par défaut), `allscreens`. 417 essais de bout en bout.
- **Reste du lot 2** : C (outil « Champ CMS »), D (liste Automatique / Choix manuel), E (En-tête / Pied),
  cartes de marque en propriétés ; date corrigée dans le CMS après accord ; 0.8.0.

## Travail du 18/11/2026 (après-midi) : D-186 — adresses du site, contenu sans identifiant, CI verte

- CI entièrement réussie sur `63ff76e` (flux 44299703959), première verte depuis `886f14d`.
- Réponses de l'utilisateur (D-186) : pas de « Variante sur cette page » pour l'en-tête ; le site Lumen
  Groupe reprend ses anciennes adresses ; date corrigée d'un flux à montrer dans le CMS (maquette envoyée,
  `maquette-date-flux-*.png`, en attente).
- **Fait** : contenu sans identifiant sans page (`revel-render`, test) ; script
  `passation/lumen-anciennes-adresses.py` sur le PC (45 redirections retirées, 16 gardées, liens de 4
  contenus corrigés), essayé sur une copie puis généré ici : 26 projets sous `/project/`, 19 actualités à la
  racine, plan du site de 104 adresses. **À lancer après l'installation de la 0.8.0**, pas avant.
- **Reste du lot 2** : inchangé (C, D, E sans variante, F, cartes de marque en propriétés) ; puis date
  corrigée dans le CMS après accord, et la 0.8.0.

## Travail du 18/11/2026 (matin) : lot 2, propriété « Couleur » (D-185) ; site Lumen Groupe corrigé

- **Codé** : `PropKind::Color` (modèle), menu des couleurs du site dans le panneau d'une utilisation et dans la
  valeur par défaut (`components.rs` : `site_color_names`, `color_select`, `carry_color`), propriété proposée
  par le sélecteur de couleur du composant ouvert (`styles/color.rs`, `site_colors`), relevé (`editable.rs`),
  clés `prop-kind-color` et `prop-color-none` (15 langues), bloc « propriété couleur » des essais de l'éditeur.
- **CI** : l'échec répété depuis `abeb1e4` était l'essai « CMS : volet de la fiche élargi à la poignée » de
  `tools/templates-e2e.mjs` (420 → 451 au lieu de 600 sur la CI : glisser trop rapide) ; glisser ralenti,
  attente de la largeur après le relâchement.
- **Site Lumen Groupe** (PC, `Sites\lumen-groupe`, fichiers modifiés à la main à la demande de
  l'utilisateur, publication par lui) : filigranes 01 à 03 et point de couleur remis dans le composant
  « Carte d'accueil d'une marque » (`house-card__num`, `house-card__dot`, disparus entre les publications du
  17/11 13h50 et 18h07) ; numéro de Lumen remis à 01 ; couleur `--lumen` remise ; cadre de l'actualité à
  la une en 16:10 (règle `csgw4vfr`, une image en portrait donnait une carte de plus de 2 000 px) ; dates des 5
  projets Surface alignées sur le flux republié. Doublons : aucun entre contenus Lumen et flux.
- Méthode pour vérifier ce site ici : archive sans `media` déposée dans `_echanges\_tmp-claude` (à supprimer
  par l'utilisateur), reprise par `device_stage_files`, servie par `revel canvas-serve` (les pages se lisent
  à `http://127.0.0.1:<port>/<adresse>/`), images extérieures remplacées par une image d'essai.
- Version suivante : **0.8.0**.
- **Plan du site** : groupe « Redirections » (anciennes adresses masquées à l'ouverture, `show_redirects` dans
  `sitemap.rs`) ; cadrage différé tolérant à une vue quittée (`fit` lisait un signal libéré : panique « unreachable »
  si on changeait de vue dans les 80 ms). Le plan lit le site à son ouverture : une commande passée par le
  pont pendant qu'il est ouvert n'y paraît pas (essais : poser la redirection avant d'ouvrir le plan).
- **Couleurs du site** : nombre d'utilisations étendu aux attributs et aux propriétés « Couleur » (`sitecolors.rs`).
- **Flux** : date corrigée à la main gardée dès la première reprise (`feed.rs`).
- CI rouge depuis `abeb1e4`, élucidée : les captures comparées par `tools/compare-styles.mjs` différaient par
  l'image d'une vidéo (accueil dès y = 39, `/showreel/` dès y = 2178, styles calculés identiques). Les vidéos
  du cobaye viennent de Vimeo : selon la charge et le réseau, une capture montre l'affiche et l'autre la
  première image. Corrigé : un écart qui tient après la seconde capture est repris avec les vidéos couvertes
  d'un aplat ; s'il disparaît, il est compté « dû à l'image d'une vidéo » et non signalé (place et taille des
  vidéos toujours comparées). Autre échec passager vu une fois sur `10f4c10` : essais de l'éditeur, panneau
  Variables (`waitForFunction` 30 s après « expression invalide refusée ») ; passé à la relance.
- **Reste du lot 2** : C outil « Champ CMS » ; D liste de collection Automatique / Choix manuel ; E outils
  En-tête et Pied ; F branches Si / Sinon dans les calques et le canevas ; cartes de marque du site en
  propriétés et collection Marques supprimée ; compte des utilisations d'une couleur (D-185).

## Travail du 17/11/2026 (nuit, suite) : lot 2, premier sujet codé — texte relié au CMS (D-184)

- Réponses de l'utilisateur (22h05) consignées dans D-184 : menu d'état seulement avec les classes ; couleur de
  propriété prise dans les couleurs du site ; icône de remplacement par champ CMS ; tout le lot à coder.
  Proposé et en attente : « Variante sur cette page » pour l'en-tête (maquette `7-e-entete-pied`).
- **Fait** (sujet B des maquettes) :
  - canevas (`canvas.js`, `cmsOf`, `askCms`) : double-clic sur un texte lu dans un contenu (`entry`,
    `entry_item`) → message `cms_text`, plus de saisie sur place ; les autres données du site (nom, menus) et
    les propriétés d'une utilisation se modifient toujours sur place ;
  - interface : `FromCanvas::CmsText` (`editor.rs`), `textfield::cms_text_menu` (menu : « collection › champ »,
    « Remplacer pour cette utilisation » si le composant lit le champ dans sa propriété Contenu, « Modifier ce
    contenu dans le CMS », « Modifier le composant »), `Ed::cms_edit` (champ ouvert à la saisie dans le panneau) ;
  - panneau Styles : tout texte lu dans un contenu passe sous « Champs CMS » (lecture seule, dépliés), pour toute
    sélection et plus seulement une utilisation à propriété Contenu ; libellés du schéma
    (`blocks::cms_names`), « Collection › Champ » pour un champ d'un autre contenu ; bouton « Modifier ce contenu
    dans le CMS » ; champ remplacé en bleu ;
  - CMS : `ui.goto_entry` accepte le dossier de la collection ; la fiche demandée reste ouverte quand la
    collection change (`asked` dans `cms.rs`).
  - Clé `cms-open-entry` dans les 15 langues.
- Essais : bloc « texte du CMS » de `tools/editor-e2e.mjs` (remplace la saisie sur place d'un texte lié, D-19) ;
  bloc D-179 adapté (champs montrés d'emblée).
- **Reste du lot 2** (maquettes validées, rien de codé) : A propriétés de composant (type Couleur pris dans les
  couleurs du site, menu Variante limité aux variantes créées et au survol) ; C outil « Champ CMS » ; D liste de
  collection Automatique / Choix manuel (réunit « Tous / Choisis » et « mis en avant », convertit les listes
  écrites dans le code) ; E outils En-tête et Pied, gabarits retirés de l'interface ; F branches Si / Sinon dans
  les calques et le canevas ; site Lumen Groupe (cartes de marque en propriétés, collection Marques
  supprimée : `<dossier Revel du PC>\Sites\lumen-groupe`) ; version 0.7.10 ; CI « Équivalence » rouge.
- Environnement de cette session : `/home/claude/sp` (`verify.sh`, `run-e2e-ci.sh`, `reset.sh`, `sshd/`),
  cobaye figé dans `/home/claude/cobaye-0dd004c`. Le PC est relié (`device_bash`, dossier `Revel`).

## Travail du 17/11/2026 (nuit) : maquettes du lot 2 (D-182, règle D-183) — en attente de l'utilisateur

- Chat du projet claude.ai « Apps interne » (compte GitHub Lumen). Rien n'est codé : les maquettes ont été
  envoyées à l'utilisateur dans les deux thèmes, le code attend sa correction ou son accord.
- Méthode des maquettes : l'interface réelle (simulateur Tauri + pont du canevas sur une copie du cobaye), dont
  les panneaux sont retouchés dans la page avant la capture. Scripts : `tools/maquettes/base.mjs` (ouverture de
  l'éditeur), `tools/maquettes/lot2.mjs <dark|light> [scènes]`, `tools/maquettes/reset.sh` (site d'essai remis à
  neuf, pont relancé). Chemins écrits pour `/home/claude/sp` ; captures dans `/home/claude/sp/shots`.
- Scènes proposées :
  - A. utilisation d'un composant : menu « Variante » (celles créées + Survol), propriétés Texte, Image
    (vignette), Lien (page choisie), Couleur (nouveau type), interrupteur ; libellé bleu et retour à la valeur
    par défaut quand l'utilisation règle la propriété ;
  - B. double-clic sur un texte relié au CMS : plus de saisie sur place ; bulle « Champ CMS · Projets › Titre »
    avec « Modifier ce contenu dans le CMS » et « Modifier le composant » ; dans le panneau, champs CMS en
    lecture seule ;
  - C. outil « Champ CMS » : menus Collection et Champ, « Affiché en » (Texte, Image, Lien), « Si le champ est
    vide » ; une ligne « Champ CMS · Projets › Titre » dans les calques ;
  - D. liste de collection : « Contenus » Automatique (tri, ordre, nombre, filtres) ou Choix manuel (contenus
    choisis, ordre au glisser), « Modifier la carte » ;
  - E. « En-tête » et « Pied » : calques et repère du canevas marqués « Tout le site », interrupteur « Montré
    sur cette page », section « Gabarits » de Pages retirée ;
  - F. conditions : branches « Si » et « Sinon » sous la condition dans les calques, branche montrée marquée,
    l'autre estompée ; repère du canevas avec Si / Sinon ; « Code » retiré du panneau.
- Constats sur la 0.7.9 : la liste de collection a déjà « Contenus : Tous / Choisis » et « Contenus mis en
  avant » (à réunir dans le choix Automatique / Choix manuel) ; une liste écrite dans le code montre
  « Liste parcourue : collections.projets | limit(6) » en clair ; le double-clic sur un titre de carte ouvre la
  saisie sur place du champ du CMS (capture `b0-actuel`).
- Questions posées à l'utilisateur : menu d'état en mode « Classes » (resté en suspens dans D-182) ; pages qui
  ne montrent pas l'en-tête ou le pied (interrupteur par page proposé) ; couleur comme type de propriété.
- Pièges de cette session :
  - `trunk build` : wasm-bindgen tué faute de mémoire (fichier .wasm de 208 Mo même avec
    `CARGO_PROFILE_DEV_DEBUG=0`) ; réussi avec `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
    CARGO_PROFILE_DEV_STRIP=true CARGO_PROFILE_DEV_OPT_LEVEL=1 trunk build` (32 Mo, 7 min) ;
  - le repère de sélection du canevas est dessiné dans le cadre du canevas, pas dans la page de l'interface ;
  - un composant posé en tête de page passe sous l'en-tête fixe du cobaye (clic intercepté) : lui donner une
    marge haute.
- CI : `5b6b1ee` en échec sur « Équivalence avec Eleventy (site cobaye) », comme `abeb1e4` (à traiter, D-182).

## Travail du 17/11/2026 (soir) : D-181, lot 1 des retours sur la 0.7.9

- Fait (voir D-181) : flux lus même sans RSS (`feed.rs` : `www_twin`, `announced`, `from_pages`, `feed_date`),
  plan du site (`sitemap.rs::redirect_sources`), barre du calque avec les actions du composant
  (`styles/mod.rs`), options de l'éditeur (`settings.rs::EditorOptions`), images de l'installateur.
- Piège : un texte relié au CMS modifié dans le canevas change la donnée du contenu, pas le composant
  (l'utilisateur a cru retirer un texte du composant) : à revoir dans le lot 2.
- Reste : lot 2 (refonte des composants, outil « Champ CMS », en-tête et pied en outils, conditions).

## Travail du 17/11/2026 (après-midi) : D-180 (recadrage sans perte, icônes claire et sombre), 0.7.9

- Fait (voir D-180) :
  - `revel_model::Crop` (`CROP_ATTR`, `parse`, `value`, `style`) ;
  - rendu dans `revel-render/src/eval.rs` (style ajouté, attribut retiré du site) ;
  - canevas : `applyCrop` dans `canvas.js` ;
  - interface : `apps/revel-ui/src/crop.rs` (`CropDialog`, `set_crop`, `img_in`), `inspector.rs`
    (`crop_field`), `items.rs` (double-clic sur la vignette) ;
  - icônes : `site.rs::icon_pair_row`, champs `*_dark` de `SeoSettings`, rendu `revel-render/src/lib.rs`
    (`LIGHT`, `DARK`) ;
  - flux : `revel_import::feed::plan` (`replaced`).
- Pièges :
  - les attributs changés sont posés sur place dans le canevas (message `attrs`) sans nouveau rendu : un
    style calculé au rendu doit aussi l'être en JS ;
  - dans l'essai, une image d'une utilisation de composant ouvre le canevas du composant ; l'essai ajoute sa
    propre image à la page.
- Essais : `revel-model` `cadrage_d_une_image`, `revel-render` `cadrage_d_une_image_produit` et icônes dans
  le test SEO, `revel-import` `copie_locale_remplacee_par_le_flux` ; e2e : bloc « D-180 » (recadrage) et
  icônes dans Paramètres.

## Travail du 17/11/2026 (midi) : D-179 (champs CMS, gabarits, conditions, touche « . », flux sans https)

- Demandes (17/11) : champs CMS d'une utilisation repliés, grisés et remplaçables ; en-tête et pied dans un
  gabarit accessible ; cartes, en-têtes de page et boutons en composants (règle MCP) ; couleurs de marques
  introuvables ; conditions lisibles et branches sélectionnables ; « . » du pavé numérique ; adresse de flux
  Webflow sans `https://` refusée.
- Fait (voir D-179) :
  - « Champs CMS » : `apps/revel-ui/src/textfield.rs` (`CmsFields`, état replié `CMS_OPEN`),
    `crates/revel-edit/src/overrides.rs` (`set_override` remplace toutes les sorties du champ) ; rendu
    (`revel-render/src/eval.rs`) : origine des arguments choisis par `by_slug`, `p or champ` relié au
    remplacement s'il est écrit.
  - Gabarits : `pagetree.rs` (`LayoutList`), `revel_model::layout_page/layout_of` (identifiants avec dossier),
    `Project::render_layout_editor`, route `/__revel/layout/<id>/` du canevas.
  - Conditions : `inspector.rs` (`.cond-tool`, `condition_preview`, paramètre `rvif=`),
    `revel_render::force_branches`.
  - Couleurs : `revel_edit::style::root_vars/root_rule/remove_root_var`. Touche « . » : `keys.rs` (`reveal`),
    `Ed::reveal_here`. Flux : `feeds.rs::feed_url`, `revel_core::reference_source`.
- Pièges : une clé i18n en double est ignorée sans erreur (essai `aucune_cle_en_double`) ; l'évènement
  `change` d'un champ arrive après Entrée alors que le panneau a été refait (signal disposé → `unreachable`
  en wasm) : vérifier `is_disposed` avant d'agir.
- Essais : `revel-render` `contenu_d_une_utilisation_relie`, `revel-edit` `overrides`, `revel-model`
  `adresse_de_la_vue_d_un_gabarit` ; e2e : bloc « D-179 » avant « Lien : nouvel onglet », adresse de flux
  complétée dans « Flux relié à la collection ».
- En suspens : voir D-179 (images d'un contenu non remplaçables, libellé des éléments de liste, pages locales
  des contenus repris d'un flux).

## Travail du 17/11/2026 (matin) : D-177 et D-178 (mode simple, import remis en forme, médias lourds)

- Demandes (17/11) : revue de tous les outils avant la 0.7.8, bouton « Décomposer » retiré du panneau Styles,
  libellé « Classes », règles du MCP « webdesigner professionnel », mode simple par défaut, classes activées
  dans les réglages, import remis en forme dans la 0.7.8, réglage pour ne plus signaler les médias lourds.
- Fait : D-177 (outils restants, panneau Styles, règles du MCP) et D-178 (voir `docs/DECISIONS.md`).
  - Réglages de Revel › Général : « Classes » (coupé par défaut, `AppSettings.classes`), « Signaler les médias
    lourds » (`warn_heavy_media`, activé par défaut ; coupé : contrôle « images de plus de 1 Mo » non fait,
    filtré dans `Core::deploy`). Pas de seuil à 20 Mo dans le code.
  - Mode simple : `html.classes-off` cache le champ des classes, le compteur, le panneau Classes
    (`inspector.css`) ; `Ed::set_props` et `styles/ctx.rs` : élément qui partage toutes ses classes → classe à
    lui (`styles::combination_shared`).
  - Regroupement des classes : `revel_edit::classes::organize`, bouton « Regrouper » du panneau Classes,
    proposé une fois quand le réglage vient d'être activé (`classes::arm`, jamais à l'ouverture d'un site).
  - Import : `crates/revel-import/src/refine/` (`tools.rs`, `components.rs`, `variables.rs`, `tests.rs`),
    appelé par `revel_core::rebuild_for_ui` après la mise à plat ; `revel refine <dossier> [--no-tools]
    [--dry-run]`, `revel import --no-tools`, `REVEL_NO_TOOLS=1`. Sauté avec `REVEL_NO_FLATTEN` (étape
    « Import HTML statique » de la CI : structure comparée avant).
- Méthode : les modèles des outils viennent de `Preset::node` (même forme que le panneau « Ajouter ») ; le
  contenu d'origine est déplacé dedans. Garde-fou « poids du contenu » (`tools::weight` : caractères de texte
  et médias) : la construction n'est refaite que si le poids des parties reprises égale celui de la racine.
- Pièges : un texte lu d'une propriété écrit les guillemets en entité (`&quot;`), le texte écrit dans la page
  non : comparer les pages après remplacement ; la piste d'un carrousel sans nom est la racine elle-même
  (pas de contrôle « hors de la piste ») ; `std::env::set_var` est interdit (`unsafe_code = forbid`) : option
  passée en paramètre (`rebuild_for_ui_with`).
- Essais : `cargo test -p revel-import refine` (11 essais) ; essais de l'éditeur : bloc « Mode simple (D-178) »
  (page à part, `simple=1&checks=1&noheavy=1`), au début du script.
- En suspens : voir D-178 (case dans la fenêtre d'import, composants imbriqués, collections déduites,
  templates à revoir avec le mode simple).

## Travail du 17/11/2026 (nuit) : outils restants revus (D-176)

- Consigne de l'utilisateur (16/11, 23h36) : pas de 0.7.8 tant que tous les outils ne sont pas revus. Le
  brouillon « Revel v0.7.8 » construit sur `2738644` est périmé (à remplacer par une nouvelle construction).
  Le site livré le soir du 16/11 a été remis dans son état d'avant (il demandait la 0.7.8).
- Fait (D-176) : `toolparts.rs` (liste des parties, textes nommés), `tools.rs` (onglets, accordéon, barre de
  navigation, sélecteur de langue, lecteur vidéo, textes des parties), accordéon en groupe fermé de volets,
  `tabs::move_tab`, `start=<n>` des onglets, `data-revel-collapse` de la barre de navigation, `data-revel-item`.
- État par élément du panneau « Ajouter » : carrousel, onglets, accordéon, barre de navigation, sommaire,
  filtres de liste, vidéo et lecteur, défilement, interrupteur, bandeau cookies, barre de progression,
  sélecteur de langue, horloge : une ligne dans les calques (icône de l'outil), réglages au panneau, pas de
  champ « Texte » générique. Toile de pixels, liste de collection, formulaire, panier : panneaux déjà en place,
  inchangés.
- Piège : dans `view!`, `>=` ou `<=` dans un attribut sans accolades ferme la balise (le reste devient du
  texte) ; `collect::<Vec<_>>()` aussi. Mettre l'expression entre accolades.
- Piège : `Command::RemoveAttr` sur un attribut absent fait échouer tout le lot ; ne retirer que ce qui est
  posé.
- Essai rapide d'un bloc des essais de l'éditeur : l'extraire dans un script à part (préambule : ouvrir le site,
  `frameOf`, `waitFrame`, `check`) ; un passage complet prend 25 minutes.

## Travail du 16/11/2026 (soir) : version 0.7.8, carrousel en outil fermé, composant relié au CMS (D-174, D-175)

- Carrousel refait (outil fermé, panneau `carousel.rs`, base `toolcss.rs`, script `actions.js`), propriété
  « Contenu » des composants (`PropKind::Entry`), réglages par défaut, rouage, fenêtre de mise à jour, élément
  ajouté montré dans les calques, hauteur des panneaux : voir D-174 et D-175.
- Site Lumen Groupe (chaîne `gen.py` → import → `post.py` → reconstruction, hors dépôt) : outils fermés dans
  les gabarits, composants `carte-projet`, `carte-actualite*`, `carte-marque` (collection Marques, variante
  « Inversée »), `bouton` (variante « Contour ») ; `revel audit` à 0. À publier avec la 0.7.8 seulement (une
  version plus ancienne ne connaît ni la propriété « Contenu » ni le nouveau carrousel).
- Essais de bout en bout : carrousel (panneau, calques, annulation), rouage, fenêtre de mise à jour, élément
  montré dans les calques. Le réglage `reveal_inserted` est désactivé dans la simulation (`reveal=1` l'active)
  pour que les essais qui enchaînent les ajouts gardent le panneau « Ajouter » devant.
- Piège : l'essai « premier envoi au dépôt » (D-172) échouait partout, CI comprise : le premier envoi porte
  tous les fichiers du site (médias compris, une vingtaine de secondes) et l'essai n'attendait que six secondes.
  Attente portée à deux minutes ; l'envoi lui-même fonctionnait.
- Piège : `rm -rf $(…)` est refusé par le poste ; lire le chemin puis le supprimer en clair.
- Reste à faire : panneaux des autres outils (onglets, accordéon, filtres, barre de navigation) sur le modèle du
  carrousel ; titres et introductions du site en composants (le mot accentué demande un texte mis en forme dans
  une propriété) ; templates de Revel refaits avec ces outils ; dépôt des templates (nom, organisation et
  visibilité à confirmer par l'utilisateur).

## Travail du 16/11/2026 (après-midi) : versions 0.7.6 et 0.7.7, logo, refonte demandée

- 0.7.6 (`b6a997a`, D-172) livrée sans vérification préalable à la demande de l'utilisateur, Windows d'abord ;
  publiée par lui. Corrections de la CI ensuite (mise en forme, essais). 0.7.7 (`aedecb4`, D-173) : carrousel
  dont les diapositives sont des images responsives (flèches, compteur), glisser à la souris.
- Logo de Revel remplacé (fichier fourni par l'utilisateur) : `apps/revel-app/app-icon.png`, `icons/`
  (png, ico, icns produits avec rsvg-convert et Pillow), marque de l'interface (`icons::logo`). Après la 0.7.7.
- Piège : un flux « Installateurs » lancé à la main est resté 30 min en attente sans tâche ; annulé et relancé.
- Piège : le dépôt nu d'un essai créé par `git init --bare` peut avoir une autre branche par défaut que le
  site (`HEAD` introuvable) ; l'essai pose `HEAD` sur la branche reçue.
- Refonte demandée par l'utilisateur (à faire, propositions à valider sur une toile Design) : un outil = une
  ligne dans les calques (icône de l'outil, diapositives seules dépliables, clic droit « Décomposer ») ;
  panneau de l'outil (images listées, ajout et retrait, flèches / compteur / points à activer, icônes
  remplaçables, image manquante montrée par une icône) ; composant relié au CMS (éléments « champ CMS » dans le
  composant, contenu choisi sur l'instance) ; site Lumen Groupe reconstruit dans Revel avec composants et
  outils, sans classes de maquette. Références : Slider de Webflow (Mask, Slides, flèches, Slide Nav, réglages
  dans le panneau), Slideshow et Carousel de Framer (flèches, points, glisser en options du composant).

## Travail du 16/11/2026 : outils regroupés, « Sauvegarde », retour au CMS, outils des gabarits (D-172)

- Panneau Ajouter : Vidéo (Vidéo, Lecteur, Média au survol) et Image (Image, Révélation) en un outil, fonction
  choisie dans les réglages (`blocks.rs` `tool_family`, commande `ConvertPreset` qui garde les médias) ;
  Diaporama retiré (Carrousel). Outil Sommaire (`Preset::Toc`, `data-revel-toc`).
- Paramètres › Sauvegarde (ancien « Versions ») : Local ou Dépôt en ligne ; dossier partagé et tableau
  comparatif retirés de l'interface ; dépôt choisi : synchronisation lancée aussitôt (`versions.rs`).
- Barre du haut au-dessus de la bande des réglages du site (`.topbar` z-index 4) : panneau du profil visible.
- CMS : modèle des pages ouvert depuis le CMS, onglet CMS actif et bouton de retour (`.cms-back`) ; position
  gardée (`Ui.cms_pos`, `cms::CmsPos`, `Ui.from_cms`).
- Interactions : `copy`, `share:<réseau>` ; états de style « Lien copié » / « Dans un bouton qui a copié »
  (`.is-copied`) ; animation de texte « Palettes » (`flap`) ; filtre `reading_time` (écriture « Temps de
  lecture » d'un champ) ; « Afficher plus » : `data-revel-rest` reçoit le nombre restant.
- `<source>` des images responsives en `display:none` (décalage dans une rangée avec écart).
- Site Lumen Groupe : gabarits Projet et Actualité validés mis en place (`fabrication/contenu/fiches.py`),
  onglet « Event » (page de la marque Lumen, `/event/`), mot « Groupe » qui devient « Event » par
  l'animation Palettes (réglage de page « Page Event »), collection Expertises retirée, intertitres tirés des
  citations sans auteur et des titres écrits dans les textes (sommaire). `revel audit` à 0.
- Essais : 426 essais Rust ; éditeur (nouvel essai du retour au CMS).

## Travail du 13/11/2026 (soir) : version 0.7.5 (D-166 à D-171)

Commit « Version 0.7.5 » (`fdf75a3`, message : « D-159 à D-171 », en fait D-166 à D-171 depuis la 0.7.4).
CI réussie (flux 43459126226 ; « Équivalence » relancée deux fois : captures en écart sur des pages
différentes à chaque passage, sans rapport avec le changement). Étiquette `v0.7.5` (flux 43472535845),
installateurs (flux 43472531932) : brouillon « Revel v0.7.5 » (préversion, id 444554996, 17 fichiers, `latest.json` à 11 cibles, clé EA5F2855415468CD) à publier par l’utilisateur.
Essais locaux : éditeur 377/377, modèles 26/26, 424 essais Rust.
Site Lumen Groupe (`maj-1311-b`) : 26 projets et 19 actualités de lumen.example (hors contenus des sites
d'Humanité et de Surface), pages dans la DA, redirections WordPress, traduction anglaise des
45 contenus (`content/en/<collection>/`, champs traduits seuls), routes du formulaire Lumen /
Humanité / Surface, `revel audit` à zéro. En attente : logos des distinctions (fichiers à fournir
dans `prix\`), flux RSS des marques.
Piège : la construction de l'interface (trunk, LTO) en même temps qu'une construction des essais en
mode release dépasse la mémoire (7 Go, 2 cœurs) : rustc tué (SIGKILL) ; les lancer l'une après l'autre.

## Travail du 13/11/2026 (fin) : outils pour les restes d'import (D-171)

Liste de collection « À partir du n° » (`Query.offset`, `crates/revel-edit/src/collection.rs`,
`apps/revel-ui/src/blocks.rs`) ; panneau Styles : lignes affichées, sens d'écriture, contour du texte,
perspective, isolation, apparence, redimensionnement, découpe du fond, hauteur des lignes de grille
(`apps/revel-ui/src/styles/sections.rs`, `layout.rs`, `PANEL_PROPS`). Clés de traduction × 15 langues. Le site
Lumen Groupe passe `revel audit` sans relevé.

## Travail du 13/11/2026 (suite) : destinataire d'un formulaire selon un champ (D-170)

Paramètres › Formulaires : « Destinataire selon le champ » (nom du champ, puis une ligne valeur → adresse).
Modèle `FormSettings.route_field` / `routes`, script PHP (`crates/revel-render/src/forms.rs`, essai
`destinataire_selon_un_champ`), 5 clés de traduction × 15 langues. Demandé pour le site Lumen Groupe
(liste « marque » du formulaire de contact).

## Travail du 13/11/2026 : contrôle qualité de l'interface (D-169)

Demande : contrôler chaque menu, sous-menu et outil contre la charte et les règles d'ergonomie, tester chaque
réglage, mesurer animations et temps de réaction, corriger ; prendre en compte le relevé `revel audit` du
site Lumen Groupe. Captures en thème sombre seulement (le clair suit la charte).

- **Outil de contrôle** : `tools/ui-audit/` (README sur place). Règles de la charte mesurées dans la page,
  parcours des écrans (éditeur, panneaux, styles, menus, CMS, Paramètres, accueil, Réglages, Localisation,
  plan), essai de fermeture des menus, essai de chaque commande du panneau Styles, mesures de temps.
  À relancer après tout changement d'interface ; `report.py` donne le bilan par règle.
- **Corrigé** (détail dans D-169) : menus laissés ouverts par un clic ou Échap dans le canevas ; Échap sur les
  volets ; contrastes du thème sombre (`--text-muted` #a3a3a3, `--text-faint` #969696) ; main sur les
  commandes ; tailles de texte, rayons et durées en dur ; phrases d'explication visibles passées en
  info-bulle (ⓘ) ; noms accessibles ; bordure sans trait ; fenêtre flottante plus large que le panneau
  Styles (le panneau défilait de côté).
- **Ajouté au panneau Styles** : états « Avant le contenu » / « Après le contenu » (`::before`, `::after`,
  champ « Contenu ») et « Survol de .classe » / « Focus sur .classe » pour les ancêtres.
- **Mesures** (machine de construction, Chromium sans écran, site de 7 pages et 5 collections) : réglage de
  style → canevas 66 ms en médiane (95 ms au plus) sur 37 commandes ; voir `tools/ui-audit/mesures.mjs`
  pour les autres temps.
- **Faux positifs du contrôle, à connaître** : boutons à l'intérieur d'un choix segmenté (18 px dans un
  contrôle de 24) ; flèches de déploiement des calques (cachées aux lecteurs d'écran, la ligne porte le
  rôle) ; tuiles et aperçus (« Aa », titres de contenus) ; nœuds du plan (échelle du zoom).
- **Piège** : `cargo check`, `trunk build` et `cargo build --release` lancés ensemble dépassent la mémoire
  de la machine (rustc tué, signal 9) : les enchaîner.
- **CI** : la capture de `/` à 1280 px avec mouvement (≈ 255 000 pixels en écart à partir de y = 47, vidéo
  et animation d'en-tête en cours) a échoué deux fois sans différence en local : le 12/11 à l'étape
  « Reconstruction », le 13/11 à l'étape « Canevas de l'éditeur ». Relancer le travail en échec ; à
  stabiliser dans `tools/compare-styles.mjs` (attendre la fin des animations de l'en-tête). Le 13/11, cet
  échec masquait un vrai écart : `tools/canvas-e2e.mjs` attendait la désélection par le canevas sur Échap,
  remplacée par les messages `down` et `escape` (corrigé).
- **Reste du relevé `revel audit`** (Lumen Groupe) : voir « En suspens » de D-169.

## Travail du 12/11/2026 (suite) : outils pour le site Lumen Groupe (D-168)
- `animations.js` : `unveil` (apparition), `follow` (survol), `drops` (défilement, fonction `drops`) ;
  listes et réglages dans `apps/revel-ui/src/interactions.rs` (`Setting::Opposite`), dessins dans
  `animicons.rs`. Les valeurs par défaut sont écrites deux fois (script et `default_of`) : les garder égales.
- `theme.rs` (`wire(html, scripts, default)`), `settings.default_scheme`, `SetDefaultScheme`,
  `sitecolors.rs` (« Thème par défaut ») ; `toolcss.rs` + `inspector.rs` (`data-revel-scheme-only`).
- `more.rs` (script refait : filtres, événements `rv-more` et `rv-more-rest`), action `more`
  (`revel-edit/src/actions.rs`, `actions.js`, liste des actions de l'interface).
- Corrections : `static_classes` (mise à plat, classes calculées), `prefix_links` (pages sous un dossier
  copié), `dates::text` (« 1er »).
- Site Lumen Groupe : construit hors dépôt à partir de la maquette (pages statiques générées, import,
  collections et listes posées après l'import, mise à plat). Collections `marques`, `projets`,
  `actualites` ; langue `en` ; gabarit `site` avec le réglage de page « Bloc de contact ». Les flux des
  marques ne sont pas encore reliés (adresses des flux à confirmer).
- Pièges : `revel import` copie aussi les dossiers des pages d'origine (`passthrough`) : les retirer une
  fois le site importé ; la mise à plat se fait après la pose des listes de collection (sinon les classes
  propres à chaque marque sont figées sur la carte modèle) ; `PropDef` s'écrit `type`, pas `kind` ; un
  attribut posé depuis l'interface est écrit dans le canevas sans redessiner la page : une règle d'outil
  qui doit agir tout de suite se pose dans `crates/revel-core/src/canvas.js` (comme `data-revel-hidden`
  et `data-revel-scheme-only`), pas dans le rendu (le canevas doit rester identique à la page générée).
- État du 13/11 (`712cfb4`) : essais de l'éditeur 373/373, des modèles 26/26. Site livré sur le PC
  (`Sites\lumen-groupe` : projet, site généré, captures, scripts de fabrication). Relevé `revel audit`
  du site : 62 éléments de page et 127 de style que l'interface ne produit pas encore (classes calculées
  par marque, `:hover` d'un parent, pseudo-éléments, quelques propriétés). Flux non reliés : les sites
  des marques (Webflow) n'exposent pas de flux. Deux sections masquées (emplacements entre crochets).
  Aucune version préparée depuis la 0.7.4 : le site a besoin de la suivante.

## Travail du 12/11/2026 : calques façon Marmoset, flux RSS reliés (D-166, D-167)
- D-166 : `model.js` (`strips`, `cutTargets`, `stripStep`, `tap`, `bandAt`, `layerMarks`, `layerPlace`,
  `stats` en icônes), `toolcss.rs` (traits, noms, compteur), bouton `layers` (`make.rs`, `model3d.rs`),
  template `gallery3d` refait. Référence lue : lecteur officiel de Marmoset (`StripData`).
- D-167 : `revel-import/src/feed.rs` (lecture, `plan`), `FeedSource` (modèle), `SetFeedSources` (commande),
  `Core::feed_sync`, commande Tauri et pont d'essai `feed_sync`, `apps/revel-ui/src/feeds.rs` (bouton
  « Flux » du CMS ; état gardé par la vue CMS car l'en-tête est redessiné à chaque relecture).
- Essais : éditeur (flux servi par l'essai lui-même, reprise, nouvelle reprise sans doublon, annulation ;
  calques et compteur), `feed.rs` (6 essais).
- Pièges : captures de la visionneuse lentes sous SwiftShader (flou d'arrière-plan + WebGL) : délai des
  captures porté à 150 s ; le pont d'essai (`canvas-serve --bridge`) doit être arrêté avant de relancer les
  essais (port occupé : « fetch failed » en série).
- Suite : site Lumen Groupe (maquette et contexte fournis le 12/11) à recréer dans Revel, flux des marques
  reliés aux collections Projets et Actualités, hébergement OVH.

## Travail du 06/11/2026 : version 0.7.4 (D-162 à D-165)
- D-162 styles propres à une utilisation de composant (comme Framer) : panneau Styles complet pour une
  utilisation, classes posées sur la racine du composant pour elle seule (`classes_of`, `class_command`,
  `new_class` → `<nom-du-composant>-instance`). Essai éditeur sur l'utilisation « Header » du cobaye.
- D-163 contenu précédent / suivant : filtres `getPreviousCollectionItem`, `getNextCollectionItem` (rendu),
  `collection::neighbor_link`/`neighbor_expr` (relevé), Page › Contenu voisin dans la destination d'un lien.
- D-164 template « Galerie 3D » (`crates/revel-core/templates/gallery3d/`) d'après le tableau de design
  validé (https://claude.ai/artifact/TjcmDi9SNZDHJ6LMy4PjY2) : 9 modèles Khronos (licences dans D-164),
  aperçus rendus par le lecteur de Revel dans `docs/templates/gallery3d/` (script de rendu : Playwright +
  `model.js`, SwiftShader, `omitBackground`), « Copier dans le site » étendu aux `.glb`/`.mview` (`3d/`),
  action « Ajouter une classe » pilotée par plusieurs boutons (état lu sur l'élément visé).
- D-165 vue « Calques » (`layers`, bandes obliques par tampon de pochoir, `model.js` : `renderLayers`,
  `layerBands`, `layerMarks`) et réglage « Triangles et sommets » (`data-model-stats`, `V.stats`) ; mots du
  lecteur tirés des traductions de l'interface (`revel-render` dépend de `revel-i18n`, `model::words`).
  Essai éditeur « vue Calques… et compteur », captures `editeur-modele-3d-calques-{dark,light}.png`.
  Template « Galerie 3D » : barre des vues et compteur actifs ; les règles du site qui visent des parties
  (`[data-revel-part]`, `[data-rv-stats]`) sont retirées à la création du site : la page se place autour des
  places par défaut des parties (modèle sous la barre du haut, description remontée).
- Pièges : un modèle 3D placé en absolu sur toute une scène garde la proportion 4/3 de son style par défaut
  (déborde, boutons hors écran) : `aspect-ratio: auto` ; la règle commune `.page-hero .lead` reste orpheline
  (relevé) si l'en-tête de page n'a pas de `.lead` ; le libellé « Position » existe deux fois dans Styles
  (titre exact dans les essais) ; Chromium du conteneur ne passe pas par le proxy : `ctx.route` + fichiers
  locaux ou `curl` pour les ressources en ligne.

## Travail du 05/11/2026 : un seul outil « Modèle 3D » (D-160, complément)
- Tuile « Scène Marmoset » retirée d'Ajouter ; choix « Format » (GLB / glTF, Marmoset) en tête des réglages
  du modèle (`apps/revel-ui/src/model3d.rs`, `kind_switch`, `switch_kind`) ; conversion par
  `revel_edit::make::model_kind_command` (commande `Replace` du nœud, identifiant gardé) ; fichier de
  l'autre format choisi : format changé (`model_kind_of_file`). Clés `model-kind*` (15 langues) ;
  `insert-mview`, `insert-help-mview`, `mview-title` retirées. Essais : `format_du_modele_3d` (revel-edit),
  éditeur « format Marmoset choisi dans ses réglages… » et captures `modele-3d-marmoset-{dark,light}.png`.
- Parité des réglages des deux formats (mêmes textes, groupes, sens et défaut ; détails dans D-160).
- Environnement du conteneur rétabli le 05/11 (domaines ouverts par l'utilisateur) : Rust 1.99 + wasm,
  paquets système, trunk 0.21.14, SFTP d'essai ; machine de 2 cœurs et 7 Go : première construction du CLI
  ~45 min, interface en `--release` ~14 min (crate `revel-ui` seule plus de 10 min : la lancer en arrière-plan,
  une limite d'attente qui la coupe la refait de zéro) ; éditeur de bout en bout ~9 min. Le conteneur peut
  redémarrer entre deux messages (processus arrêtés, fichiers gardés).
- Défaut « Relier » corrigé : `blocks::collections(ed)` lance un chargement à chaque appel ; les valeurs
  proposées (`boundattr::options`) en faisaient deux (champs de l'endroit, nombres de contenus), finis dans
  n'importe quel ordre : avant la fin du premier, « Relier » prenait un nombre de contenus. Un seul chargement
  partagé (`condition_fields_with`) ; liste vide tant que les collections d'un endroit lié n'ont pas été
  chargées. Visible sur une machine lente (essai « attribut relié » 2 échecs sur 3 en local), 363/363 après.

## Travail du 05/11/2026 : 3D, fin de l'étape 1 (D-160, complément)
- Templates partagés : `glb`, `gltf`, `mview`, `bin`, `ktx2`, `hdr` en fichiers lourds (`sharing.rs`) ;
  `mview`, `bin`, `ktx2`, `hdr` n'étaient jamais repris (traités comme du code). Import depuis un lien :
  `ktx2|hdr|mview` ajoutés à `SCRIPT_ASSETS` (`crawl.rs`).
- Essais ajoutés : routes du canevas `/assets/revel-model.js`, `/assets/revel-3d/three.js`, décodeur Draco
  (`canevas_par_le_protocole`), import d'un GLB, d'une scène `.mview` et d'un `.bin`
  (`medias_importes_et_remplaces`), adresses 3D citées dans un script (`modules_et_fichiers_des_scripts`).
- Essai « import Figma » de l'éditeur (bouton `.import-run` resté désactivé, échecs intermittents sur la
  CI de 8489355 et b299657) : champs ressaisis jusqu'à l'activation du bouton, nombre de reprises affiché
  dans le compte rendu (« saisie reprise N fois ») pour suivre le défaut, cause non trouvée.
- Captures de contrôle du modèle 3D (panneau et canevas, thèmes sombre et clair) : écrites par
  `editor-e2e.mjs` (`modele-3d-dark.png`, `modele-3d-light.png`) ; une CI lancée à la main
  (`workflow_dispatch`) les écrit en base64 dans le journal de la tâche Équivalence (lignes `PNG`/`B64`).
- Scène Marmoset essayée en vrai dans un navigateur du PC : `mview.js` de Revel avec le lecteur officiel et la
  scène publique `https://marmoset.co/wp-content/uploads/viewer/scenes/vivfox.mview` (page de même
  origine) : chargement, démarrage automatique, taille suivie, fond transparent (couleur de l'élément
  visible), démontage et remontage par `RevelMview.refresh` après un changement de réglage. Captures 3D
  relues (thèmes sombre et clair) : CI lancée à la main 41950748804, éditeur 362/362, modèles 26/26.
- Pièges : session du 05/11 sans accès à `static.crates.io`, `static.rust-lang.org` ni aux paquets Ubuntu
  (rien ne se compile dans le conteneur ; la machine Linux du PC a les mêmes limites et 3 Go de mémoire) ;
  fichiers joints de la CI non téléchargeables (stockage Azure bloqué), journaux lisibles par
  `gh api repos/matv-studio/Revel/actions/jobs/<id>/logs`.

## Travail du 04/11/2026 : GitHub Pages, activation (D-161)
- Activation de GitHub Pages après l'envoi : nouvel essai sur une erreur 5xx, message propre à l'étape
  (`error-github-pages`, adresse des réglages Pages), nom exact du dépôt. Essai : faux serveur GitHub
  (`revel-git`, `pages_reessai_apres_erreur_500`).

## Travail du 04/11/2026 : 3D, étape 1 (D-160)
- Visualiseur de modèles 3D (GLB, glTF) : élément `data-revel-base="model"` (préréglage `model`, panneau
  Ajouter › Médias), fermé, avec ses boutons en parties (`data-model-do`). Lecteur
  `crates/revel-render/src/model.js` (source commentée, servie sans commentaires), moteur three.js 0.186.1
  assemblé par `tools/three/` (`npm ci && node build.mjs`, esbuild, `import.meta.url` remplacé par
  `location.href`), rangé dans `crates/revel-render/vendor/three/` avec les décodeurs Draco et Basis et les
  licences. Fichiers du site : `/assets/revel-model.js`, `/assets/revel-3d/…` (seulement si une page a un
  modèle), servis aussi par le canevas (`revel_render::model::file`).
- Réglages (`apps/revel-ui/src/model3d.rs`) : fichier, image d'attente, caméra chiffrée ou réglée au glisser
  dans le canevas (« Tourner » puis « Prendre la vue » : messages `model-orbit`, `model-view` → `model_view`),
  caméra du fichier, interaction, déplacement, rotation automatique, éclairage (studio, simple, HDR),
  exposition, ombre, fond, vue, animation du fichier (noms relevés par le canevas : `model_info`), boutons
  (`revel_edit::make::model_button_command`, annulable).
- Scène Marmoset `data-mview` (préréglage `mview`) : lecteur officiel chargé depuis viewer.marmoset.co,
  `/assets/revel-mview.js` ; essayé en vrai le 05/11 (voir plus haut).
- Nouveau type de média `Model` (`.glb`, `.gltf`, `.mview`) ; `.bin`, `.ktx2`, `.hdr` importables (Autres).
  Adresses `data-model`, `data-lottie`, `data-mview`… préfixées sous un sous-dossier (`rebase.rs`).
- Pièges : un signal partagé par module doit être un `ArcRwSignal` (un `RwSignal` créé dans une vue est
  libéré avec elle : panique « reactive value … disposed ») ; `enableZoom` d'OrbitControls doit être un vrai
  booléen (`undefined` y vaut « permis ») ; vider l'élan amorti avant de poser une vue (`enableDamping` coupé
  le temps d'un `update`) ; un modèle ajouté sans fichier démarre son lecteur quand le fichier arrive
  (`boot`). Canevas : nœuds `data-rv-live` gardés par la mise à jour sur place, états `data-model-state`
  gardés, glisser d'élément coupé dans un modèle en mode « Tourner ».

## Version 0.7.3 (04/11/2026)
Brouillon créé le 04/11 (id 433870719, étiquette `v0.7.3` sur `329479e`, 17 fichiers), à publier par
l'utilisateur. CI : essai d'équivalence (capture de l'accueil à 860 px) en échec une fois, réussi à la relance.
Contenu : D-159 (éléments ajoutés simples, panneau Styles allégé) et son complément : la première valeur
réglée sur un élément sans classe crée une classe comme Webflow, nommée d'après la nature de l'élément
ajouté, et reprend un nom laissé sans élément ni réglage au lieu de le numéroter (`styles::new_class`). Essais :
tests du dépôt et de l'interface, clippy, format, éditeur 358/358, modèles 26/26. Piège : la préversion simulée
`X.Y.Z-beta.1` figure deux fois dans `tools/editor-e2e.mjs` (motif échappé `0\\.7\\.3` et texte de la pastille).
Prévu avec l'intégration 3D : catalogue `matv-studio/revel-templates` alimenté par l'utilisateur seul, envoi de
template par défaut retiré.

## Travail du 29/10/2026 : retours sur la 0.7.2 (D-159)
Retours de l'utilisateur (captures) : élément ajouté invisible (image), panneau Styles chargé (liaison aux infos
du site, sélecteurs de balise, « Contenus… », doublons dans Effets, cadrage en texte libre, glisser sans
valeur), classes créées d'office, éléments construits exposés dans les calques, deux interrupteurs. Choix de
l'utilisateur : « élément unique » (pas composant de bibliothèque), Texte riche et Liste retirés.
- Éléments ajoutés sans classe : allure de Revel par `data-revel-base` (`toolcss.rs`, `BASES`, `:where`, couleurs
  `currentColor`) ; `Preset::finish` remplace les classes des constructions par `data-revel-base` (racine),
  `data-revel-part` (parties), `data-revel-widget` (fermé) ; `Preset::rules` vide hors blocs.
- Fermés : calques (`layers.rs`, `chrome`), clic sur une partie = l'élément (`canvas.js`, `targetOf`), textes
  des parties dans le panneau (`sendTexts`), noms d'après la nature (`names::with_base`), « Décomposer »
  (`widgets.rs`, menus contextuels), interrupteur unique (Commande), filtres (boutons, valeurs, paramètre),
  image de couverture. Feuille `data-revel-tools` remplacée sur place dans le canevas (pas de rechargement).
- Styles : classes en tête, « + » (balises dans son menu), Effets sur une ligne, cadrage et point d'appui en
  X / Y, valeur en direct au glisser (`Sx::live`, `preview_live`, `NumBox` local), information du site en icône,
  rôles dans Paramètres avancés ; Alt+clic, double-clic, Ctrl+clic dans « Aligner » (comme Webflow).
- Canevas : image sans fichier rendue vide (`eval.rs`) et repérée (cadre, icône). Ajouter : recherche.
- Essais : tests du dépôt (406), clippy (espace de travail, interface wasm), format, éditeur 358/358, modèles
  26/26, `tplcmp.sh` : relevé 0, 162 pages identiques ; nouveaux écrans vérifiés dans les deux thèmes.

## Travail du 28/10/2026 au soir, après la 0.7.2
Commit 36360fa : panneau Styles complété (barre de défilement, soulignement : couleur, épaisseur, écart ; masque
`mask-image` avec les calques du fond) ; mise à plat (D-157, complément) : classe d'image écrite par une
expression, classe d'utilisation pour une règle `.contexte .racine` sur la racine d'un composant. Essais :
tests du dépôt (405), clippy (espace de travail et interface wasm), format, éditeur 356/356, modèles 26/26,
relevé des modèles 0 et 162 pages identiques. Nouveaux réglages vérifiés dans les deux thèmes.
- Site matv recréé (`Sites/matv-revel`) mis à plat : réglages en code à 0 ; rendu comparé avant et après
  (132 combinaisons pages × largeurs 1440, 810, 390, 23 écarts tous expliqués : puce d'un `summary` sans
  marque, minutage des apparitions). Original gardé sur le PC dans `site.revel.avant-d157.json`.
- `matv-studio/Portfolio-matv` (public) : projet Revel du site matv poussé en 4 commits (3cd9ab4, ad3e09c,
  1511115, 2366d6e ; un envoi unique de 160 Mo coupait le tunnel du proxy après 183 s).
- `matv-studio/lumen-revel-lab` : `main` remplacé par le site Lumen recréé dans Revel (4be5c7c ; 2582e8d
  remet `maintenance.yml`). Le cobaye des essais et de la CI reste l'ancien site au commit 0dd004c
  (`COBAYE_REF`) : après clonage, `git checkout 0dd004c`.
- Piège : `pkill -f motif` lancé dans une commande qui contient le motif se tue lui-même ; arrêter les ponts
  par `ps aux | awk '/revel canvas-serve/ && !/awk/{print $2}' | xargs -r kill`.

## Version 0.7.2 (28/10/2026)
Commit « Version 0.7.2 » (747f490), README en sections repliables avec captures refaites (f457c89, 1998981),
essais mis à jour (cb3174a ; préversion simulée `0.7.2-beta.1` à changer aussi dans `tools/editor-e2e.mjs` à
chaque version). CI réussie sur cb3174a (flux 40738827029), étiquette `v0.7.2`, brouillon « Revel v0.7.2 »
(id 427064643, 17 fichiers, `latest.json` à 11 cibles, clé EA5F2855415468CD) à publier par l'utilisateur.

## Travail du 28/10/2026 (projet « Sites Webs »), après la 0.7.1
D-155 terminée, D-157 et D-158 ; ligne 8.14 de `docs/ETAPE-8.md` faite.
- D-157 mise à plat des styles (`crates/revel-import/src/flatten/`, `revel flatten`, bouton clé de Classes, outil
  MCP `make_styles_editable`) : faite à chaque import et à la création d'un site depuis un modèle. Modèles :
  1 472 → 0 réglages en code, 162 pages identiques au pixel près (`REVEL_NO_FLATTEN=1` : modèle ou import tel
  qu'écrit, pour comparer). Site Framer d'essai : 833 → 56 points, aucun écart de style calculé à 1440, 1000, 600
  et 390 px sur les trois pages. Blocs `@supports` toujours vrais repris sans condition, replis des navigateurs
  anciens (`display-p3`, `overflow: clip`) retirés, `box-sizing` en double retiré. Panneau : contour, clics, mots
  longs, coupure des mots, cadrage d'une image (`object-position`), remplissage d'un dessin (`fill`), états
  `:focus`, `:disabled`, `.is-open`, `.is-empty`, balises `svg`, `pre`, `code`.
- D-158 horloge (`data-revel-clock`, `crates/revel-render/src/clock.rs`) et toile de pixels
  (`data-revel-pixels`, `pixels.rs`) : Ajouter, réglages dans Styles (`apps/revel-ui/src/livetools.rs`), MCP ;
  import de Framer (« Time & Date », « Pixel Trail ») par `Modules::widgets`.
- Un ajout avec un paragraphe ou un titre sélectionné vient après lui (plus dedans).
- Textes traduits liés à la seule langue (`Ui::ui_lang`, mémo) : changer un autre réglage (synchronisation
  automatique) figeait l'interface ~30 s (chaque texte se réabonnait au signal des réglages, retrait des
  abonnés en temps quadratique ; trouvé par un profil CDP pendant l'essai de l'éditeur).
- Fidélité (après la CI du 28/10 : l'import HTML statique du cobaye perdait des styles) : toutes les pages écrites
  une à une rendues, composants rendus seuls, règles gardées quand un élément non rendu, `hidden`, une animation
  ou une condition non calculée en dépend (D-157). `tools/compare-styles.mjs` : `--ignore-vars`, `--ignore`.
  Cobaye reconstruit 273 → 0 sans écart ; importé en HTML 282 → 166 sans écart.
- Reste sur le site Framer d'essai : survol d'un lien dans un texte riche (`a:hover span`), variantes de bordure
  `[data-border=true]:after` à variables, `h2:not(:first-child)`, `li > ul:nth-child(2)`.
- Pièges : `pgrep -f motif` ou `pkill -f motif` dans une commande se trouvent eux-mêmes (boucle sans fin ou
  shell tué) : attendre un fichier ou un numéro de processus ; supprimer les anciennes versions des
  bibliothèques dans `target/debug/deps` libère ~9 Go (recompilées au besoin).

## Travail du 27/10/2026 depuis l'ancien compte (projet « Sites Webs »), après la 0.7.0
Commits 4ce84f4 (CI réussie) et e1a6b98 ; D-142 à D-150 ; ligne 8.13
de `docs/ETAPE-8.md`.
- D-142 colonnes du CMS réordonnées au glisser, vignettes d'image (chemin au survol) ; D-143 vignettes des sites
  (couleur ou capture de l'accueil, `sitethumb.rs`, `thumb_file`) ; galerie des templates qui défile ; contenus
  sous leur collection dans le plan du site ; transitions de page ajoutées, aperçu lent au survol, icônes
  distinctes ; boutons d'écran de l'aperçu centrés ; aperçu de composant à l'échelle du canevas, isolé.
- D-144 catalogues de l'utilisateur (Réglages + « + » dans Nouveau site) ; D-145 « Modèle des pages » devenu
  une page interne de Revel (`/__revel/template/<id>/`, `TEMPLATE_ENTRY = "__revel-template"`, jamais écrit
  sur disque) qui réunit tous les champs de la collection (`crates/revel-core/src/sample.rs`) ; une liste de
  blocs y reçoit un bloc de chaque sorte (D-150).
- D-146 classes dans les Paramètres avancés (boutons à la charte, retirables, Ctrl+Z) ; D-147 corrections.
- D-148 Paramètres › Général › Tailles (`apps/revel-ui/src/sitesizes.rs`) : variables de taille du site,
  renommées partout (commande `RenameVariable`, `revel-edit/src/variables.rs`), valeur fixe ou fluide
  (min → max). Règle de l'utilisateur : **une variable seulement si elle est partagée ; sinon la classe porte
  la valeur** (les tailles de texte de Lumen ont été remises dans les classes).
- D-149 interrupteur clair / sombre (`crates/revel-render/src/theme.rs`, préréglage `theme_switch`, Ajouter ›
  Interrupteur de thème, option « theme » du réglage d'interrupteur proposée si le site a des couleurs
  sombres) : réécrit les requêtes `prefers-color-scheme` des feuilles avant le premier affichage, choix gardé
  (`localStorage` `rv-theme`), `html[data-revel-scheme]`. **Le site produit par la 0.7.0 n'a pas ce script :
  il faut la version suivante.**
- Règle globale de l'utilisateur (27/10) : animations par les outils de Revel, jamais de code ; un assistant
  (MCP) passe toujours par les outils d'interface qui laissent la main à l'utilisateur, sauf demande contraire.
- Recréation de Lumen refaite (PC de l'ancien compte : `recreation-lumen-interface`, `site.revel.json`) : nouvelle direction
  « Rayonner » (fond papier, panneaux d'encre, en-tête en capsule flottante, accent orange et icônes gardés),
  variante sombre complète, interrupteur dans l'en-tête ; animations par `data-revel-text`,
  `data-revel-appear`, rosace `data-revel-loop`. Composants rendus modifiables depuis la page : Chiffres et
  Clients détachés sur l'accueil et l'agence, CTA à propriétés (titre, accent, aparté, texte, bouton, lien),
  cartes avec valeurs par défaut, `partials/blocks` détaché dans les gabarits projet et article. `check_site`
  : tout éditable.
- Essais : éditeur 348/348, templates 26/26, tests du dépôt, clippy, format.
- Pièges : `revel build` sur Lumen remplit le disque (variantes d'images) : ne pas le lancer ; wasm-bindgen
  tué si des ponts tournent : les arrêter avant `trunk build` ; une image paresseuse d'un cadre hors écran ne se
  charge jamais (cadre dans la vue à opacité 0, images passées en `eager`).
- **Version 0.7.1** (27/10/2026) : commit 88de8d4 « Version 0.7.1 », CI entièrement réussie (flux 40516107297) ;
  étiquette `v0.7.1` (flux « Étiquette » 40522665705) ; brouillon « Revel v0.7.1 » (préversion, id 425599865,
  17 fichiers, `latest.json` 0.7.1 à 11 cibles, clé EA5F2855415468CD), **à publier par l'utilisateur**. Contient
  l'interrupteur clair / sombre du site produit (D-149).
- **Suite du 27/10/2026 au soir, commit de17d53** : D-153 revu (unité « Écran »), D-156 (revue des réglages en
  double ou en code, demandée par l'utilisateur : barre de progression sans variable CSS, couleurs des blocs
  déclarées dans les couleurs du site). Essais : éditeur 356/356, templates 26/26, tests du dépôt, clippy, format.
  Lumen remise sur le PC (accroche en unité « Écran », 42 %).
  - Règle de l'utilisateur : une demande proche d'un réglage existant ou d'une façon native de faire s'intègre à
    ce réglage, et le lui dire (le reprendre si besoin) au lieu d'ajouter un réglage à part.
  - Pièges : disque à ~3 Go libres (supprimer les binaires d'essai anciens de `target/debug/deps` et
    `target/debug/incremental`, essais crate par crate) ; « attribut relié » de l'essai éditeur instable
    (passe à la relance).
- **Suite du 27/10/2026 (après la 0.7.1), commit 2769a9d** : D-151 à D-155, ligne 8.14 de `docs/ETAPE-8.md` (en cours : D-155). Essais : éditeur 355/355, templates 26/26, animations 17/17, tests du dépôt, clippy, format.
  - D-151 relevé des styles (`crates/revel-edit/src/styleaudit.rs`, `editable::audit_all`, `check_site` et
    `revel audit`) : seules les formes du panneau Styles sont admises ; balises dans une classe (pastille
    « Tous les … dans .classe », liste « Contenu… »), puces (`list-style-type`), état « Dans une vidéo lancée » ;
    styles propres aux outils écrits par Revel (`crates/revel-render/src/toolcss.rs`, `:where(...)`) ;
    `<picture style="display:contents">` ; lecteur vidéo qui remplit sa couverture. Recréation de Lumen
    refaite à zéro point (`dossier de travail du chat, `alu-v3.py`` + `alu-v3.css` ; composants « Ligne d'expertise »,
    « Membre de l'équipe » ; variantes Survol des cartes et logos ; variante « Annuel » du chiffre) et remise
    sur le PC (`recreation-lumen-interface/site.revel.json`, exige la version suivante de Revel).
  - D-152 plan du site : parties communes masquées à l'ouverture ; double-clic sur une adresse → contenu du CMS.
  - D-153 texte ajusté à l'écran, **revu** : unité « Écran » de Styles › Texte › Taille (`--revel-fit` dans la
    règle, taille écrite gardée sans script ; `vh` ajoutée aux unités ; `crates/revel-render/src/fit.rs`,
    `FontSize` dans `apps/revel-ui/src/styles/sections.rs`). Le réglage séparé `data-revel-fit` est retiré.
  - D-154 élément à glisser (`actions.js` `drag`, Interactions › Glisser) ; import Framer (`Modules::drag`).
  - D-155 imports sans code (première partie, `crates/revel-import/src/framer_clean.rs`) ; reste à faire :
    styles calculés de chaque élément dans un cadre caché, pour tous les imports ; outils manquants relevés sur
    le site Framer d'essai (horloge, toile à dessiner) ; templates de Revel encore relevés (sélecteurs écrits).
  - Pièges : le pont garde le document en mémoire (relancer le pont après une réécriture de `site.revel.json`) ;
    les images de l'aperçu `/__preview/` sont servies par le canevas (ouvrir le canevas d'abord, `canvas_open`) ;
    dans le canevas, `canvas.js` intercepte le pointeur (essayer le glisser dans l'aperçu) ; `SetAttr` sans valeur
    laisse un attribut booléen (retirer par `RemoveAttr`) ; disque : supprimer `target/debug/incremental`.


## Travail du 26/10/2026 depuis l'ancien compte (projet « Sites Webs »), après la 0.6.9
Commits 933e49c, cd65eca et dd29dda sur `main` ; CI entièrement réussie sur dd29dda (flux 40388623717). Décisions D-126 à D-139 (D-132 à trancher : modèles partagés en ligne) ;
`docs/ETAPE-8.md`, lignes 8.10 et 8.11. À intégrer à la note du projet « Revel » :
- D-126 liens de variantes carré + point ; D-127 sites du compte GitHub (liste, téléchargement, synchroniser).
- D-128 26 modèles de site par métier (`crates/revel-core/templates/`, kit `_kit/`, `build.rs`), galerie dans
  « Nouveau site » ; Médias › images en ligne copiées dans le site (`localize.rs`, `media_online`,
  `media_localize`, outil MCP `copy_online_images`), bandeau discret sous la recherche, retiré une fois fait.
- D-129 panier (`data-revel-cart*`) ; D-130 galerie du CMS ; D-131 volet du CMS réglable, « Modèle des pages ».
- D-133 colonnes du CMS (épingle dans la fiche, menu, largeur) ; D-134 « garder le texte d'origine »
  (Localisation, `Locale.kept`, commande `MarkKept`) ; D-135 contenus sous leur collection (plan du site) ;
  D-136 défilement doux refait ; D-137 Paramètres (fiche Structure + pastille d'environnement en haut à droite,
  Organisation sous « + », Code sous Publication, annuler/rétablir dans la barre du haut) ; D-138 variantes
  de composant (`:hover` réel coupé dans le canevas des composants, `liveOff` de `canvas.js`), aperçu du
  composant seul ou de la page affichée, liens externes de l'aperçu (`_blank` → navigateur, sinon chargés dans
  le cadre ; CSP `frame-src https: http:`) ; D-139 deuxième revue d'ergonomie (reste listé dans D-139).
- Recréation de Lumen mise à D-119 sur le PC de l'ancien compte (composants « Chiffre », « Logo client »,
  « Offre d'emploi » ; site généré identique).
- Essais : éditeur 341/341, modèles (`tools/templates-e2e.mjs`) 20/20, animations 17/17.
- Consigne de l'utilisateur : pas de 0.7.0 avant que tout soit fini (recréation de Lumen comprise : faite).
- Pièges : mémoire limitée à 5,8 Go par commande dans la session : `trunk build` seul, avec
  `CARGO_PROFILE_DEV_DEBUG=0` (sinon rustc tué) ; jamais en parallèle d'un build release. Un moniteur expire
  après 5 min : attendre par `Bash` en arrière-plan avec une boucle `until`.

## Version 0.7.0 (27/10/2026, depuis l'ancien compte, projet « Sites Webs »)
Commits f2e1d7a, 2c2c5a4, ecd2fe9 (« Version 0.7.0 », CI entièrement réussie, flux 40419996924). Étiquette
`v0.7.0` (flux « Étiquette » 40423930294) ; brouillon « Revel v0.7.0 » (préversion, id 424911276, 17 fichiers,
`latest.json` 0.7.0 à 11 cibles, clé EA5F2855415468CD), **à publier par l'utilisateur**.
- D-132 prise : fichier de template (`.revel-template`) et catalogue GitHub (`crates/revel-core/src/sharing.rs`,
  `apps/revel-ui/src/templates.rs`), dans Paramètres du site › Publication › Template ; dépôt du catalogue
  `matv-studio/revel-templates` encore à créer (Réglages › Templates › « Créer un catalogue sur GitHub »).
- D-139 terminée, D-140 (« Nouveau site » compact : Vide, template au hasard, Plus), D-141 (interface en
  15 langues ; ajouter une clé = l'ajouter dans les 15 fichiers `locales/<code>/revel.ftl`).
- Mot « template » gardé en français pour les sites prêts à adapter.

## Compte et emplacements actuels (depuis le 24/10/2026 — prime sur les chemins plus bas)
- Travail repris sur un autre compte Claude, projet claude.ai **« Revel »** (ce chat lui est dédié). Les chats
  et le projet « Sites Webs » de l'ancien compte ne sont pas lisibles d'ici : cette note est le seul relais.
- GitHub relié : **matv-studio** (Revel et lumen-revel-lab en écriture ; `gh api` REST fonctionne).
- Dossier du PC (Windows) : **`<dossier Revel du PC>`** pour tout (installateurs, sites, remises,
  copie de cette note). Contenu trouvé : `revel-app.exe`, `uninstall.exe` (installation de Revel),
  `Projects\Lumen`, `Projects\p3r-deltea-space` (sites de Revel). Rangement de Claude :
  `_Claude\Passation` (cette note), `_Claude\Installateurs`, `_Claude\Livrables`, `_Claude\Captures`.
  Les chemins `<ancien dossier du PC>\…` plus bas concernent l'ancien PC et ne sont plus utilisés.
- Session de code : `Claude-Session: <adresse du chat>`.
- Document d'avancement : créé sur l'ancien compte ; s'il n'est pas lisible, en recréer un dans ce projet.
- Environnement remis en place le 24/10/2026 (dossier de travail `SP=/home/claude/sp`, scripts `verify.sh` et
  `run-e2e-ci.sh` recréés) : Rust 1.99.0 (wasm32, musl), trunk 0.21.14, paquets Tauri, nasm, musl-tools, sshd.
  Vérification complète sur 7712ad1 (0.6.6) : construction de `revel` (18 min sur 2 cœurs) et de l'interface,
  tests Rust tous réussis, essais de l'interface 315/315, animations 17/17, cobaye inchangé. Disque : 22 Go
  utilisés sur environ 44.

## Reprise dans un nouveau chat (à lire en premier)

Premier message conseillé : « Lis claude/revel-etat.md (section Reprise d'abord), remets l'environnement en
place, puis … ». Tout ce qui suit vaut sans être redit ; l'historique complet est plus bas.

Le chat en cours tient cette note à jour à chaque avancée (méthodes, outils, pièges, état) et l'enregistre à trois
endroits : le projet (`claude/revel-etat.md`), le PC (`<dossier Revel du PC>\_Claude\Passation\revel-etat.md`) et le
dépôt (`docs/ETAT.md`, copie publique produite par `python3 tools/etat-public.py <note>` : emplacements du PC et
adresse du chat remplacés ; commit avec le reste du travail). Depuis un autre compte Claude sans accès au projet :
lire `docs/ETAT.md` sur https://github.com/matv-studio/Revel (dépôt public).

### 1. Règles de Claude pour ce projet
**Réponses**
- Ton neutre, technique, direct : ni compliment, ni validation, ni formule d'introduction ; commencer par la
  réponse ou l'action. Plusieurs solutions : les lister avec leurs contreparties, sans en désigner une comme
  « la bonne ».
- Avant tout diagnostic ou conseil technique : 1) vérifier par une recherche web, 2) croiser avec les
  informations et captures fournies, 3) confirmer la cohérence ; seulement ensuite conseiller. Jamais de
  supposition. Sources en fin de réponse.
- En fin de travail : le résultat en quelques lignes, les captures, une suite possible ; pas de récit des étapes.

**Maquette avant code** : aucune fonction d'interface n'est codée avant que l'utilisateur ait vu et validé sa maquette (détail dans « Exigences permanentes »).

**Produit** : voir « Exigences permanentes de l'utilisateur » plus bas. En bref : tout site 100 % éditable depuis
l'interface ; « quand tu te heurtes à une limite, tu crées l'outil » (pour l'utilisateur et pour un LLM par le
MCP) ; ergonomie primordiale ; aucune phrase d'explication visible (info-bulles) ; code couleur de Webflow ;
chaque écran vérifié dans les deux thèmes ; deux fonctions distinctes = deux outils distincts.

**Dépôt et versions**
- Travail directement sur `main` (ni branche ni demande de fusion).
- Auteur : `matv-studio <285979032+matv-studio@users.noreply.github.com>` (`git config user.name/user.email`
  à régler dans chaque nouvelle copie), jamais l'adresse de l'agence.
- Message de commit en français : titre court, corps en phrases citant les D-xxx ; dernières lignes :
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>` puis `Claude-Session: <adresse du chat>` (donnée
  par le rappel système du nouveau chat ; elle change d'un chat à l'autre).
- Étiquettes uniquement par le flux `tag.yml`, lancé juste après l'envoi (le flux refuse un commit dont
  `.github/workflows/` diffère de `main`). L'envoi direct d'étiquette est refusé (403).
- **Jamais de publication de version** : Claude crée le brouillon (flux « Installateurs »), l'utilisateur le
  publie. Anciens brouillons gardés. Réglages persistants (secrets, clés, réglages du dépôt) : jamais par Claude.
- API GraphQL de GitHub refusée depuis la session : `gh api` (REST) uniquement.
- Ne pas relancer la construction npm complète de p3r sans accord.
- Chaque fonction livrée : décision D-xxx dans `docs/DECISIONS.md`, ligne dans `docs/ETAPE-N.md`, textes FR et
  EN (`crates/revel-i18n/locales/{fr,en}/revel.ftl`), essais dans `tools/editor-e2e.mjs`, captures dans les deux
  thèmes envoyées à l'utilisateur, puis cette note et le document d'avancement mis à jour.
- Une demande ajoutée en cours de route (« once finished, also run a new build ») entre dans la liste des tâches.

**Économie de contexte** (coût de chaque échange) : sorties de commandes filtrées (`tail`, `grep`, journaux
écrits dans des fichiers), pas de lecture intégrale des gros fichiers, journaux de CI et recherches bavardes
confiés à un sous-agent, pas de pause de plus d'une heure en plein travail (le cache expire).

### 2. Outils de Claude utilisés
| Outil | Usage pour Revel |
|---|---|
| Bash | cargo, trunk, node et Playwright, git, gh. Commandes longues en arrière-plan ; attente par Monitor (boucle `until`), jamais de `sleep` au premier plan. |
| Read, Edit, Write, Grep, Glob | Fichiers du dépôt (Edit plutôt que des scripts Python : `cargo fmt` déplace le texte). |
| Projects | `project_read` / `project_write` de `claude/revel-etat.md` (cette note) ; copie de travail locale, réécrite en entier. |
| Claude Docs | Document d'avancement « Revel — avancement du projet » (adresse plus bas) : charger la compétence `docs`, puis `guide`, `read`, `update` d'une ligne par sous-étape. |
| WebSearch, WebFetch | Vérification avant tout conseil ; documentation des outils imités (Webflow, Figma, Framer, hébergeurs). |
| SendUserFile | Captures et fichiers remis à l'utilisateur. |
| TaskCreate, TaskUpdate | Liste des tâches de tout travail en plusieurs étapes ; dernière tâche : la vérification. |
| Agent | Relecture indépendante des travaux à fort enjeu ; journaux de CI et recherches longues. |
| add_repo, register_repo_root | Rattacher les dépôts à une nouvelle session (section 3). |
| conversation_search, read_conversation | Retrouver un détail d'un chat précédent (coûte des jetons : cette note d'abord). |
| Outils de l'ordinateur (remote-devices) | Seulement si l'app de bureau est reliée : copie du PC `<ancien dossier du PC>\revel`, remises dans `<ancien dossier du PC>\…` ; shell Linux dans une machine virtuelle (`$HOME/mnt/<dossier>`), binaires pour elle compilés en musl. |

Connecteurs sans usage pour Revel (Higgsfield, Higgsfield Bridge, Webflow) : peuvent rester « À la demande ».

### 3. Remettre l'environnement en place (nouvelle session)
1. `add_repo` `matv-studio/Revel` (accès push) et `matv-studio/lumen-revel-lab` (lecture, le cobaye) ;
   cloner dans `/home/claude/revel` et `/home/claude/lumen-revel-lab` ; `register_repo_root` ; régler
   l'auteur (section 1).
2. Rust : `rustup toolchain install` dans le dépôt (`rust-toolchain.toml` : 1.99.0, wasm32) ;
   `rustup target add x86_64-unknown-linux-musl` pour la machine reliée. trunk 0.21.14 :
   `cargo install trunk --locked` s'il manque.
3. Paquets système : ceux de l'étape « Dépendances système de Tauri » de `.github/workflows/ci.yml`
   (`libwebkit2gtk-4.1-dev build-essential libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`),
   plus `nasm` (AVIF), `openssh-server` (SFTP), `musl-tools`.
4. Playwright et Chromium déjà présents : `NODE_PATH=/usr/local/lib/node_modules_global`, navigateur dans
   `/opt/pw-browsers` ; ne pas lancer `playwright install`.
5. Serveur SFTP d'essai (comme la tâche `sftp` de la CI) : utilisateur `revelsftp` (mot de passe d'essai
   `essai-sftp-7Qk2`), `sshd` sur 127.0.0.1:2222 (`HostKey`, `PasswordAuthentication yes`, `Subsystem sftp
   /usr/lib/openssh/sftp-server`). **Créer `/home/revelsftp/www`** (`install -d -o revelsftp -g revelsftp`) :
   sans dossier web connu, `connexion_d_essai_et_controles` échoue (`suggested` vide ; constaté le 24/10/2026).
   Configuration et clé de cette session : `/home/claude/sp/sshd/`.
6. Construire : `CARGO_INCREMENTAL=0 cargo build --release -p revel-cli` (→ `target/release/revel`) et
   `cd apps/revel-ui && trunk build` (→ `dist/`). L'interface est un espace de travail à part
   (`apps/revel-ui/Cargo.lock`, `apps/revel-ui/target`).

### 4. Scripts de vérification (à recréer dans le dossier de travail du chat)
`SP` = dossier de travail temporaire du chat. Essais attendus : 315/315 ou plus.

`run-e2e-ci.sh` (essais de l'éditeur, comme la CI) :
```bash
#!/bin/bash
SP=<dossier de travail>
pgrep -x revel | xargs -r kill; sleep 0.5
rm -rf $SP/cobaye-essai; mkdir -p $SP/cobaye-essai
# Copie sans .git (le dépôt local du cobaye est superficiel) :
tar --exclude=./node_modules --exclude=./_site --exclude=./.git -C /home/claude/lumen-revel-lab -cf - . | tar -C $SP/cobaye-essai -xf -
(REVEL_MCP_TOKEN=essai-e2e-0123456789abcdef0123456789abcdef REVEL_MODELS=/nonexistent /home/claude/revel/target/release/revel canvas-serve $SP/cobaye-essai --port 8162 --bridge --mcp-port 8163 > $SP/pont.log 2>&1 &)
(cd /home/claude/revel/apps/revel-ui/dist && python3 -m http.server 8170 --bind 127.0.0.1 > /dev/null 2>&1 &)
sleep 2
cd /home/claude/revel
REVEL_E2E_MCP=http://127.0.0.1:8163/mcp REVEL_MCP_TOKEN=essai-e2e-0123456789abcdef0123456789abcdef NODE_PATH=/usr/local/lib/node_modules_global timeout 900 node tools/editor-e2e.mjs http://127.0.0.1:8170 http://127.0.0.1:8162 $SP/e2e-shots $SP/cobaye-essai
code=$?
# Les essais annulent tout : la copie doit rester identique au cobaye.
cmp /home/claude/lumen-revel-lab/site.revel.json $SP/cobaye-essai/site.revel.json && echo "DOC IDENTIQUE"
diff -rq /home/claude/lumen-revel-lab/src $SP/cobaye-essai/src && echo "SRC IDENTIQUE"
cmp /home/claude/lumen-revel-lab/.pages.yml $SP/cobaye-essai/.pages.yml && echo "PAGES.YML IDENTIQUE"
exit $code
```

`verify.sh` (tout ce que contrôle la CI, avant chaque envoi) :
```bash
#!/bin/bash
SP=<dossier de travail>
cd /home/claude/revel
export CARGO_INCREMENTAL=0
cargo fmt --all && (cd apps/revel-ui && cargo fmt)
cargo clippy -q --workspace --all-targets -- -D warnings 2>&1 | tail -20
cargo test -q --manifest-path apps/revel-ui/Cargo.toml 2>&1 | grep -E "FAILED|panicked" | head -5
(cd apps/revel-ui && cargo clippy -q --target wasm32-unknown-unknown -- -D warnings 2>&1 | tail -20)
REVEL_SFTP_HOST=127.0.0.1 REVEL_SFTP_PORT=2222 REVEL_SFTP_USER=revelsftp REVEL_SFTP_PASSWORD=essai-sftp-7Qk2 REVEL_SFTP_HOME=/home/revelsftp \
  cargo test -q --no-fail-fast --workspace --exclude revel-app > $SP/tests.log 2>&1; echo "tests $?"
grep -E "FAILED|panicked" $SP/tests.log | head -20
(cd apps/revel-ui && trunk build > $SP/trunk.log 2>&1; tail -1 $SP/trunk.log)
cargo build -q --release -p revel-cli 2>&1 | tail -5
bash $SP/run-e2e-ci.sh > $SP/e2e-ci.log 2>&1; echo "e2e $?"
grep -E "essais réussis|IDENTIQUE" $SP/e2e-ci.log; grep -v "^ok " $SP/e2e-ci.log | grep -v IDENTIQUE | head -10
NODE_PATH=/usr/local/lib/node_modules_global timeout 300 node tools/animations-e2e.mjs 2>&1 | tail -3
df -h / | tail -1
```

**Captures d'interface** (deux thèmes) : pont sur une copie du cobaye
(`REVEL_MODELS=/nonexistent target/release/revel canvas-serve <copie> --port 8174 --bridge`) et
`python3 -m http.server 8170` dans `apps/revel-ui/dist` ; script Playwright qui injecte
`apps/revel-ui/dev/mock-tauri.js` (`page.addInitScript`) puis ouvre
`http://127.0.0.1:8170/#lang=fr&theme=dark&accent=8b5cf6&scope=full&bridge=<adresse du pont encodée>`
(`theme=light` pour l'autre thème ; `syncevery=2` : vérification de synchronisation toutes les 2 s ; autres
paramètres lus par `params.get(...)` dans le simulateur). Playwright chargé par
`createRequire('/home/claude/revel/tools/')('playwright')` avec `NODE_PATH` réglé. Toute nouvelle commande Tauri
doit être ajoutée au simulateur (liste des commandes relayées au pont) et à `apps/revel-app/src/lib.rs`.

### 5. Livrer une version
1. Numéro dans : `Cargo.toml` (ligne 9), `apps/revel-ui/Cargo.toml` (ligne 6), `apps/revel-app/tauri.conf.json`,
   `apps/revel-ui/dev/mock-tauri.js` (`app_info`) ; les deux `Cargo.lock` suivent
   à la construction. Commit « Version X.Y.Z », envoi.
2. CI entièrement réussie sur ce commit (suivi : `gh api "repos/matv-studio/Revel/actions/runs?head_sha=<sha>"`).
   Échec connu sans rapport avec le changement : « Équivalence » (vidéo pas encore prête, donnée traduite
   écrite en retard) → relancer les tâches en échec
   (`gh api -X POST repos/matv-studio/Revel/actions/runs/<id>/rerun-failed-jobs`).
3. `gh workflow run release.yml -f plateformes=tous` et `gh workflow run tag.yml -f tag=vX.Y.Z -f sha=<sha>
   -f message="Revel X.Y.Z"`.
4. Vérifier par `gh api repos/matv-studio/Revel/releases` : brouillon « Revel vX.Y.Z » en préversion, 17
   fichiers, `latest.json` à 11 cibles, signatures à la clé EA5F2855415468CD. Prévenir l'utilisateur : à
   publier par lui.
5. Mettre à jour cette note (historique ci-dessous) et le document d'avancement.

### 6. Pièges connus
- Disque : environ 44 Go alloués (`df` trompe : « Avail » à 0 = allocation épuisée). `target/` ≈ 12 Go,
  `apps/revel-ui/target/` ≈ 6 Go. Plantage SIGBUS à l'édition des liens = disque plein : supprimer
  `target/*/incremental`, `target/release/deps`, les dossiers de travail anciens ; `CARGO_INCREMENTAL=0`.
- `pgrep -f` / `pkill -f` avec un motif présent dans la même ligne de commande se trouvent eux-mêmes (shell tué,
  boucle sans fin) : passer par un script, ou `pgrep -x revel`.
- Un redémarrage du conteneur arrête les processus d'arrière-plan (serveurs, boucles d'attente) : les relancer.
- Copie du cobaye sans `.git` (voir le script) ; sinon l'essai « travail à plusieurs » échoue.
- Étiqueter juste après l'envoi, avant toute modification des workflows.
- Essais de l'éditeur : attentes de 40 s pour ce qui dépend du réseau ou d'une minuterie ; un interrupteur se
  clique par son libellé (la poignée intercepte `page.uncheck`).
- Le nom d'auteur des essais Git vient de la configuration (« Claude » possible) : ne pas tester un nom précis.
- Un redémarrage du conteneur arrête sshd et efface `/home/revelsftp/www` : `mkdir -p /run/sshd; sshd -f $SP/sshd/sshd_config`,
  recréer le dossier (sinon 5 essais SFTP échouent).
- Essais de l'éditeur : un nœud inséré par `invoke('edit_apply')` doit porter ses identifiants (sinon il
  ne se sélectionne pas) ; attendre que l'interface ait repris un retrait fait hors d'elle ; un
  interrupteur se clique par son conteneur `.switch` (la case est au-dessus de la poignée).
- Mémoire de la session : 6 Gio par commande (cgroup `claude-code-bash`). Depuis la 1.0.5, `trunk build
  --release` avec le profil du dépôt (LTO complet, une unité) y dépasse cette limite (tué dans « opt
  cgu.0 ») ; vérifier en local avec `CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
  trunk build --release --dist /tmp/dist-thin` (5,5 Go, wasm de 18 Mo) ; la CI construit avec le profil.
- Leptos (tachys 0.2) : pas plus de 26 attributs sur un élément (`not yet implemented: adding more than 26
  attributes`, panique au rendu) ; les `class:` comptent.
- Essais de l'interface : l'API simulée coupe les animations (`window.__REVEL_NO_MOTION__`) ; `motion=1`
  dans l'adresse les remet (`tools/motion-e2e.mjs`).

### 7. Adresses utiles
- Dépôt : https://github.com/matv-studio/Revel ; cobaye : https://github.com/matv-studio/lumen-revel-lab.
- Document d'avancement : https://claude.ai/code/artifact/a810245c-62be-432d-9d9f-23fe88b5a69f.
- Docs du dépôt : `docs/PLAN.md`, `docs/DECISIONS.md` (D-01 à D-108), `docs/ETAPE-1.md` à `docs/ETAPE-8.md`,
  `docs/DESIGN.md`, `docs/ARCHITECTURE.md`, `docs/HEBERGEURS.md`.

## Exigences permanentes de l'utilisateur (interface)
- **Maquette avant code** (règle du 17/11/2026) : pour toute fonction ou tout outil nouveau, ou refait, de
  l'interface, montrer d'abord à l'utilisateur une maquette (capture du panneau ou de l'écran prévu, avec ses
  réglages et leurs noms) et attendre sa correction ou son accord ; rien n'est codé avant. Ses scénarios
  d'usage (« je pose une carte, je change son titre, les autres ne bougent pas ») deviennent les essais de
  bout en bout de la fonction. Un sujet par lot, un lot par chat si le sujet est gros.
- Niveau Webflow, Framer, Figma pour des personnes non techniques ; code couleur de Webflow (bleu réglé ici ou
  propre à la langue, orange hérité, vert composants), étendu à tout élément qu'il rend plus lisible.
- Peu de texte : **aucune phrase d'explication visible** dans une fenêtre, un panneau, une liste ou des réglages
  (rappel insistant du 15/10/2026) ; explications en info-bulle. Onglets texte seul, fonctions prévues visibles
  mais désactivées, panneaux ancrables.
- Principe d'indépendance (D-36) : l'outil le plus complet possible sans dépendre d'un prestataire extérieur ni
  d'une connexion avant la mise en ligne ; public international (pas centré sur le français).
- **Même exigence partout** (15/10/2026) : chaque nouvelle fonction reçoit le même soin d'interface que le reste,
  vérifiée visuellement dans les deux thèmes ; prendre des initiatives de design là où le produit est faible
  (principe 8 de `docs/DESIGN.md`).
- Glissières : très fines (trait sombre 2 px, progression 4 px, poignée verticale 3 × 14 px) ; glissière des
  médias sans progression.
- **Tout site éditable depuis l'interface** (18/10/2026) : site fait dans l'interface, par un assistant (MCP) ou
  importé (Eleventy, HTML, lien, Git construit, Webflow, WordPress, Figma) : calques comme un site fait à la
  main, sans variables ni code. « Quand tu te heurtes à une limite, tu crées l'outil pour qu'un LLM et/ou un
  utilisateur puisse le faire. »
- **Donner la main à l'utilisateur, ergonomie primordiale** (19/10/2026) : ce que l'utilisateur ne peut pas
  modifier facilement, ou qui manque de logique (appariement par position, texte utilisé comme conteneur),
  est repris ; deux fonctions distinctes restent deux outils distincts.

## GitHub
- Claude est relié au compte GitHub **matv-studio**. Le compte Lumen n'est plus utilisé par Claude.
- Auteur des commits : `matv-studio <285979032+matv-studio@users.noreply.github.com>`, jamais l'adresse de l'agence.
- La session Claude ne peut ni pousser/supprimer d'étiquette ou de branche, ni changer les réglages d'un dépôt,
  ni écrire dans les versions : étiquettes par le workflow `tag.yml`, le reste par `maintenance.yml` (les deux dépôts).
  L'API GraphQL de GitHub est refusée depuis la session : `gh api` (REST) pour lire les versions.
- Application OAuth « Revel » (matv-studio) : Client ID `Ov23liuo9dnJsp95C633`, device flow activé (vérifié).
- Adresse du dépôt : https://github.com/matv-studio/Revel.git (copie du PC réglée sur cette adresse).

## Dépôt `matv-studio/Revel` (public depuis le 14/10/2026 ; licence MIT depuis le 23/11/2026, D-192)
- **Étape 2 terminée** : étiquettes `step-2` (075b76f, 0.2.1) puis `step-2.12` (27b4ec2, **0.2.2**), puis 2.13 et
  2.14 (corrections du 15/10/2026).
- **Étape 3 terminée** (plan : `docs/ETAPE-3.md`, version **0.3.0**) : 3.1 contenus du CMS, 3.2 texte riche,
  3.3 champs des collections (D-27), 3.4 pages et référencement (D-32), 3.5 médias, 3.6 composants à propriétés
  (D-34), 3.7 blocs et éléments, 3.8 langues (D-35), 3.8b traduction automatique hors ligne (D-36), 3.9 réglages
  du site (D-37), 3.10 versions et synchronisation GitHub (D-38), 3.11 canevas (D-39 : poignées de taille,
  sélection multiple, palette Ctrl+K, écrans côte à côte affichables ou masquables, cadre étirable sans changer la
  mise en page), 3.12 réglages lisibles (D-40 : titre de l'onglet, menus, contenus mis en avant, image de partage
  et adresse officielle). Commit final 0ff4b16 (correctif : document de l'éditeur relu dès qu'une autre vue le
  modifie). Étiquette `step-3` **non créée** : le workflow `tag.yml` refuse un commit dont `.github/workflows/`
  diffère de main (ci.yml modifié ensuite) ; à créer depuis GitHub, ou `v0.3.0` à la publication du brouillon.
  Leçon : étiqueter juste après l'envoi, avant toute modification des workflows.
- **Étape 4 terminée** (plan : `docs/ETAPE-4.md`, commit 019f027) : 4.1 serveur MCP (D-41 : 18 outils, stdio et
  HTTP local 127.0.0.1 avec clé, protocoles 2025 et 2026-07-28, relais `revel --mcp` vers l'application ouverte),
  4.2 Réglages › Assistants IA (D-42 : interrupteur, port, clé, configurations Claude Desktop, Claude Code,
  ChatGPT · Codex, LM Studio, Open WebUI, dernières actions, signalement dans la barre d'état de l'éditeur),
  4.3 OpenAPI (D-43). **Écartés par l'utilisateur** : accès à distance depuis un assistant web (D-44 : tunnel et
  prestataire refusés ; code retiré, gardé dans l'historique 61d227a) et discussion intégrée (D-45 : on discute
  dans l'application de l'assistant).
- **Étape 5** (plan : `docs/ETAPE-5.md`, mise en ligne directe ; demande du 16/10/2026) : 5.1 bouton « Publier » à
  panneau (D-47 : pages modifiées calculées sur l'ordinateur), 5.2 mise en ligne guidée (D-48 : liste déroulante
  OVHcloud, o2switch, Infomaniak, Hostinger, IONOS, GitHub Pages + bouton « Autre », message de l'hébergeur collé ;
  sources dans `docs/HEBERGEURS.md`), 5.3 connexion d'essai et clé du serveur silencieuse (D-49), 5.4 contrôles
  avant publication (D-50), 5.5 revenir à la publication précédente (D-51), 5.6 GitHub Pages en un clic (D-52 :
  dépôt créé), 5.7 nom de domaine (D-53 : enregistrements, vérification par Revel), 5.8 formulaires par PHP
  (D-54 : `revel-form.php`, bloc « Formulaire », Paramètres › Formulaires). Commits 176c03e, 6aec4a2 (essai
  de l'interface rendu robuste), 95d8bb9 (plan) ; **étape 5 terminée**, CI réussie sur 6aec4a2, étiquette
  `step-5` créée ; copie du PC à jour. Essais de l'interface : 224/224. Essais SFTP réels contre un serveur
  OpenSSH local (utilisateur d'essai `revelsftp`, port 2222, variables `REVEL_SFTP_*`).
- **Installateurs 0.4.0** : brouillon « Revel v0.4.0 » (préversion, id 414705005, sur 5357187 = fin de l'étape 4),
  9 fichiers prêts le 16/10/2026 ; l'utilisateur a été prévenu (à publier par lui).
- **Installateur** (D-46, puis D-79 du 17/10/2026) : **aucune langue de traduction livrée dès la 0.5.1** (décision
  de l'utilisateur) ; toutes se téléchargent depuis Réglages › Traduction automatique. La 0.5.0 livrait encore le
  français.
- Installateurs 0.3.0 : brouillon « Revel v0.3.0 » en préversion créé le 16/10/2026 (version 414531727, sur
  edf719b : étape 3 complète + 4.1 et 4.2), 9 fichiers (Windows .exe et .msi, macOS Intel et Apple Silicon,
  Linux .deb, .rpm, AppImage), à valider et publier par l'utilisateur (l'étiquette v0.3.0 sera créée à la
  publication). Premier lancement (0ff4b16) en échec : commit dont les workflows différaient de main.
- Hors étape : glissières fines, réglage « Étendue de l'accent » (Minimale, Standard, Étendue), code couleur sur les
  choix à boutons et les glissières (commit 73fd8be).
- Derniers commits de l'étape 4 : 0ff4b16 (fin de l'étape 3), 01633a2 (4.1), edf719b (4.2, CI réussie), 5e9896f (4.3),
  61d227a (4.4, retiré ensuite), f5a8b29 et 35f3ead (signalement dans l'éditeur, AppImage), 019f027 (fin de
  l'étape 4).
- Import de sites : Eleventy, HTML statique, lien, Git, Webflow, Figma, WordPress (étape 7) ; chaque import est
  reconstruit dans la forme de l'interface (0.6.2, D-90 ; plus rien dans le code depuis la 0.6.4, D-102).
- Installateurs 0.2.2 (brouillon « Revel v0.2.2 », non signés). Brouillons plus anciens : v0.1.0, v0.2.0, v0.2.1.
  **Tous les anciens brouillons sont gardés** comme historique du développement (décision du 17/10/2026 : ne pas
  les supprimer).
- Installateur Windows sur le PC : `<ancien dossier du PC>\installateurs\Revel_0.2.2_x64-setup.exe`.
- Copie locale : `<ancien dossier du PC>\revel` (suppression de fichiers autorisée pour cette session, pour git).
- Constat sur le `.pages.yml` du site Lumen : tri écrit `view.sort: date` / `order: desc` (ancienne écriture,
  ignorée par Pages CMS actuel) ; pas de `settings.content.merge`. Non modifié. Un design propre y ajoute un
  champ caché `layout` (D-30) ; une première traduction y ajoute l'entrée de la langue (« Projets (EN) », D-35).
- **Étape 6** (17/10/2026, commits 0244295, 1282a4d, 559a32f ; CI entièrement réussie sur 559a32f, y compris l'application sous Windows) : voir le tableau ci-dessous. À faire par l'utilisateur (réglages
  persistants, jamais faits par Claude) : clé des mises à jour (`cargo tauri signer generate`), secret
  `TAURI_SIGNING_PRIVATE_KEY` (+ mot de passe) et variable `TAURI_UPDATER_PUBKEY` ; signature Windows (Azure
  Artifact Signing, 9,99 USD/mois) et macOS (Apple Developer, 99 USD/an) au choix. **17/10/2026 : pas de signature
  pour l'instant** (choix de l'utilisateur ; voies gratuites étudiées dans D-09). Version **0.5.0** (commit
  c295de6), installateurs construits pour tous les systèmes le 17/10/2026 : brouillon « Revel v0.5.0 » (préversion,
  id 415692291, 9 fichiers d'environ 256 à 355 Mo, langue française livrée ; macOS signé ad hoc, Windows non signé ;
  à publier par l'utilisateur s'il le souhaite). Une mise à jour n'est
  proposée qu'une fois la version publiée (ni brouillon ni préversion). Essais de l'interface : 243/243
  (onglets, accordéon, Lottie, actions, transition, aide ajoutés) ; copie du PC à jour.
- **Retours sur la 0.5.0** (17/10/2026, D-78) : canevas mis à jour sur place (sans rejouer les animations),
  ajout au double-clic et conteneur vide montré (icône, 50 px), composant non déplié dans les calques (double-clic :
  son canevas), disposition à la Webflow (Bloc, Flex, Grille, Masqué + flèche ; matrice d'alignement ; grille par
  nombre de pistes ; enfant de grille ou flex), listes déroulantes à la charte (`appearance: base-select`), barres
  de défilement fines, suppression d'un site vers la corbeille, menu du site gardé dans les Réglages, langues
  installées seules (« Plus de langues »). Pile WebAssembly de l'interface portée à 8 Mio (`apps/revel-ui/build.rs`) :
  la construction de développement plantait la page en sélectionnant une grille dans un flex.
  Commit 517828a, CI entièrement réussie ; essais de l'interface 253/253 ; copie du PC à jour.
  Fichiers de la recréation de Lumen remis : `<ancien dossier du PC>\recreation-lumen` (+ .zip).
- **Étape 7 terminée** (17/10/2026, `docs/ETAPE-7.md`, D-80 à D-85, version **0.6.0**, commits 43f67f7,
  07941bb, 21dd2c8 ; essais de l'interface 263/263, animations 17/17) : boîte « Importer » à
  tuiles (Dossier, Lien, Dépôt Git, Figma, WordPress) avec bilan de fin (chiffres repris, points à vérifier,
  « Ouvrir dans l'éditeur »). 7.1 HTML statique (dossier), 7.2 dépôt Git (option 1 : pas de construction), 7.3
  Webflow (export décompressé ; formulaires envoyés par Revel ; CMS par CSV ou API, jeton jamais gardé ; page
  modèle → gabarit), 7.4 import depuis un lien (`revel_import::crawl` : robots.txt et Crawl-delay respectés,
  fichiers des serveurs extérieurs copiés dans `/_externe/`, styles des pages réunis dans `/assets/styles.css`,
  seule voie pour Framer), 7.5 Figma (API REST, jeton personnel gardé dans le trousseau, cadres → pages, flex,
  couleurs du site, composants à propriétés texte, SVG, polices Google copiées), 7.6 WordPress (WXR, modèle
  Blog, `permalink` gardé, images de `/wp-content/uploads/` et de `*.files.wordpress.com`), 7.7 animations
  (apparitions et effets de texte Framer, interactions d'apparition Webflow, AOS → `data-revel-*`). 7.8 :
  portfr et zolt (Framer), techstudio (Webflow), lumen.example (statique), données d'essai des thèmes WordPress
  (ajoutées à la CI) ; écarts < 1,5 % sauf contenus animés ; six défauts trouvés et corrigés. Captures remises :
  `<ancien dossier du PC>\verification-import` (le sous-dossier `outil/` peut être supprimé). Non
  vérifiés sur données réelles : Figma (jeton de l'utilisateur) et CMS Webflow (export payant ou jeton).
  Commandes : `revel import-url`, `revel import-wordpress`, `revel import-figma` (jeton dans `FIGMA_TOKEN`) ;
  programme de vérification `crates/revel-import/examples/verifier.rs` (compilé en musl pour la machine liée).
- **Clés des mises à jour** : ajoutées par l'utilisateur le 17/10/2026. **Installateurs 0.6.0** (17/10/2026,
  commit 21dd2c8, flux « Installateurs » 39057663726 lancé à la main — l'envoi direct d'étiquette est refusé
  (403) ; étiquettes via le flux « Étiquette », `step-7` créée) : brouillon « Revel v0.6.0 » (préversion, id
  415995863), 17 fichiers : .exe/.msi, .dmg ×2, .app.tar.gz ×2, .deb/.rpm/.AppImage, chacun avec sa `.sig`
  (sauf .dmg), et `latest.json` (11 cibles). Tailles 14–20 Mo (AppImage 99 Mo) contre 256–355 Mo en 0.5.0.
  Signature du .deb vérifiée avec la clé publique lue dans le binaire (identifiant EA5F2855415468CD).
  6.6 et 6.9 « Terminée » (doc d'avancement rev 108, commit 6117374, D-77 complétée). Pour qu'une version
  soit proposée en mise à jour : la publier en décochant « préversion » ; 0.5.0 et avant ne se mettent pas
  à jour seules.
- **Préversions (D-86, 17/10/2026)** : Réglages › Mises à jour › « Recevoir les préversions » (désactivé par
  défaut) ; liste publique des versions du dépôt lue (API GitHub), plus haut numéro portant un `latest.json`
  retenu, repli sur l'adresse inscrite. Commits a345982, 6c00d74 (essais 264/264, CI réussie), b5b7a30 (docs).
  Livré dans le **même brouillon 0.6.0** (flux 39066418973, les 17 fichiers remplacés).
- **0.6.0 publiée en préversion** par l'utilisateur le 17/10/2026 (étiquette `v0.6.0` sur b5b7a30 = code de
  6c00d74 + documents : conforme aux installateurs). D-87 (retrait de .msi/.rpm, 5bda7d5) **annulée** à sa
  demande : installateurs de remplacement gardés, `bundle.targets` = "all" (74b8e65). Même commit : README
  réécrit pour qui découvre Revel (captures `docs/captures/editeur.png`, `importer.png`, site de démonstration
  « Atelier Lumière ») ; mises à jour : `ReleaseNotFound` (aucune version publiée hors préversion, l'adresse
  « latest » répond 404) → « Revel est à jour » au lieu de l'erreur anglaise (vaut à partir de la version
  suivante ; dans la 0.6.0, « Rechercher une mise à jour » affiche cette erreur tant qu'aucune version normale
  n'est publiée, sauf avec « Recevoir les préversions » coché).
- **Version 0.6.1** (18/10/2026, demandes du 17/10/2026) : commits ecc26dc (D-88, D-89), 6edaedd (numéro de
  version), 127f4f1 (outil MCP insert_html : pages XML et texte ; mise en forme), eb79cec, 0c1de7a (un compte
  GitHub par personne). CI entièrement réussie sur 0c1de7a (flux 39086056796). D-88 : sites à construire
  construits par Revel sur demande (crate `revel-build` : Node.js LTS et Hugo téléchargés et vérifiés, npm,
  pnpm, Yarn par corepack, 17 outils reconnus) ; « Importer le site publié » ; Réglages › Outils de
  construction ; `revel import-build`. Vérifié sur `deltea/p3r-pause-menu` : 0,0 % d'écart avec
  p3r.deltea.space. D-89 : Paramètres › Versions › Travail à plusieurs (Seul, Dossier partagé = dépôt central
  `<site>.git` sur le NAS, Dépôt en ligne), fusion par endroit du document, « Votre nom » (Réglages ›
  Comptes). Brouillon v0.6.1 (préversion, id 416153491, 17 fichiers, latest.json 0.6.1), étiquette `v0.6.1`
  sur 0c1de7a ; publiée en préversion par l'utilisateur le 18/10/2026.
- **Recréation complète de Lumen** (18/10/2026, demande « moins de 1 % ») : outils de Revel pour
  assistants (MCP insert_html, commandes de l'éditeur) : 10 pages, 4 gabarits, 13 composants, 5 collections,
  438 éléments de style ; 66 pages × 1280/375 px, 0,00 %. Remis sur le PC :
  `<ancien dossier du PC>\recreation-lumen-complete`. Étape 6 passée « Terminée » (rev 120).
- **Version 0.6.2** (18/10/2026 ; demandes : tout site éditable depuis l'interface, imports reconstruits, outils
  manquants créés, p3r en exemple) : commits 41c9252 à 070b1ad (15 commits), D-90 à D-95.
  - Relevé (`revel audit`, outil MCP `check_site`) et reconstruction (`revel rebuild`, automatique à chaque
    import) dans la forme des panneaux, à rendu identique (D-90).
  - Formes ajoutées (D-91) : conditions par clauses (et / ou), propriété « Liste », « Mettre en premier »,
    classe et adresse selon un champ, nombre de valeurs, mise en valeur `*mots*`, filtres de liste,
    consentement aux cookies + GA4, onglets au survol, lecteur vidéo, enfant au hasard, Échap.
  - En-tête écrit par Revel d'après les réglages (D-92 : Paramètres › Référencement, réglages de page et de
    modèle, date de publication, `aria-current`) ; l'en-tête écrit à la main devient ces réglages à la
    reconstruction quand le site produit reste le même.
  - Lumen recréé dans la forme de l'interface (D-93) : script propre retiré, relevé vide, écart visuel
    ≤ 0,02 %.
  - Outils pour sites animés et sonores (D-94, exemple p3r) : ombre du texte, point d'appui, découpe
    (`clip-path`, points du polygone), états « Actif » / « Dans un élément actif » / « Éteint », actions « Jouer
    un son » et « Lancer une musique », interrupteurs Musique/Sons (On/Off), onglets au clavier et sonores,
    animation « Devenu actif », icône par son nom. p3r.deltea.space recréé avec les seuls outils MCP : relevé
    vide, 0,01 % (accueil), 0,2 à 0,34 % (menu).
  - Redirections (D-95) : la liste de Paramètres › Navigation › Redirections n'était qu'enregistrée ; écrite
    désormais (règles `mod_rewrite` dans `.htaccess`, paramètres `?p=12` compris, et page `meta refresh` à
    l'ancienne adresse pour GitHub Pages).
  - Vérifications : import HTML de Lumen relevé 0, 72/72 pages identiques ; WordPress et lien relevé 0 ;
    Eleventy (site cobaye) 359 → 186 points, styles et captures identiques ; essais de l'interface 273/273 ;
    CI entièrement réussie sur 070b1ad (flux 39167444891 ; la comparaison des captures attend désormais la
    première image des vidéos et redemande une image non chargée).
  - Installateurs : flux 39169466396 → brouillon « Revel v0.6.2 » (préversion, id 416737756, cible 070b1ad,
    17 fichiers, `latest.json` 0.6.2 à 11 cibles, signatures .deb et .exe à la clé EA5F2855415468CD).
    Étiquette `v0.6.2` créée sur 070b1ad (flux « Étiquette » 39171637506). Contient le défaut corrigé en
    0.6.3 : ne pas le publier.
  - Copie du PC (`<ancien dossier du PC>\revel`) restée sur 0c1de7a.
- **Version 0.6.3** (19/10/2026, commits 7782627 et 476876e ; D-96 à D-98) :
  - Propriétés du gabarit (D-96) : valeur choisie par chaque page (Paramètres de la page › « Propriétés du
    gabarit » : ajout, nom, retrait), éléments du gabarit reliés depuis Styles, utilisation de composant qui
    reprend une propriété (inversée au besoin). Variables de page lues par le gabarit converties à la
    reconstruction (ex. `hideFooterCta` → interrupteur « Hide footer cta »).
  - Reconstruction étendue (D-97), chaque réécriture gardée seulement si les fichiers produits restent
    identiques : réglages de page tirés des données, plan du site écrit à la main → plan de Revel avec
    « Dates de mise à jour » (nouveau réglage), listes « mis en avant, sinon une liste », contenus choisis dans
    plusieurs collections (liste à plusieurs collections, « + Autre collection » dans le panneau), premier
    contenu d'une liste, contenu relié lu directement, valeur de tableau dans une variable. Utilisation de
    composant : propriété reliée à un champ avec champ de repli et écriture de date, réglable.
  - **Défaut de la 0.6.2 corrigé** (D-98) : la reconstruction (donc chaque import) écrivait les valeurs de la
    production à la place des variables d'environnement : une recette publiée perdait `noindex` et
    `X-Robots-Tag`. Corrigé, vérifié dans chaque environnement, contrôle ajouté à la CI
    (`tools/compare-robots.py`). Conditions sur l'environnement possibles dans l'interface.
  - Site cobaye (Eleventy) : 331 → 63 points dans le code ; styles et captures identiques (13 pages × 1280/375),
    recette identique ; essais de l'interface 280/280.
  - CI entièrement réussie sur e053676 (flux 39184324814). Installateurs : flux 39185822073 → « Revel v0.6.3 »
    (id 416825746, cible e053676, 17 fichiers, clé EA5F2855415468CD), **publiée en préversion par
    l'utilisateur le 19/10/2026**. Étiquette `v0.6.3` sur e053676 (flux « Étiquette » 39187990780).
- **Version 0.6.4** (19/10/2026, commits df8b441 et f3b8528 ; D-99 à D-102) :
  - Média au survol (D-99, demande « deux outils distincts ») : outil à part de la liste de collection qui le
    pilote (élément média `data-revel-hover-media`, éléments survolés réglés dans le panneau, « Affiché dans »,
    bouton pour aller de l'un à l'autre) ; héros de Lumen refait : une vidéo + une liste de contenus choisis.
  - Informations du site (D-100) : Paramètres › Informations du site (valeurs, menus `site.menus.<nom>`)
    reliées aux textes, liens (`mailto:`, `tel:`, plan), images, listes, conditions ; gardées à la reconstruction.
  - Ergonomie (D-101) : un seul choix « Rôle » pour un élément sans rôle (groupé), paires onglet ↔ panneau,
    attributs gérés retirés des « Autres attributs », conteneurs en ligne montrés comme conteneurs (plus de « T »).
  - **7.10 terminée** (D-102) : fichiers du serveur modifiés comme texte avec leurs balises (listés dans Pages,
    relus, texte illisible refusé) ; valeurs reliées des attributs et du style (Inspecteur › Attributs) ;
    écritures du site, valeurs d'un champ liste séparées, texte si vide ; conditions premier/dernier de la liste,
    contenu qui a une page ; `pick_first(…, page.url)`. Reconstruction : choix écrits d'avance, variables de
    composant en propriétés, image par cas, liste de données lue par adresse → collection du CMS (contenus +
    `.pages.yml`), boucles reliées réunies, composants dépliés, listes construites parcourues directement, HTML
    assemblé en éléments. Site cobaye Eleventy : 273 → 0 point ; 13 pages × 1280/375 : 0 écart de styles et de
    captures ; recette identique.
  - Canevas : une page qui ne s'affiche plus après une modification garde la précédente et donne la raison.
  - Essais de l'interface 292/292 (rôle, média au survol, fichier du serveur, attribut relié ajoutés). CI
    entièrement réussie sur f3b8528 (flux 39272772579). Installateurs : flux 39277020774 → brouillon « Revel
    v0.6.4 » (préversion, id 417464049, cible f3b8528, 17 fichiers, `latest.json` 0.6.4 à 11 cibles, signatures
    .deb et .exe à la clé EA5F2855415468CD), **publiée en préversion par l'utilisateur le 19/10/2026**.
    Étiquette `v0.6.4` sur f3b8528 (flux « Étiquette » 39277024864).
  - Recréation de Lumen dans la forme de l'interface (héros, informations du site, menus, collection
    « chiffres », listes « autres projets » où un contenu suggéré reste montré) : 66 pages × 1280/375, aucune
    capture différente ; remise : `<ancien dossier du PC>\recreation-lumen-interface` (exige la 0.6.4 ;
    `manifest.md5` pour vérifier ; le .zip peut être supprimé ; une image SVG reçoit des métadonnées de
    provenance à l'écriture, sans effet sur l'affichage).
  - p3r revu : les `span` qui contiennent des éléments sont dans des boutons (seul contenu valide) ; montrés
    comme conteneurs dans les calques.
- **Après la 0.6.4** (21/10/2026, commit 0b09c57, D-103 à D-105 ; demandes du 19/10/2026) :
  - Plan du site nodal (D-103, 8.2) : onglet « Plan du site » avant les Paramètres ; pages, collections, menus
    et parties communes reliés par leurs liens (`revel_edit::linkmap`) sur un plan infini (glisser, molette,
    Ctrl+molette, F, minicarte) ; nœuds déplacés gardés dans le site (`library.map`, commande
    `set_map_positions`), « Ranger » ; destination d'un lien changée en tirant le bout d'un trait ou par
    « Mener à » ; lien ajouté en tirant le point d'une page (fin de la page) ou d'un menu ; panneau (nom,
    adresse, brouillon, ouvrir, nouvelle page dedans, dupliquer, supprimer, créer la page manquante,
    rediriger, liens entrants et sortants, « Montrer dans l'éditeur ») ; pages sans lien et adresses sans
    page signalées ; Ctrl+Z ; outil MCP `get_site_map`.
  - Paramètres réorganisés (D-104, 8.3) : site et Revel avec un rail ; la rubrique ouverte se raccorde à la
    page comme l'onglet actif (contour, coins incurvés) et liste ses parties (suivies au défilement) ;
    parties en deux colonnes (titre et présentation, réglages) ; partie vide retirée ; flux RSS seulement
    pour les collections qui ont des pages ; informations du site en colonnes alignées.
  - Corrections (D-105) : code de vue affiché à côté des informations du site et des menus (valeur
    d'attribut contenant `>`), calque masqué caché aussitôt dans le canevas, « Vidéo de chaque contenu »
    limitée aux champs qui donnent une vidéo, texte commençant par une lettre accentuée après une balise
    (plantage du rendu d'un fichier du serveur).
  - Essais de l'interface 304/304 ; CI entièrement réussie sur 0b09c57 (flux 39534881260).
  - Leçon : la copie du cobaye pour les essais se fait sans `.git`, comme la CI (le dépôt local du cobaye est
    superficiel et fait échouer l'essai « travail à plusieurs »).
  - Puis (21/10/2026, commit 1fbc3a9, D-106) : profil en haut à droite (photo seule, à la demande de
    l'utilisateur ; fenêtre : photo recadrée et gardée dans les réglages `avatar`, nom, compte GitHub ; sans
    choix : photo et nom du compte GitHub), mêmes réglages dans Réglages › Profil et comptes ; « Revenir à
    <site> » en bouton de la barre (plus dans le menu du site) ; polices dans Paramètres › Général ; tri et
    filtre des médias en listes à la charte (une règle `appearance: none` laissait la liste du système,
    illisible sur thème sombre). Essais 306/306 ; CI entièrement réussie sur 1fbc3a9 (flux 39542544559, après
    relance de « Équivalence » : la vidéo du héros n'était pas encore « prête » à une capture de l'import HTML,
    écart sans rapport avec le changement).
- **Version 0.6.5** (21/10/2026, commit d239941 « Version 0.6.5 » ; contenu : commits 0b09c57 et 1fbc3a9,
  D-103 à D-106) : CI entièrement réussie sur d239941 (flux 39547866464). Installateurs : flux 39550520392 →
  brouillon « Revel v0.6.5 » (préversion, id 419203029, cible d239941, 17 fichiers, `latest.json` 0.6.5 à
  11 cibles, signatures à la clé EA5F2855415468CD), **publiée en préversion par l'utilisateur le 21/10/2026**.
  Étiquette `v0.6.5` sur d239941 (flux « Étiquette » 39550522679).
- **Après la 0.6.5** (21/10/2026, commit fb43fd2, D-107 et D-108, 8.4 ; demandes du 21/10/2026) :
  - Plan du site, groupe « Médias et réseaux » (D-107) : vidéos, sons et réseaux sociaux par plateforme ;
    adresses relevées aussi dans les médias intégrés, les champs et le texte des contenus du CMS et les
    informations du site ; vérifiées par Revel (oEmbed pour YouTube et Vimeo, sinon premier octet ; résultats
    dans `.revel/links.json`, refaits au-delà d'un jour) ; « N adresses à revoir » ; panneau : état, endroits,
    ouvrir, remplacer partout (commande `ReplaceInEntry` dans les contenus : mise en forme gardée) ; outils
    MCP `check_links` et `replace_link`. Corrections : fond de la rubrique active sans parties, « Ranger »
    centré, zoom Alt+molette.
  - Synchronisation automatique du travail à plusieurs (D-108) : vérification toutes les minutes (rien de
    téléchargé), réception à la pause sans créer de version (changements en cours gardés), versions
    enregistrées envoyées aussitôt, Ctrl+Z gardé (étape vérifiée sur une copie, abandonnée si un collègue a
    changé le même endroit), conflit : pause, « Vérifier » / « Plus tard » ; indicateur en haut à droite ;
    interrupteur dans Paramètres › Versions (`auto_sync`, actif par défaut).
  - Essais de l'interface 315/315 ; CI entièrement réussie sur fb43fd2 (flux 39575657729, après relance de
    « Équivalence » : donnée traduite d'une langue pas encore écrite dans le délai de l'essai, sans rapport
    avec le changement ; passée à la relance).
  - Leçons : `pgrep -f`/`pkill -f` dans une commande dont le texte contient le motif se trouve lui-même (tue
    le shell ou boucle sans fin) : passer par un script ; un champ actif qui est une case à cocher n'est pas
    une saisie (sinon la synchronisation automatique attend indéfiniment).
- **Version 0.6.6** (21/10/2026, commit 7712ad1 « Version 0.6.6 » ; contenu : commit fb43fd2, D-107 et D-108) :
  CI entièrement réussie sur 7712ad1 (flux 39581879145). Installateurs : flux 39585580323 → brouillon
  « Revel v0.6.6 » (préversion, id 419444691, cible 7712ad1, 17 fichiers, `latest.json` 0.6.6 à 11 cibles,
  signatures à la clé EA5F2855415468CD), **à publier par l'utilisateur**. Étiquette `v0.6.6` sur 7712ad1 (flux
  « Étiquette » 39585583765).
- Document d'avancement pour non-techniciens : Claude Docs « Revel — avancement du projet »
  (https://claude.ai/code/artifact/a810245c-62be-432d-9d9f-23fe88b5a69f), une ligne par sous-étape (étapes 0 à 7
  terminées, 7.10 comprise depuis la 0.6.4 ; 8.1 « À venir », optionnelle ; 8.2, 8.3 et 8.4 terminées).

- **Site matv (24/10/2026, demande : import Framer réparé puis site recréé)** : https://matv.framer.website/,
  fichiers fournis : `ScrollProgress.tsx`, `Projects.csv` (extension « CMS Export » de Framer), captures.
  - Import Framer réparé (D-109) : modules du site relus (`crates/revel-import/src/framer.rs`, `framer_site.rs`) :
    apparitions, survol, barre de progression, Lenis ; CMS `.framercms` décodé (format binaire gros-boutiste,
    adresse `/modules/`→`/cms/`), collection + gabarit + listes complètes + maçonnerie ; langues (pages `/fr/`
    alignées, paragraphe découpé aux tirets, contenus `content/fr/projects`) ; vidéos locales et `muted` ;
    texte riche du CMS (`rich-text-wrapper` + règles `p.framer-text` étendues).
  - Outils créés (D-110) : défilement doux (Paramètres › Général), barre de progression (Ajouter ; « Suit »
    colonne/page), maçonnerie (bouton de la grille), lecture des vidéos dans l'aperçu (réponses 206).
  - D-111 : navigation qui suit la section (`data-revel-spy`, interrupteur de l'inspecteur), cible
    d'interaction `closest:.classe`, variantes au clic de Framer relues dans le code du composant
    (`framer_jsx.rs`, `framer_click.rs`).
  - D-112 : composants Framer utilisés plusieurs fois → composants Revel avec propriétés
    (`framer_components.rs` ; matv : Stats, Experience, Primary) ; classes `framer-xxxx` renommées d'après
    les calques (`framer_names.rs`, 465 classes) ; maçonnerie « colonnes à tour de rôle » (`order`, ordre de
    Framer) ; défilement doux qui atteint le bas des colonnes ; apparition jouée en fin de colonne ;
    interrupteurs de l'interface cliquables sur la poignée.
  - Mesures (Chromium) : accueil 0,36 % à 1280 px, 0,07 à 1,9 % à 375 px ; cartes « Outils » ouvertes 1,3 à
    2,7 % ; textes visibles identiques (EN) ; FR : seul écart « Lancer un projet » des pages projet (une
    traduction par texte).
  - Outils de mesure : `$SP/tools/` (`reimport.sh`, `serve.cjs` serveur local avec Range, `textdiff.cjs`,
    `scrollshots.cjs`, `dd.cjs` cartes ouvertes, `proj.cjs`).
  - Différence voulue : le site en ligne charge les projets 7 à 10 en arrivant en bas de la colonne
    (pagination de Framer) ; l'import les montre tous d'emblée. Captures en défilement : passer par la
    molette (`wheelshots.cjs`), Lenis remet `scrollTop` à sa valeur.
  - Reprise après limite d'utilisation : demande du 25/10/2026 — programmer une vérification
    (`send_later`, 3 h) qui reprend le travail interrompu et se reprogramme tant qu'il en reste.
  - Pièges : `http.server` de Python ne sert pas les morceaux (vidéos MP4 non lues) ; sshd et le dossier
    `/home/revelsftp/www` disparaissent à un redémarrage du conteneur (relancer `sshd -f $SP/sshd/sshd_config`).
  - **Version 0.6.7** (25/10/2026) : commits e513766, a3e6881, e1fe7c9 « Version 0.6.7 », fab502d
    (maçonnerie suivie dans le canevas, sans écart final), e545702 (outil de comparaison : événement
    `playing` envoyé aux vidéos des deux sites, l'écart « video.hero__video opacity » de « Équivalence »
    venait de là, reproduit 3/3 en local). CI entièrement réussie sur e545702 (flux 40153431527).
    Installateurs : flux 40156222153 → brouillon « Revel v0.6.7 » (préversion, id 423121324, cible
    e545702, 17 fichiers, `latest.json` 0.6.7 à 11 cibles), **à publier par l'utilisateur** ; étiquette
    `v0.6.7` (flux 40156223294). Installateur Windows copié dans `_Claude\Installateurs`.
    `gh workflow run` passe par GraphQL (refusé) : lancer les flux par
    `gh api -X POST repos/matv-studio/Revel/actions/workflows/<fichier>/dispatches -f ref=main -f 'inputs[x]=y'`.
  - Commits e513766 puis a3e6881 sur `main` (D-109 à D-112) ; essais de l'interface 320/320, animations
    17/17 (élément en bas de page ajouté), tests Rust réussis. CI de e513766 : clippy (type complexe,
    corrigé dans a3e6881) et « Équivalence » (opacité de la vidéo du héros à 600 px, écart déjà vu
    passer à la relance).
  - Projet remis : `<dossier Revel du PC>\Projects\matv` (import de matv.framer.website par le code de
    a3e6881, 225 Mo dont 184 Mo de vidéos) ; morceaux de transfert dans
    `_Claude\Livrables\matv-transfert` (supprimables). Transfert vers le PC : `device_commit_files`
    refuse les fichiers de 28 Mo (HTTP 400) ; morceaux de 9 Mo acceptés (`split -b 9M`), puis
    `cat … | tar -x` et `sha256sum -c` dans le shell du PC.

- **Site matv recréé et outils de structure (25/10/2026, 8.6, D-113 à D-117)** — demande : recréer tout matv
  bien organisé (composants pour services, outils, rangs…, classes nommées), gérer les classes, corriger la
  surbrillance du rail des paramètres, créer les outils manquants. Ticker de l'import non converti en
  Défilement et « afficher les 10 projets mais garder le chargement après 6 » : traités dans la recréation,
  l'import Framer n'est plus à retravailler pour l'instant.
  - Rail des paramètres (`site.rs`) : aller à une partie verrouille la surbrillance (`GOTO`) jusqu'à 150 ms
    sans défilement ; plus de va-et-vient.
  - D-113 panneau **Classes** (à droite avec Styles et Interactions ; `apps/revel-ui/src/classes.rs`,
    `crates/revel-edit/src/classes.rs`, `Command::RenameClass`, outils MCP `list_classes`, `rename_class`,
    `remove_class`) ; classes des images (`"classe"` écrite) comprises. Piège : la classe `.classes` existait
    déjà (pastilles de l'inspecteur) → racine du panneau `.class-manager`.
  - D-114 `data-revel-more` (`crates/revel-render/src/more.rs`, champ « Afficher d'abord » de la liste).
  - D-115 Paramètres › Général › Couleurs (`sitecolors.rs`) + bouton lune « Aperçu en mode sombre » (message
    `scheme` du canevas : requêtes `prefers-color-scheme` réécrites dans le cadre).
  - D-116 états `[open]` / `^[open]` (message `state-preview` : le canevas ouvre l'accordéon) ; GIF animés
    servis tels quels (`revel-assets`, `gif_frames`).
  - D-117 site : générateur `$SP/matv/rebuild/gen.py` (copie sur le PC : `_Claude\Livrables\matv-gen.py`) →
    `$SP/matv/rebuild/matv` ; données des outils relevées par `$SP/tools/tools-data.cjs`, traductions
    `$SP/matv/en-fr.json`. Remis dans **`<dossier Revel du PC>\Projects\matv-revel`** (154 Mo ; l'import reste
    dans `Projects\matv`) ; morceaux dans `_Claude\Livrables\matv-revel-transfert` (supprimables).
    Comparaison avec l'import (`$SP/tools/cmp.cjs`, colonnes dépliées) à 1280, 1000 et 375 px, FR et mode
    sombre : rendu identique à quelques pixels près (espacement des cartes Outils régularisé). `revel audit`
    et `check_site` : tout est éditable dans l'interface.
  - Visite de l'éditeur sur le site : `$SP/tools/tour-serve.sh` (pont 8164, MCP 8165) puis `tour.mjs`,
    `tour2.mjs` ; appel MCP en ligne de commande : `$SP/tools/mcp.sh <outil> '<json>'`.
  - Piège : `revel build` écrit son cache d'images dans `<site>/.revel` (79 Mo) : l'exclure des archives.
  - Piège : le shell du PC (`device_bash`) peut répondre « Workspace unavailable » : réessayer.
  - Commits 68c10b5, 5d3e078 (pastilles bordées), 776308c « Version 0.6.8 », 039e650 (essai natif de la
    disposition : `cargo test --manifest-path apps/revel-ui/Cargo.toml`, ajouté à `verify.sh`) ; essais de
    l'interface 326/326, animations 17/17 ; CI entièrement réussie sur 039e650 (flux 40212658729).
    Installateurs 0.6.8 : flux 40215053080 → brouillon « Revel v0.6.8 » (préversion, id 423549259, cible
    039e650, 17 fichiers), **à publier par l'utilisateur** ; installateur Windows copié dans
    `_Claude\Installateurs` (morceaux dans `_morceaux`, supprimables) ; étiquette `v0.6.8`
    sur 039e650 (flux 40215054689). Captures `_Claude\Captures\0.6.8-matv-*` (deux thèmes).

- **Composants à emplacement, CMS réservé aux pages (25/10/2026, 8.7, D-118, D-119)** — règle de
  l'utilisateur : « les composants sont à part du CMS ; le CMS ne sert qu'à construire des pages entières ;
  le contenu se range dans le composant et se remplace par utilisation dans Styles ; les cartes de projets
  lisent la page du projet ; pas de sous-CMS pour contourner ; ne pas répartir sur plusieurs outils ce qu'un
  seul peut faire ».
  - D-118 emplacement : `Node::Use.children` (contenu propre), élément `data-revel-slot` du composant
    (`revel_model::SLOT_ATTR`), rendu `slots_in` dans `eval.rs`, `data-rv-slot-filled` dans le canevas
    (`inOwnSlot` de `canvas.js`), `make::{slot_of, customize_slot, reset_slot, set_slot}`, Styles
    « Contenu » (Modifier ici / Revenir au contenu du composant), interrupteur « Emplacement du contenu »
    dans le composant, calques sous l'utilisation, ajout et dépôt dans l'utilisation, détacher. Cadre d'une
    utilisation calculé sur ses éléments (`instBox` : un `details` fermé gardait la hauteur de son contenu).
  - D-119 : nouvelle collection = collection + modèle + adresse `/<slug>/{{ slug }}/` en une commande
    (`expand` d'une suite simule la création de collection sur sa copie) ; instructions MCP réécrites.
  - Site matv refait : seule la collection `projects` ; Services (points dans l'emplacement), Toolset
    (outils = utilisations de Tool dans l'emplacement), Experience, Rank, Stat placés sur la page avec leurs
    valeurs ; logos dans le Défilement ; sections nommées dans les calques. Rendu comparé : 1280 px hauteur
    3336 contre 3337, FR et sombre identiques à quelques pixels.
  - Pièges : le `revel` de `target/release` doit être reconstruit après un changement de `canvas.js` ou du
    rendu (sinon l'ancien rendu) ; le disque (quota ~44 Go) se remplit vite : supprimer
    `target/debug` et `apps/revel-ui/target/wasm32-unknown-unknown/debug/incremental` (7 Go), lancer avec
    `CARGO_INCREMENTAL=0`.
  - Remis sur le PC : **`<dossier Revel du PC>\Projects\matv-revel`** (version à emplacements) ; ancienne
    version déplacée dans `Projects\_to_delete\matv-revel-v1` (à supprimer par l'utilisateur) ; dossiers de
    transfert `_Claude\Livrables\matv-revel-transfert`, `matv-revel-v2-transfert`, `matv-transfert`
    supprimables. Générateur à jour : `_Claude\Livrables\matv-gen.py`.
  - Essais : e2e 328/328, tests Rust, clippy, fmt. CI de 52fe932 en échec sur « canevas : nouvel onglet »
    (l'essai cliquait le premier interrupteur, désormais celui de l'emplacement) → interrupteur
    `#insp-new-tab` et essai ciblé (d0e8bd3). (0.6.9 ensuite : voir plus bas.)

- **Revue d'ergonomie (25-26/10/2026, 8.8 et 8.9, D-120 à D-125)** — demandes de l'utilisateur : revue complète
  de l'interface, puis réglages de l'éditeur.
  - D-120 classes proposées (`classes::suggest`) et menu d'état selon l'élément (`--rv-states` du canevas) ;
    D-121 flèches entre variantes, variante au clic (`click class:is-<v> self` sur la racine) ; D-122 dossier
    déposé sur l'accueil (WebView2 `postMessageWithAdditionalObjects` → `drops.rs`, ailleurs recherche par nom) ;
    D-123 éléments des outils dans Styles (`items.rs` : défilement, carrousel, onglets `tabs::add_tab`, liens,
    accordéon `name` exclusif) ; D-124 interrupteurs, barre du composant, paramètres sans phrases (ⓘ), noms des
    éléments ajoutés (`names::PRESET_NAMES`), pastilles du gestionnaire de classes.
  - D-125 : interrupteur allumé à poignée verticale + accent ; vignettes continues ; `clamp_non_negative`
    (revel-style) dans `Sx::set_many`/`preview` ; Réglages de Revel › Éditeur (liens `variant_links`
    curve/square/straight, bout `variant_link_end`, familles `palette_hidden`), Couleurs (`ui_colors` : comp,
    set, inherit, auto ; composants violets, traduction cyan), Raccourcis (`shortcuts`, `keys.rs`,
    `Ed::run_action`) ; liens de variantes à la Blender (prises, contour, flèche sur la tangente) ; « Image
    révélée » (`Preset::Reveal`, `data-revel-reveal` fade/wipe/spot, `actions.js`) ; 95 icônes en onglets +
    import SVG (`icons::clean_svg`, `icons::set_icon`) ; `Ed::apply_keep` (ajout sans changer la sélection).
  - CI verte sur ca126e7 (revel-app : `unsafe_code = "deny"` au lieu de `forbid`, autorisé sur `drops::watch` seulement ; essai Figma de l'équivalence instable une fois, relancé).
  - Version 0.6.9 (ed100c0) : installateurs flux 40282598293 → brouillon « Revel v0.6.9 » (préversion, id
    423951337, cible ed100c0, 17 fichiers), **à publier par l'utilisateur** ; étiquette `v0.6.9` (flux
    40282600411) ; CI verte (40282584449). Installateur Windows copié dans `_Claude\Installateurs`
    (`Revel_0.6.9_x64-setup.exe`, SHA-256 d385b6c2…, morceaux dans `_morceaux`, supprimables).
  - Pièges : `pgrep -f` dans une commande Bash qui contient le motif tue le shell (code 144) : lancer depuis
    un script ; WebView2 non vérifiable ici (compile pour Windows dans un crate de contrôle sous /tmp).

| Étape | État |
|---|---|
| 0 | squelette modulaire, CI |
| 1 | projet sur disque, import Eleventy, génération, images AVIF/WebP, aperçu, publication SFTP et GitHub Pages, interface FR/EN |
| 2 | éditeur visuel — **terminée** (0.2.2, puis 2.13 et 2.14) |
| 3 | éditeur complet (CMS, pages, médias, composants, langues, traduction hors ligne, versions, canevas, réglages lisibles) — **terminée** (0.3.0) |
| 4 | assistants IA installés sur l'ordinateur (D-31, D-41 à D-45) — **terminée** ; ni accès à distance ni discussion intégrée |
| 5 | mise en ligne directe (bouton Publier, hébergeurs guidés, contrôles, retour arrière, GitHub Pages, domaine, formulaires) — **terminée** (0.4.0) |
| 6 | animations et interactions, Lottie, mises à jour, signature, documentation, installateur 1.0 — **terminée** (18/10/2026) ; 0.6.2 : outils des sites animés et sonores (D-94) |
| 7 | import depuis d'autres outils — **terminée** (0.6.0) ; 7.9 sites à construire (0.6.1, D-88) ; 7.10 imports reconstruits dans la forme de l'interface (0.6.2 à 0.6.4, D-90 à D-92, D-96 à D-98, D-102) — **terminée** |
| 8 | fonctions optionnelles : 8.1 signature du code (ancienne 6.7, D-09), à venir ; 8.2 plan du site nodal, 8.3 paramètres réorganisés (D-103 à D-106), 8.4 liens externes vérifiés et synchronisation automatique (D-107, D-108), 8.5 import Framer complet et outils de défilement (D-109 à D-112), 8.6 outils de structure et site matv recréé (D-113 à D-117), 8.7 composants à emplacement et CMS réservé aux pages (D-118, D-119), 8.8 revue d'ergonomie (D-120 à D-124), 8.9 réglages de l'éditeur, liens de variantes, image révélée, icônes (D-125) — **faites** |

## `matv-studio/lumen-revel-lab` (public)
Copie du site Lumen servant de cobaye (avec son `.pages.yml`). Copie sur le PC :
`<ancien dossier du PC>\_obso\lumen-revel-lab` (rangée par l'utilisateur ; ses médias ont servi à la
remise de la recréation).

## Décisions
- Prises : D-05 Leptos, D-11 OAuth device flow, D-12 git2, D-13 commandes prêtes pour MCP, D-14 import,
  D-15 direction artistique, D-16 échecs = clés de traduction, D-17 dépôt public, D-18 styles détenus par Revel,
  D-19 textes liés modifiables sur la page et par le CMS, D-20 panneau de styles non technique,
  D-21 espace de travail modulable et code couleur de Webflow, D-22 parcours par vues et canevas comme Figma,
  D-23 un dossier par langue (Webflow), D-24 polices copiées dans le site, D-25 synchronisation GitHub à la
  publication, D-26 aperçu sans génération et export, D-27 schéma des collections dans `.pages.yml` (sans copie),
  D-28 panneau Variables (fermé par défaut), D-29 dossiers de médias et de composants (rangement de l'éditeur),
  D-30 modèle de collection et design propre à un contenu, D-31 étape 4 pour tout assistant IA, D-32 pages
  (référencement, adresses), D-33 étape 7 compatibilité Webflow/Framer/Figma, D-34 composants à propriétés,
  D-35 langues (textes par texte d'origine, données et contenus par dossier, `hreflang`), D-36 indépendance et
  traduction automatique hors ligne, D-37 réglages du site (code personnalisé, polices), D-38 versions du site et synchronisation GitHub, D-39 canevas
  (poignées, sélection multiple, palette, écrans côte à côte, cadre étirable), D-40 réglages lisibles, D-41 serveur MCP, D-42 brancher un assistant,
  D-43 OpenAPI, D-44 pas d'accès à distance, D-45 pas de discussion intégrée, D-46 installateur, D-47 à D-54
  mise en ligne (panneau Publier, hébergeurs guidés, connexion d'essai, contrôles, retour arrière, GitHub Pages,
  domaine, formulaires), D-55 calques et noms simples, D-56 pas d'étape « feuille de style » (gabarit de base,
  fond sombre ou clair), D-57 installation dans « Programmes » et dossier `Projects`, D-58 canevas (marges et
  espacements glissés, largeur du cadre, Ctrl+Espace, double-clic sur un texte de composant), D-59 animations
  prêtes à l'emploi (attributs `data-revel-*`, script du site sans bibliothèque), D-60 à D-73 passe complète
  (espacements, calques lisibles, canevas, composants à variantes, mise en forme dans le texte, réglages ajoutés
  après la recréation), D-74 Lottie, D-75 actions entre éléments, D-76 transitions entre les pages, D-77 mises à jour, D-78 retours sur la 0.5.0, D-79 aucune langue livrée, D-80 import depuis Git, D-81 import depuis un lien,
  D-82 moteurs des outils retirés et animations reprises, D-83 CMS de Webflow, D-84 WordPress, D-85 Figma,
  D-86 préversions, D-87 (annulée), D-88 sites à construire construits par Revel, D-89 travail à plusieurs,
  D-90 tout site éditable depuis l'interface (relevé, reconstruction), D-91 formes de l'interface ajoutées,
  D-92 en-tête écrit d'après les réglages, D-93 Lumen dans la forme de l'interface, D-94 outils des sites
  animés et sonores, D-95 redirections écrites dans le site produit, D-96 propriétés du gabarit,
  D-97 reconstruction étendue, D-98 environnements gardés à la reconstruction, D-99 média au survol,
  D-100 informations du site, D-101 ergonomie (rôles, onglets, conteneurs), D-102 7.10 terminée,
  D-103 plan du site nodal, D-104 paramètres réorganisés, D-105 calque masqué dans le canevas et champs de média,
  D-106 profil, retour au site, polices dans Général, listes des médias.
- Ouvertes : D-07 identifiant d'application, D-09 signature de code (D-08 licence : close par D-192) (options rappelées le
  19/10/2026 : Azure Artifact Signing 9,99 USD/mois pour les organisations de l'UE, certificat OV 150 à 300 USD/an,
  Microsoft Store en MSIX, Apple Developer 99 USD/an ; SmartScreen avertit tant que la réputation n'est pas faite).

Détails : `revel/docs/PLAN.md`, `revel/docs/DECISIONS.md`, `revel/docs/ETAPE-2.md`, `revel/docs/ETAPE-3.md`,
`revel/docs/ETAPE-4.md`, `revel/docs/ETAPE-5.md`, `revel/docs/ETAPE-6.md`, `revel/docs/ETAPE-7.md`, `revel/docs/ETAPE-8.md`, `revel/docs/HEBERGEURS.md`, `revel/docs/DESIGN.md`.
