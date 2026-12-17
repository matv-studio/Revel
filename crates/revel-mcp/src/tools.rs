//! Outils MCP de Revel. Descriptions en anglais (langue la mieux comprise des modèles) ; les
//! textes du site restent dans leur langue. Lecture : site, plan d'une page, nœud, styles,
//! contenus du CMS, page rendue. Écriture : texte, attributs, styles, HTML inséré, nœud retiré,
//! commandes de Revel, champ d'un contenu ; annuler, rétablir. Chaque écriture est une étape
//! d'annulation de Revel.

use crate::{Invoke, failure_text, outline};
use revel_edit::address::{self, Branch, Owner, Parent, Target};
use revel_edit::{Command, EditState};
use revel_model::{Node, Site};
use revel_protocol::{CmsCollection, EditorPageInfo};
use rmcp::handler::server::{router::tool::ToolRouter, wrapper::Parameters};
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    ServerCapabilities, ServerConfig,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer};
use rmcp::{ServerHandler, schemars, tool, tool_handler, tool_router};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

const INSTRUCTIONS: &str = "Revel is a desktop visual website builder. These tools read and edit the website \
currently open in Revel (or the one named by the optional `site` argument, an absolute folder path). Every edit \
is applied with Revel's own commands: it shows up immediately in Revel's editor and the user can undo it \
(`undo`, or Ctrl+Z). Start with `get_site`, then `get_page` (every element with its id #id).\n\n\
BUILD ONLY WHAT THE USER CAN EDIT IN REVEL'S INTERFACE, unless the user explicitly asks otherwise. Always use the \
interface's tools so the user keeps control: the user must be able to change everything you make from the panels \
(Layers, Styles, Interactions, Add, CMS), without code: never write `{% set %}`, computed expressions, filters other \
than those listed here, site scripts, custom code or hand-written CSS animations. Animations, hover effects, \
scroll effects, page transitions and actions use Revel's ready-made interactions (`data-revel-*` attributes set \
with `set_attribute`, the same values as the Interactions panel) and the site settings, never `<script>`, \
`@keyframes` or `transition` rules written by hand. After your changes call `check_site`: it must list no issue for what you \
built; rebuild anything it lists with the forms below. Content that exists in the CMS (titles, dates, clients, \
covers, videos of projects or articles) is read from it with a collection list and fields, never retyped in the \
layers; elements that belong together (an item and its media) are linked by a setting, never by their position.\n\
\n\
WORK LIKE A PROFESSIONAL WEB DESIGNER. Build the site the way a designer who will maintain it for years would, \
in this order, and keep this structure when you edit an existing site:\n\
1. Foundations first. Before any page, set the site's colors, text sizes, spacings and fonts as site variables \
(Settings › Colors and Sizes) and read them everywhere; never repeat a literal color or size in several classes. \
Give the dark values when the site has a dark theme.\n\
2. Components for everything that repeats. Every button and text link, every card, page and section headings \
(eyebrow, title with its accent word, intro text), navigation links, any block used twice or more with the same \
structure is ONE component with properties (text, image, link, switch, list, content) and variants for its \
alternate looks (outline button, reversed card, long title, hover); its own color can come from a content field \
through a bound style variable (`style=\"--accent: {{ brand.data.color }}\"`, rules read `var(--accent)`). Never \
copy the same structure twice: when you are about to build a second similar block, make the component first, then \
place its uses. Header and footer shared by every page go in the site layout (written once, edited from \
Pages › Layouts); make them components too when another layout or page needs them. A component bound to a \
collection item (content property) reads its texts, images and links from the item: never type those values in \
the use, choose the item; a value that must differ on one use is overridden there (CMS fields of the use).\n\
3. Content in the CMS when it has its own pages, is listed in several places or will be edited by someone who \
does not design (projects, articles, products, team, brands): a collection with typed fields, shown by \
collection lists; its card is a component with a content property bound to the collection, so one design \
serves every entry.\n\
4. Revel's tools, never hand-made equivalents. Carousel and gallery, tabs, accordion, navbar, ticker, video \
player, table of contents, list filters, forms, language switch, cookie banner come from `insert_preset`; set \
them through their attributes (the settings of their panel) and leave them closed (`data-revel-widget`): do not \
rebuild their inner structure with plain elements, do not write their script.\n\
5. Clean layers. Semantic tags (`header`, `nav`, `main`, `section`, `footer`; one `h1` per page, headings in \
order), one short readable class per role, no wrapper without a purpose, no class that repeats another one's \
values, names the user understands in the Layers panel.\n\
6. Responsive by breakpoints: the largest screen first, then only what changes on smaller ones; fluid sizes \
with `clamp()`.\n\
7. Accessibility and search: every image has an alternative text, every page a title and a description, links \
are links and buttons are buttons, tools keep their accessible names.\n\
8. Finish with `check_site` (no issue left) and `get_site_map` (no broken link, no orphan page).\n\n\
- Site variables: colors and sizes are CSS variables of `:root` with readable names (`--corail`, `--titre-l`, \
`--espace-section`; Settings › Colors and Sizes), fluid sizes as `clamp(min, fluid, max)`; classes read them \
(`font-size: var(--titre-l)`). Rename one everywhere with `apply_commands` `{\"cmd\": \"rename_variable\", \"from\": \"step-3\", \"to\": \"titre-l\"}`.\n\
- Structure: elements with classes; texts written in the elements (`set_text`); CSS on classes per breakpoint and \
state (`set_styles`, states :hover :active :focus-visible :focus :disabled [aria-current=\"page\"] .is-active [aria-pressed=\"false\"], or \
inside an active element `.is-active .x`); text-shadow, transform-origin, clip-path, outline (width, style, color, offset), \
pointer-events, overflow-wrap, word-break, object-position (images, videos), fill (SVG drawings), scrollbar-width, mask-image (gradients or images, like background layers) and underline color, thickness and offset (text-decoration-color, text-decoration-thickness, text-underline-offset) are panel controls. Prefer `insert_preset` (Add panel) \
for sections, grids, buttons, images, video, video player (YouTube/Vimeo/file with cover), icons, navbar, ticker \
(endless scroll of logos/team), carousel, slideshow, tabs, accordion, list filters, collection list, blocks.\n\
- CMS collections are for content that has its own pages (projects, articles, products: each entry is a page \
built from the collection's template) and the lists that show those pages (cards of the latest projects, read from \
the entries' fields). Fixed blocks of a page, even repeated (services, tools, team members, rankings, logos, stats), \
are NOT collections when they live on one page only: make a component whose properties hold the content (defaults stored in the component) and place \
one use per item, each with its own property values (`args`); when the same items appear on several pages (brands, team), \
make a collection and a component with a content property. Content that differs in structure from one use to the \
other (a card's list of tools, a service's points) goes in the component's slot: an element of the component with the \
`data-revel-slot` attribute; each use gives its own nodes as its `children` (`{\"node\": \"use\", \"component\": \"toolset\", \
\"args\": {…}, \"children\": [ uses of the \"tool\" component … ]}`), otherwise the slot's own content shows.\n\
- Lists of pages: a collection list: `{% for item in \
(collections.<id> | selectattr(\"data.<field>\") | where_contains(\"data.<listfield>\", <value>) | without(page.url) | \
sort(attribute=\"<path>\", reverse=true) | pick_first(<field or [\"slug\",…]>))[:<n>] %}` (each part optional, in this \
order; `collections.<id> | by_slugs([\"a\",\"b\"])` for chosen entries; several collections read one after the other: \
`(collections.<a> + collections.<b>) | by_slugs([…])`; `pick_first(<field>, <n>)` puts the entries named by the field first \
only when they fill the list, otherwise the plain list). Inside: `{{ item.data.<field> }}` alone in an \
element (or with a date format `| date(\"%d.%m.%Y\")`, `| safe` for rich text, `| length` for a count, `| emphasis(\"accent\")` \
for *starred* words), `href=\"{{ item.url }}\"`, images bound to a field. A list field: `{% for v in item.data.<field> %}`, \
a reference list: `{% for r in collections.<id> | by_slugs(item.data.<field>) %}`. In a collection template, \
fields are read without prefix (`{{ title }}`).\n\
- Conditions: `{% if %}` with clauses joined by `and` (or all by `or`): `field`, `not field`, `field == \"v\"`, \
`field != \"v\"`, `\"v\" in field`, `field|length > n`. Classes on a condition: \
`class=\"card{% if item.data.featured %} card--featured{% endif %}\"`; class from a value: `class=\"tag tag--{{ item.data.color }}\"`.\n\
- Values in other attributes (Inspector › Attributes, bound without braces): one value with written text around \
(`aria-label=\"Play {{ item.data.title }}\"`, `href=\"/projets/?expertise={{ slug }}\"`), or written only when filled: \
`aria-label=\"Play the video{% if label %}: {{ label }}{% endif %}\"`; style properties bound to a value: \
`style=\"background-color:{{ item.data.color }}\"`.\n\
- Styles stay editable in the Styles panel: one class or combo class per rule (`.card`, `.card.card--dark`), or a tag \
(`h2`, `p`, `svg`, `pre`, `code`), with at most a panel state (`:hover`, `:active`, `:focus-visible`, `:focus`, `:disabled`, \
`[aria-current=\"page\"]`, `.is-active`, `[open]`, `[aria-pressed=\"false\"]`) or an ancestor state (`.is-active .x`, \
`[open] .x`, `[aria-pressed=\"false\"] .x`, `.is-paused .x`, `.is-playing .x`, `.is-open .x` menu open, `.is-empty .x` cart empty); tags inside a class (`.prose p`, `.title strong`: rich text, emphasized words); \
a hover effect on children is a component variant (Hover variant of the component whose root has class `card`: \
`.card:hover .card__title`); media queries are the site breakpoints only; colors and sizes are site variables on \
`:root` (literal values; dark values in `@media (prefers-color-scheme: dark) { :root {…} }`, never class rules there); \
no `::before`/`::after` (add an element), no `@keyframes` (Revel animations), no selector lists, no custom property \
elsewhere, only properties with a panel control. `check_site` lists what breaks these rules (style_* kinds); \
`make_styles_editable` fixes them with the same rendering. Text \
fitted to the screen is the « Screen » unit of Styles › Text › Size: `--revel-fit: 55` in the rule (the text takes \
55% of the screen height without overflowing its width; keep a `font-size` as the size without script).\n\
- Site information (Settings › Site information: e-mail, phone, address, social links, menus) is shared by every page: \
`{{ site.<key> }}`, `href=\"mailto:{{ site.email }}\"`, `href=\"tel:{{ site.phone | tel }}\"`, \
`href=\"https://maps.google.com/?q={{ site.address | map_query }}\"`, menus `{% for lien in site.menus.<name> %}<a \
href=\"{{ lien.url }}\">{{ lien.label }}</a>{% endfor %}`; set them with `apply_commands` \
`{\"cmd\": \"set_global\", \"path\": [\"site\", \"email\"], \"value\": \"…\"}`.\n\
- Server files (`.htaccess`, `robots.txt`) are text pages edited as text in the page settings; they may contain \
`{{ site.url }}`, `{% if env.staging %}…{% endif %}` (publishing environment) and `{% for e in collections.<id> %}…{% endfor %}`.\n\
- Components: repeated blocks become components with properties (text, image, link, visibility, list, content) that each \
use sets, and a slot (`data-revel-slot`) for per-use content; variants for alternate looks (a custom variant puts the \
class `is-<id>` on the component's root: `.card.is-reversed .card__media`). Content property: `{\"name\": \"project\", \
\"label\": \"Project\", \"type\": \"entry\", \"collection\": \"projects\"}`; the component's elements read the entry's \
fields (`{{ project.data.title }}`, `href=\"{{ project.url }}\"`, images bound to `project.data.cover`); each use \
chooses its entry: `\"args\": {\"project\": \"collections.projects | by_slug(\\\"my-project\\\")\"}`, or the item of the \
collection list around it (`\"args\": {\"project\": \"item\"}`); without a value the first entry shows. A use outside a list \
may also read fields of one chosen entry: `\"args\": {\"title\": \"(collections.brands | by_slug(\\\"acme\\\")).data.title\"}` \
(`.url` for a link; a date format may follow). Single reference: a text or list property with `\"collection\": \"brands\"` \
names an entry of that collection (each use binds it to a reference field: `\"args\": {\"brand\": \"item.data.brand\"}`); \
the component reads the entry with `{% for b in collections.brands | by_slugs(brand) %}` (`{{ b.data.title }}`, \
`style=\"background-color: var(--{{ b.data.slug }})\"`).\n\
- Settings of the tools (attributes, the same as their panel). Carousel (`insert_preset` carousel): images in the \
`data-revel-track` part, or an `{% for image in <list field> %}` inside it; `data-revel-layout=\"mosaic\"` for a grid with \
a « +N » button (`data-revel-slider=\"more=6\"`); `data-revel-controls=\"bottom|top|sides\"`; title, arrows, counter and \
dots are parts shown or hidden with the `hidden` attribute; inline variables `--rv-show` (slides visible), `--rv-gap`, \
`--rv-ratio`, `--rv-radius`, `--rv-cols`; options `autoplay=5 loop drag=off fade=1.4` (`fade`: cross-fade in seconds, slides \
stacked by the tool); dots set with inline variables on the slider: `--rv-dot` (size), `--rv-dot-on` (active width, a pill), \
`--rv-dot-gap`, `--rv-dot-color`, `--rv-dot-on-color` (site colors, `color-mix(in srgb,var(--x) 35%,transparent)` for an \
opacity); the track may sit deeper in the slider (section › media › track). Accordion (`insert_preset` accordion): a \
`data-revel-accordion` group of `<details>` panels; the same `name` on every panel opens one at a time, `open` on the panel \
open at start, `data-revel-icon=\"start\"` puts the icon before the title. Tabs: `start=<n>` in `data-revel-tabs` opens the \
n-th tab first. Navbar: `data-revel-collapse=\"tablet|small|always|never\"` (phones by default) sets when the links fold \
behind the menu button.\n\
- Behaviour without code: `data-revel-on` on the triggering element, `<trigger> <action> <target>` separated by \
`;`: trigger click|hover|scroll:<px>|view|load, action toggle|show|hide|class:<name>|play|dismiss|more|random:<ms>|spin:<deg>, \
target self|parent|next|body|.<class>|closest:.<class> (enclosing element)|#<id> (e.g. `click class:is-active #menu; scroll:40 class:is-active self`, styled with the Active state); \
sound: `hover sound:/media/a.wav~50 self` (several files `a.wav|b.wav`: one at random; `~50` volume %), music on a loop: \
`click music:/media/x.mp3|/media/y.mp3 self` (spaces as %20); music/sound switches: `<button data-revel-switch=\"music|sounds\">` \
with a `data-revel-switch-text=\"On|Off\"` child (insert_preset switch); light/dark switch of the site: \
`<button data-revel-switch=\"theme\">` (insert_preset theme_switch, text child `data-revel-switch-text=\"Dark|Light\"`, \
`aria-pressed=\"true\"` and `.is-active` in dark mode) toggling between the colors of Settings › Colors and their dark \
values (`@media (prefers-color-scheme: dark)` on `:root`), choice kept by the browser, the device theme otherwise. \
Scrolling: smooth scrolling `{\"cmd\": \"set_smooth_scroll\", \"on\": true}`; progress bar insert_preset scroll_progress (`data-revel-progress=\"parent|page\"`, the script sets the width of its children, the fill); masonry grid `data-revel-masonry`; navigation following the visible section `data-revel-spy=\"section\"` (its link to the current `#id` gets `is-active`). \
Live tools (D-158): clock insert_preset clock (`<p data-revel-clock=\"time seconds\">`, its text replaced every second by the visitor's time or date in the page's language; words: `time` (default), `date` or `both`, `seconds`, `12h`, `nominutes`, `weekday`, `year`, `month=long|short|numeric|none`); pixel canvas insert_preset pixels (`data-revel-pixels=\"trail size=20\"` on a block: pixels drawn under the pointer, `trail` fades after `fade=<s>` (1 s), `draw` stays; `size=<px>`, `color=<css color or var(--site-color)>`, `click`: only while pressing). Framer's Time & Date and Pixel Trail components import as these. \
Tabs: `data-revel-tabs` (options `hover`, `keys` for arrows/WASD anywhere, `sound=<url>`) with `data-revel-tab` \
triggers and `data-revel-panel` panels (several series of panels each follow the tabs in order; the active tab and \
filter get the class `is-active`); media on hover (a background video showing the hovered item's video, e.g. a \
hero driven by a list of featured projects): `insert_preset` HoverMedia (`<video muted playsinline loop autoplay \
data-revel-hover-media=\"<name>\">`), and on one element of each list item (its link) `data-revel-media-for=\"<name>\"`, \
`data-revel-media=\"{{ item.data.<video field> }}\"`, optional `data-revel-media-poster=\"{{ item.data.<image field> }}\"` \
(chosen elements outside a list: addresses written in these attributes); the first item shows on load, the shown \
item gets `is-active`, the started video `is-ready`; slider: `data-revel-slider` (`autoplay=5 loop`) with `data-revel-track`, `data-revel-prev`, `data-revel-next`, \
`data-revel-count`; video player: `data-revel-video=\"<url>\"` with a `data-revel-play` cover; list filters: \
`data-revel-filters=\"<url param>\"` group of `data-revel-filter=\"<value>\"` buttons, items `data-revel-tags` \
(`{{ brand }}`, `{{ tags | join(' ') }}`, plus tags added when a Yes/No field or property is on: \
`{{ brand }}{% if event %} brand-event{% endif %}`), \
`data-revel-filter-empty`; search: preset `search`, set up with set_search (scope page|site|list, look \
field|line|pill|window, list and fields, filter buttons); other settings are attributes of the element: \
`data-revel-search-max` (results shown, 8), `-min` (letters before results, 2), `-key` (`k` = Ctrl K, `/`, \
`none`), `-param` (`q`: words kept in the address), `-pages` (`collections:a,b` or `path:/docs/`), `-content` \
(title,headings,text,description,alt), `-options` (sections, excerpt, group, highlight, counts, counter, open), \
`-combine=or` (list: words or filter), `-area` (page: `main`, `body` or `#id`), `-match` (page: case,words,accents), \
`-colors=\"mark:<color>;active:<color>\"` (site colors as `var(--x)` allowed), `-preview` (words searched on the \
canvas only); parts are layers marked `data-revel-part` (field, input, results, group, result, result-title, \
result-excerpt, section, empty, count, prev, next, open, panel) and keep their styles; the result, group and \
section layers are templates repeated by the script; `data-revel-search-skip` keeps an element out of the index \
and of page search; the site index is written per language at publish (`/assets/search-<lang>.json`); cookie consent: `data-revel-consent=\"G-…\"` banner, `data-revel-consent-choice=accept|refuse`, \
`data-revel-consent-open`; forms: `<form data-revel-form=\"contact\">` (sent by e-mail, Settings › Forms). \
Animations: `data-revel-appear|text|hover|press|loop|scroll|active` (e.g. `data-revel-appear=\"up dur=0.8\"`, \
`data-revel-active=\"pop\"` plays when its tab, filter or switch becomes active), \
`data-revel-loop=\"ticker speed=60 pause\"`). Draggable element (mouse or finger): `data-revel-drag` with options \
`axis=x|y`, `bounds` (stays in its container), `momentum` (keeps moving once released), `collide` (draggable \
elements of the same container push each other). Lottie: `data-lottie=\"/media/x.json\"` with `data-lottie-play`. \
3D model (preset `model`, GLB/glTF, three.js hosted with the site): `data-model=\"/media/x.glb\"`, camera \
`data-model-yaw|pitch` (degrees), `data-model-zoom` (100 = whole model framed on every screen size), \
`data-model-target=\"x y z\"` (% of radius), `data-model-fov`, `data-model-camera` (camera of the file), \
`data-model-controls=\"none\"`, `data-model-pan`, `data-model-rotate` (deg/s), `data-model-env` (studio, none, \
/media/x.hdr), `data-model-exposure`, `data-model-shadow` (0-1), `data-model-backdrop` (blur 0-1), \
`data-model-view` (render|albedo|normals|roughness|metalness|wireframe), `data-model-animation`, \
`data-model-loop`, `data-model-speed`, `data-model-poster`; buttons inside: `data-model-do=\"reset|fullscreen|\
rotate|play|view:normals\"`. Same 3D model element in Marmoset format (preset `mview`, one tool in the \
interface, format chosen in its settings): `data-mview=\"/media/x.mview\"`, \
`data-mview-autostart|transparent|noui`, `data-mview-thumbnail`.\n\
- Formatted text (letters styled apart, like in the canvas: select letters, then font, weight, size, color, \
letter spacing, case, highlight, bold, italic, underline, strikethrough, superscript, subscript, link): `set_text` \
with `parts` — plain strings and parts `{\"tag\": \"span\", \"text\": \"…\", \"style\": \"font-size: 56px; color: #c2410c\"}` \
(tags strong, em, u, s, sup, sub, a with href, span, br; `inner: [\"em\"]` nests tags inside a part). A styled part is not a separate layer: it gets its own \
class (`text-span`, `bold-text`…) whose rule holds its CSS, at the base or at `media`; `text_style` makes it follow \
a text style of the site; giving the text again without a part (\"Clear formatting\") removes it and its rule. \
Without the class mode, never style such parts with shared classes.\n\
- Media (images, videos, sounds): an address bound to a CMS field or a property is written whole \
(`src=\"{{ item.data.cover }}\"`, `src=\"{{ item.data.video }}\"` on a `<video>` or `<audio>`); the user sees and \
replaces the real file from the panel, so never copy a field's file into a written address. Images are \
optimised when the site is published (sizes, AVIF and WebP); `data-revel-native` on an image (written `<img>` or \
`{% image %}`) publishes it as is (Styles › Image, lightning switched off); never optimise images by hand. \
Framing without loss: `data-revel-crop=\"<x%> <y%> <zoom> [<radius px>]\"` (Styles › Image › Crop). On click \
(Styles › On click, also Interactions): `data-revel-on=\"click zoom:<zoom|fade|none>:<gallery|one>:<caption+count|caption|count|->:<hex6@opacity|none> self\"` \
enlarges the media in a viewer (gallery: the other enlarged media of the same section), `click open self` opens \
the file; a media in a link follows the link. Video in the page: `<video>` with `controls`, `autoplay` (always \
with `muted` and `playsinline`), `loop`, `muted`, `preload=\"none|metadata|auto\"`, `poster`; a background video \
plays with `autoplay muted loop playsinline` and no `controls`. Player style, on a `<video controls>` or on the \
video player box (`data-revel-video`): `data-revel-skin=\"minimal|cinema\"` (absent: the browser's controls) and \
optional `data-revel-skin-opts=\"accent:#ffffff;bar:#10101099;icons:#ffffff;icon:line|solid;play:round|square|none;\
size:64;shape:pill|square|wide;show:time,volume,fullscreen,speed;hide:2\"` (Styles › Playback › Style and \
Advanced: `accent` colors the progress line, its handle and the focus, `bar` the background behind the controls, \
`icons` the buttons and time; each color is a hex value or a site color `var(--name)`, which follows the site \
and its dark theme); Revel's controls replace the browser's on video files, YouTube and Vimeo keep their own player. A \
file published to GitHub must stay under 100 MB (GitHub refuses larger files): compress long videos first.\n\
- Page settings (title, description, share image, body class, theme, share type, publication date) and site settings (site name, \
icons, organisation, RSS feeds, forms) are settings, not markup: Revel writes the `<head>`. Site icon: an SVG for the \
light theme and one for the dark theme (any proportions) are enough; Revel publishes them as one square SVG \
(`/assets/favicon.svg`) that switches with the browser theme and that Google can show in its results; a PNG \
icon must be square and 48 px or a multiple of 48 (192 px) for Google. Redirections \
(old address, with or without `?parameters`, to a new one) are a site setting: `apply_commands` with \
`{\"cmd\": \"set_redirects\", \"redirects\": [{\"from\": \"/old/\", \"to\": \"/new/\"}]}` (the whole list); Revel writes the \
`.htaccess` rules and a redirect page at the old address. A value that changes from page to page inside a \
layout (header, footer: hide a block, a subtitle) is a layout property: `apply_commands` with \
`{\"cmd\": \"set_layout_fields\", \"id\": \"<layout>\", \"fields\": [{\"name\": \"hideCta\", \"label\": \"Hide the call to action\", \"type\": \"switch\"}]}` \
(types text, image, link, switch), read in the layout like a component property (`{% if not hideCta %}`), each \
page giving its value with `{\"cmd\": \"set_page_prop\", \"page\": \"<page id>\", \"key\": \"hideCta\", \"value\": true}`.\n\
- Site map: `get_site_map` lists every page and link (broken links, orphan pages); fix a broken link by changing \
its `href`, creating the page, or adding a redirect. Addresses of other sites (videos, social networks, external \
links, also in CMS entries and site information): `check_links` tells which still answer, `replace_link` changes \
one everywhere it is used.\n\
Existing sites may still contain {{ expressions }} from data files: read them with `get_data`/`set_data`; CMS entries \
with `list_collections`, `get_entry`, `set_entry_field`. Keep the site's language and tone.";

/// Assistant et outil d'une modification (dernières actions des assistants).
#[derive(Debug, Clone, serde::Serialize)]
struct Via {
    client: String,
    tool: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<String>,
}

tokio::task_local! {
    /// Appel d'outil en cours.
    static VIA: Via;
}

/// Nom de l'assistant : informations du protocole 2026-07-28 (`_meta`), sinon de l'ouverture.
fn client_of(ctx: &RequestContext<RoleServer>) -> String {
    ctx.meta
        .client_info()
        .or_else(|| ctx.peer.peer_info().map(|p| p.client_info.clone()))
        .map(|i| i.title.filter(|t| !t.trim().is_empty()).unwrap_or(i.name))
        .unwrap_or_default()
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CheckLinksArg {
    /// Absolute path of the site folder. Omit to use the site open in Revel.
    #[serde(default)]
    pub site: Option<String>,
    /// Check every address again, even those checked less than a day ago.
    #[serde(default)]
    pub refresh: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ReplaceLinkArg {
    /// Absolute path of the site folder. Omit to use the site open in Revel.
    #[serde(default)]
    pub site: Option<String>,
    /// Address used by the site now (as written, from `check_links` or `get_site_map`).
    pub url: String,
    /// New address.
    pub new_url: String,
}

/// Paramètre commun : site visé.
#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct TemplateArg {
    /// Absolute path of the site folder. Omit to use the site open in Revel.
    #[serde(default)]
    pub site: Option<String>,
    /// Template name shown in the gallery.
    pub name: String,
    /// Gallery category: business, creative, commerce, editorial, food, events, travel, services, education, community or personal.
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    /// License, e.g. "CC-BY-4.0", "CC0-1.0", "MIT".
    #[serde(default)]
    pub license: Option<String>,
    /// Thumbnail: path of an image of the site (`media/...`).
    #[serde(default)]
    pub preview: Option<String>,
    /// `save_as_template`: absolute path of the `.revel-template` file to write.
    #[serde(default)]
    pub dest: Option<String>,
    /// `publish_template`: GitHub catalog repository (`owner/name`).
    #[serde(default)]
    pub repo: Option<String>,
}

impl TemplateArg {
    fn share(&self) -> Value {
        json!({
            "name": self.name,
            "category": self.category.clone().unwrap_or_default(),
            "description": self.description.clone().unwrap_or_default(),
            "author": self.author.clone().unwrap_or_default(),
            "license": self.license.clone().unwrap_or_default(),
            "preview": self.preview,
        })
    }
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SiteArg {
    /// Absolute path of the site folder. Omit to use the site open in Revel.
    #[serde(default)]
    pub site: Option<String>,
}

/// Adresse par défaut d'une page : l'accueil (audit P15).
fn home_url() -> String {
    "/".to_string()
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PageArg {
    /// Page address, e.g. "/" or "/about/". Left out: the home page.
    #[serde(default = "home_url")]
    pub url: String,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NodeArg {
    /// Element id, as listed by get_page (without the #).
    pub id: String,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct RenameClassArg {
    /// Current class name, without the dot (e.g. "card").
    pub from: String,
    /// New class name: letters, digits, dashes, not starting with a digit (e.g. "project-card").
    pub to: String,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ClassArg {
    /// Class name, without the dot.
    pub name: String,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct StylesArg {
    /// Only rules whose selector contains this text (e.g. ".hero"). Omit for all rules (long).
    #[serde(default)]
    pub selector: Option<String>,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SetTextArg {
    /// Element id (its text is replaced; the element must contain only text, or text and
    /// formatting parts when `parts` is given).
    pub id: String,
    /// New text (plain text, no HTML). Ignored when `parts` is given.
    #[serde(default)]
    pub text: String,
    /// Formatted text instead of `text`: plain strings and formatting parts, e.g.
    /// ["Slow ", {"tag": "span", "inner": ["em"], "text": "stories", "style": "color: #c2410c; font-size: 56px"}, ", written on the road."].
    /// A part with `style` gets its own class whose rule holds that CSS (like letters styled in the
    /// canvas); existing parts are matched by `id` (kept with their classes). Part keys: `tag`
    /// (strong, em, u, s, sup, sub, span, a, br, small, mark, code), `text`, `inner` (tags nested
    /// inside, outermost first), `style` (CSS of the part; an empty value removes it), `text_style`
    /// (class of a text style of the site, "" for none), `id`, `class`, `href`, `target`.
    #[serde(default)]
    pub parts: Option<Vec<Value>>,
    /// Breakpoint media for the parts' CSS (e.g. "(max-width: 991px)"); omit for the base.
    #[serde(default)]
    pub media: Option<String>,
    #[serde(default)]
    pub site: Option<String>,
}

/// Piece of a formatted text (`set_text` `parts`): a plain string, or a formatting part (read
/// from JSON values: no nested schema in the tool description).
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum TextPart {
    Text(String),
    Part(FormattedPart),
}

/// Formatting part of a text: `strong`, `em`, `u`, `s`, `sup`, `sub`, `span`, `a`, `br`, `small`,
/// `mark`, `code`.
#[derive(Debug, Deserialize)]
pub struct FormattedPart {
    pub tag: String,
    /// Its text.
    #[serde(default)]
    pub text: Option<String>,
    /// Formatting tags nested inside the part, outermost first (e.g. ["em"] for italic letters
    /// inside a sized span).
    #[serde(default)]
    pub inner: Vec<String>,
    /// Id of an existing part (from get_node) to keep it with its classes.
    #[serde(default)]
    pub id: Option<String>,
    /// CSS of this part only ("font-size: 56px; color: #c2410c"; an empty value removes it).
    #[serde(default)]
    pub style: Option<String>,
    /// Text style class it follows (Settings › Styles, e.g. "ts-heading-1"); "" for none.
    #[serde(default)]
    pub text_style: Option<String>,
    /// Class of a new part.
    #[serde(default)]
    pub class: Option<String>,
    /// Link address and target (tag `a`).
    #[serde(default)]
    pub href: Option<String>,
    #[serde(default)]
    pub target: Option<String>,
}

impl TextPart {
    fn piece(&self) -> revel_edit::inline::Piece {
        use revel_edit::inline::Piece;
        match self {
            TextPart::Text(t) => Piece::Text { text: t.clone() },
            TextPart::Part(p) => {
                let mut children: Vec<Piece> = p
                    .text
                    .iter()
                    .map(|t| Piece::Text { text: t.clone() })
                    .collect();
                for tag in p.inner.iter().rev() {
                    children = vec![Piece::element(&tag.to_ascii_lowercase(), None, children)];
                }
                Piece::Element {
                    tag: p.tag.to_ascii_lowercase(),
                    id: p.id.clone(),
                    class: p.class.clone(),
                    href: p.href.clone(),
                    target: p.target.clone(),
                    css: p.style.clone(),
                    text_style: p.text_style.clone(),
                    children,
                }
            }
        }
    }
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SetAttrsArg {
    /// Element id.
    pub id: String,
    /// Attributes to set; null removes the attribute. Example: {"class": "button button--primary", "href": "/contact/"}.
    pub attributes: BTreeMap<String, Option<String>>,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct FindIconsArg {
    /// Words to look for in icon names, e.g. "arrow right".
    pub query: String,
    /// Library: "revel" (built-in), a suggested library ("Lucide", "Tabler", "Phosphor", "Heroicons",
    /// "Feather") or "owner/repository/folder" of a public GitHub repository of SVG files. Omit to
    /// search Revel and Lucide.
    #[serde(default)]
    pub library: Option<String>,
    #[serde(default)]
    pub site: Option<String>,
}

/// Étape de set_search : commande calculée sur le site à jour.
type SearchStep = Box<dyn Fn(&Site) -> Result<Command, String> + Send + Sync>;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SearchArg {
    /// Element id of the search tool (inserted with insert_preset "search").
    pub id: String,
    /// Where words are searched: "page" (this page, like Ctrl F, previous / next), "site" (pages
    /// indexed at publish, results under the field) or "list" (items of a CMS list of the same
    /// page are hidden as the visitor types). Changing it rebuilds the tool's parts.
    #[serde(default)]
    pub scope: Option<String>,
    /// "field", "line", "pill" or "window" (a button opens a centered window).
    #[serde(default)]
    pub look: Option<String>,
    /// Scope "list": the CMS list searched, by its collection id (first list of the page showing it).
    #[serde(default)]
    pub list_collection: Option<String>,
    /// Scope "list": fields of the items read (e.g. ["title", "summary", "content"]); default title.
    #[serde(default)]
    pub fields: Option<Vec<String>>,
    /// Scope "site": front matter field whose values become filter buttons above the results
    /// (e.g. "category"); "" removes them.
    #[serde(default)]
    pub filter_field: Option<String>,
    /// Scope "list": url parameter of a List filters group of the page to combine with the search
    /// (see list_filters); "" unlinks it.
    #[serde(default)]
    pub filter_group: Option<String>,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SetIconArg {
    /// Element id of the icon (`<svg>`).
    pub id: String,
    /// Icon as returned by find_icons: a Revel name ("etoile") or "library:name"
    /// ("lucide-icons/lucide/icons:arrow-right"). The drawing is copied into the site.
    pub icon: String,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ImportArg {
    /// Where to import from (paths on this computer): a Revel site folder, one or more .html files
    /// or folders of .html files, or a .revel-component file.
    pub from: Vec<String>,
    /// Pages to import (ids or addresses in the source). Leave pages and components empty to list
    /// what the source contains.
    #[serde(default)]
    pub pages: Vec<String>,
    /// Components to import (ids in the source).
    #[serde(default)]
    pub components: Vec<String>,
    /// CMS collections to import from a Revel site (ids in the source), with their entries and
    /// the layout of their pages. With bring, the collections the imported pages read come too.
    #[serde(default)]
    pub collections: Vec<String>,
    /// HTML files become components (their body) instead of pages.
    #[serde(default)]
    pub html_as_components: bool,
    /// Bring what they use: components, the styles of their classes, variables, media files
    /// (default true). Off: components missing from the site are replaced by their content.
    #[serde(default)]
    pub bring: Option<bool>,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ExportComponentsArg {
    /// Component ids to export, with what they use (components, styles, media).
    pub ids: Vec<String>,
    /// File to write (path on this computer); ".revel-component" is added if missing.
    pub dest: String,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SetStylesArg {
    /// Class selector the styles belong to, e.g. ".hero__title" (or a combination ".button.is-large").
    pub selector: String,
    /// CSS properties to set; null removes the property. Example: {"font-size": "48px", "margin-top": null}.
    pub properties: BTreeMap<String, Option<String>>,
    /// Breakpoint id from get_site (e.g. "max-900"); omit for the base (desktop) styles.
    #[serde(default)]
    pub breakpoint: Option<String>,
    /// State, e.g. ":hover", ".is-active" (active tab, filter or switch), "[aria-pressed=\"false\"]"
    /// (switch off); starting with "^", a state of an enclosing element ("^.is-active": inside the
    /// active tab). Omit for the normal state.
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct InsertHtmlArg {
    /// HTML to insert (Nunjucks expressions allowed). Use the site's existing classes when possible.
    pub html: String,
    /// Insert at the end of this element (id).
    #[serde(default)]
    pub inside: Option<String>,
    /// Insert just before this element (id).
    #[serde(default)]
    pub before: Option<String>,
    /// Insert just after this element (id).
    #[serde(default)]
    pub after: Option<String>,
    /// Otherwise: at the end of this page's own content (address, e.g. "/about/").
    #[serde(default)]
    pub page: Option<String>,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct InsertPresetArg {
    /// Element of Revel's Add panel: section, container, heading, paragraph, link, button, image,
    /// list, grid, columns, rich_text, video, icon, embed, lottie, tabs, accordion,
    /// collection_list, prev_next (link to the next or previous item of the page's collection; its list `collections.<c> | neighbor(page, "next")` may be narrowed to the items sharing a field value: `collections.<c> | selectattr("data.<field>", "equalto", "<value>") | neighbor(page, "next")`), locale_switch, navbar, ticker, carousel, slideshow, block_hero,
    /// block_features, block_text_image, block_cta, block_testimonial, block_faq, block_contact,
    /// block_form, video_player, list_filters, consent, switch, theme_switch, scroll_progress,
    /// model (3D, GLB/glTF), mview (Marmoset scene), search (search field: this page, the site or a
    /// CMS list; set up with set_search).
    /// Added elements carry no class: Revel's own look (`data-revel-base`, zero specificity)
    /// until classes are added. Built elements (switch, video_player, tabs, carousel…) are closed
    /// (`data-revel-widget`): one layer, parts marked `data-revel-part`, set from the element;
    /// remove `data-revel-widget` (set_attr / remove) to break it apart.
    pub preset: String,
    /// Default text of the new element (site's language). navbar: "Brand|Menu|Link 1|Link 2|…";
    /// carousel/slideshow: "Slide|Previous|Next"; switch: "Label|On|Off";
    /// theme_switch: "Theme|Dark|Light"; model: "Reset view|Full screen"; icon: icon name
    /// (fleche-droite, chevron-droite, plus, croix, coche, menu, etoile, coeur…).
    #[serde(default)]
    pub text: Option<String>,
    /// Insert at the end of this element (id).
    #[serde(default)]
    pub inside: Option<String>,
    /// Insert just before this element (id).
    #[serde(default)]
    pub before: Option<String>,
    /// Insert just after this element (id).
    #[serde(default)]
    pub after: Option<String>,
    /// Otherwise: at the end of this page's own content (address, e.g. "/about/").
    #[serde(default)]
    pub page: Option<String>,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct LayerArg {
    /// Element id.
    pub id: String,
    /// Layer name shown in Revel's Layers panel (empty: automatic name).
    #[serde(default)]
    pub name: Option<String>,
    /// Hidden layer: not on the published site, hidden on the canvas.
    #[serde(default)]
    pub hidden: Option<bool>,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CommandsArg {
    /// Revel edit commands (JSON objects tagged by "cmd"), applied together as one undo step.
    /// Example: [{"cmd": "set_attr", "at": {"owner": {"kind": "page", "id": "index"}, "node": "abc123"}, "name": "class", "value": "hero"}].
    pub commands: Vec<Value>,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct EntryArg {
    /// Collection id (from list_collections).
    pub collection: String,
    /// Entry file name without extension (from list_collections).
    pub file: String,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct EntryFieldArg {
    /// Collection id (from list_collections).
    pub collection: String,
    /// Entry file name without extension.
    pub file: String,
    /// Front matter field name (e.g. "title"); use "body" for the Markdown text after the front matter.
    pub field: String,
    /// New value (string, number, boolean, list or object as JSON); null removes the field.
    pub value: Value,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct DataArg {
    /// Path in the site's data files, dot-separated, list items by number: "pages.agence.title",
    /// "site.nav.0.label". A shorter path returns the whole object.
    pub path: String,
    #[serde(default)]
    pub site: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SetDataArg {
    /// Path of a text value in the site's data files, e.g. "pages.agence.title".
    pub path: String,
    /// New text (HTML allowed where the page shows it with `| safe`).
    pub value: String,
    #[serde(default)]
    pub site: Option<String>,
}

/// Chemin de données découpé (`pages.agence.values.0.title`).
fn data_path(path: &str) -> Vec<String> {
    path.split('.')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

/// Résultat texte.
fn ok(text: impl Into<String>) -> CallToolResult {
    CallToolResult::success(vec![ContentBlock::text(text.into())])
}

/// Résultat d'erreur (lisible par le modèle).
fn fail(text: impl Into<String>) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(text.into())])
}

/// Adresse d'un nœud (son propriétaire est retrouvé dans le document).
/// Noms des attributs de l'élément `id` (vide : élément introuvable).
fn attr_names(d: &Site, id: &str) -> Vec<String> {
    let mut names = Vec::new();
    for (_, _, body) in d.owners() {
        revel_model::ids::walk(body, &mut |n| {
            if revel_model::ids::node_id(n) == Some(id)
                && let Some(attrs) = n.attrs()
            {
                names = attrs.iter().map(|a| a.name.clone()).collect();
            }
        });
    }
    names
}

fn target_of(d: &Site, id: &str) -> Option<Target> {
    for (kind, owner, body) in d.owners() {
        let mut found = false;
        revel_model::ids::walk(body, &mut |n| {
            found |= revel_model::ids::node_id(n) == Some(id);
        });
        if found {
            let owner = match kind {
                revel_model::ids::OwnerKind::Page => Owner::Page(owner.to_string()),
                revel_model::ids::OwnerKind::Layout => Owner::Layout(owner.to_string()),
                revel_model::ids::OwnerKind::Component => Owner::Component(owner.to_string()),
            };
            return Some(Target {
                owner,
                node: id.to_string(),
            });
        }
    }
    None
}

#[derive(Clone)]
pub struct Revel {
    inv: Arc<dyn Invoke>,
    #[allow(dead_code)]
    tool_router: ToolRouter<Self>,
}

impl Revel {
    pub fn new(inv: Arc<dyn Invoke>) -> Self {
        Self {
            inv,
            tool_router: Self::tool_router(),
        }
    }

    async fn call(
        &self,
        cmd: &str,
        site: &Option<String>,
        mut args: Value,
    ) -> Result<Value, String> {
        if let Some(o) = args.as_object_mut() {
            if let Some(s) = site {
                o.insert("site".into(), Value::String(s.clone()));
            }
            // Modification : assistant et outil transmis (relevés par l'application).
            if crate::activity::WRITES.contains(&cmd)
                && let Ok(v) = VIA.try_with(Via::clone)
            {
                o.insert("via".into(), json!(v));
            }
        }
        self.inv
            .invoke(cmd, args)
            .await
            .map_err(|f| failure_text(&f))
    }

    async fn doc(&self, site: &Option<String>) -> Result<Site, String> {
        let v = self.call("edit_open", site, json!({})).await?;
        serde_json::from_value(v.get("site").cloned().unwrap_or(Value::Null))
            .map_err(|e| e.to_string())
    }

    async fn pages(&self, site: &Option<String>) -> Result<Vec<EditorPageInfo>, String> {
        let v = self.call("edit_pages", site, json!({})).await?;
        serde_json::from_value(v).map_err(|e| e.to_string())
    }

    /// Applique une commande (une étape d'annulation) et décrit le résultat.
    async fn apply(&self, site: &Option<String>, cmd: Command, what: &str) -> CallToolResult {
        let v = match self
            .call(
                "edit_apply",
                site,
                json!({ "command": cmd, "coalesce": false }),
            )
            .await
        {
            Ok(v) => v,
            Err(e) => return fail(e),
        };
        match serde_json::from_value::<EditState>(v) {
            Ok(st) if st.applied.is_some() => ok(format!(
                "{what}. Visible in Revel now; undo with the `undo` tool (revision {}).",
                st.revision
            )),
            Ok(_) => ok("Nothing changed (the value was already set)."),
            Err(e) => fail(e.to_string()),
        }
    }

    /// Emplacement d'insertion : dans un élément, avant ou après lui, ou à la fin d'une page.
    async fn place(
        &self,
        d: &Site,
        site: &Option<String>,
        inside: &Option<String>,
        before: &Option<String>,
        after: &Option<String>,
        page: &Option<String>,
    ) -> Option<(Parent, usize)> {
        if let Some(id) = inside {
            target_of(d, id).and_then(|t| match address::node(d, &t).ok()? {
                Node::Element { children, .. } => {
                    Some((Parent::of(&t, Branch::Children), children.len()))
                }
                _ => None,
            })
        } else if let Some(id) = before.as_ref().or(after.as_ref()) {
            target_of(d, id).and_then(|t| {
                let (p, i) = address::locate(d, &t).ok()?;
                Some((p, if after.is_some() { i + 1 } else { i }))
            })
        } else if let Some(url) = page {
            let pages = self.pages(site).await.unwrap_or_default();
            pages
                .iter()
                .find(|p| &p.url == url)
                .and_then(|p| p.page.clone())
                .and_then(|id| {
                    let n = d.pages.iter().find(|p| p.id == id)?.body.len();
                    Some((Parent::root(Owner::Page(id)), n))
                })
        } else {
            None
        }
    }

    /// Résultat complété des points que l'interface ne sait pas régler, apparus avec la
    /// modification : l'assistant reconstruit avec les outils de l'interface.
    async fn with_audit(
        &self,
        site: &Option<String>,
        before: Vec<revel_edit::editable::Issue>,
        result: CallToolResult,
    ) -> CallToolResult {
        if result.is_error == Some(true) {
            return result;
        }
        let Ok(d) = self.doc(site).await else {
            return result;
        };
        let new: Vec<_> = revel_edit::editable::audit(&d)
            .into_iter()
            .filter(|i| !before.contains(i))
            .collect();
        if new.is_empty() {
            return result;
        }
        let list = new
            .iter()
            .take(20)
            .map(|i| format!("- {} {:?}: {}", i.owner, i.kind, i.detail))
            .collect::<Vec<_>>()
            .join("\n");
        ok(format!(
            "{}\n\nNot editable in Revel's interface (the user cannot change these without code); rebuild them with interface structures — literal text in elements, component properties, collection lists (`insert_preset` CollectionList), interactive presets, `data-revel-*` attributes:\n{list}",
            text_of(&result)
        ))
    }

    async fn collections(&self, site: &Option<String>) -> Result<Vec<CmsCollection>, String> {
        let v = self.call("cms_collections", site, json!({})).await?;
        serde_json::from_value(v).map_err(|e| e.to_string())
    }

    /// Plan du site (D-103), adresses d'autres sites des contenus et des informations comprises
    /// (D-107) : document, informations du site, contenus lus, plan.
    async fn site_map(
        &self,
        site: &Option<String>,
    ) -> Result<
        (
            Site,
            Option<Value>,
            Vec<revel_edit::linkmap::EntryText>,
            revel_edit::linkmap::LinkMap,
        ),
        String,
    > {
        use revel_edit::linkmap::{EntryRef, EntryText};
        let d = self.doc(site).await?;
        // Informations du site (menus) : dans le document, sinon dans le fichier de données.
        let info = match d.data.get(revel_edit::siteinfo::ROOT) {
            Some(v) => Some(v.clone()),
            None => self
                .call(
                    "readable_data",
                    site,
                    json!({ "paths": [[revel_edit::siteinfo::ROOT]], "collections": [] }),
                )
                .await
                .ok()
                .and_then(|v| v.get("values")?.get(0).cloned())
                .filter(|v| !v.is_null()),
        };
        let folders: Vec<(String, String, bool)> = d
            .collections
            .iter()
            .map(|c| (c.folder.clone(), c.id.clone(), c.path.is_some()))
            .collect();
        let cms = self.collections(site).await.unwrap_or_default();
        let mut entries = Vec::new();
        let mut texts = Vec::new();
        for c in cms {
            let known = folders.iter().find(|(f, _, _)| *f == c.folder);
            let id = known.map_or(c.id.clone(), |k| k.1.clone());
            for e in c.entries {
                let title = ["title", "titre", "name", "nom"]
                    .iter()
                    .find_map(|k| e.data.get(*k).and_then(Value::as_str))
                    .unwrap_or(&e.file)
                    .to_string();
                if known.is_some_and(|k| k.2)
                    && let Some(url) = &e.url
                {
                    entries.push(EntryRef {
                        collection: id.clone(),
                        file: e.file.clone(),
                        url: url.clone(),
                        title: title.clone(),
                    });
                }
                texts.push(EntryText {
                    collection: id.clone(),
                    folder: c.folder.clone(),
                    file: e.file,
                    title,
                    data: e.data,
                    body: e.body,
                });
            }
        }
        let map = revel_edit::linkmap::build_with(&d, info.as_ref(), &entries, &texts);
        Ok((d, info, texts, map))
    }
}

/// Adresses d'autres sites du plan (une fois chacune) : adresse, plateforme ou domaine, endroits
/// où elle sert.
fn external_urls(map: &revel_edit::linkmap::LinkMap) -> Vec<(String, String, Vec<String>)> {
    use revel_edit::linkmap::NodeKind;
    let mut out: Vec<(String, String, Vec<String>)> = Vec::new();
    for l in &map.links {
        let Some(n) = map.node(&l.to) else { continue };
        if !matches!(n.kind, NodeKind::External | NodeKind::Media) {
            continue;
        }
        let place = map.node(&l.from).map_or_else(
            || l.from.clone(),
            |f| f.path.clone().unwrap_or_else(|| f.label.clone()),
        );
        match out.iter_mut().find(|(u, _, _)| *u == l.href) {
            Some((_, _, uses)) => {
                if !uses.contains(&place) {
                    uses.push(place);
                }
            }
            None => out.push((l.href.clone(), n.label.clone(), vec![place])),
        }
    }
    out
}

/// Texte par défaut d'un élément du panneau Ajouter, dans la langue du site (celui de
/// l'interface).
fn preset_text(p: revel_edit::make::Preset, locale: &str) -> String {
    use revel_edit::make::Preset as P;
    let key = match p {
        P::Heading => "insert-text-heading",
        P::Paragraph => "insert-text-paragraph",
        P::Link => "insert-text-link",
        P::Button => "insert-text-button",
        P::List => "insert-text-list",
        P::RichText => "insert-text-rich",
        P::Image => "insert-text-image",
        P::Tabs => "insert-text-tabs",
        P::Accordion => "insert-text-accordion",
        P::Navbar => "insert-text-navbar",
        P::Ticker => "insert-text-ticker",
        P::Carousel | P::Slideshow => "insert-text-slider",
        P::VideoPlayer => "insert-text-video-player",
        P::ListFilters => "insert-text-filters",
        P::Consent => "insert-text-consent",
        P::Switch => "insert-text-switch",
        P::Search => "insert-text-search",
        _ => return String::new(),
    };
    revel_i18n::Localizer::new(locale).t(key, &[])
}

/// Arguments d'un outil appelé sans MCP.
fn args_of<T: serde::de::DeserializeOwned>(v: Value) -> Result<Parameters<T>, String> {
    serde_json::from_value(v)
        .map(Parameters)
        .map_err(|e| format!("Arguments not understood: {e}"))
}

impl Revel {
    /// Outil appelé sans MCP (interface HTTP décrite en OpenAPI) : mêmes outils, mêmes résultats,
    /// modifications relevées pour `client`. `None` : outil inconnu.
    pub async fn run(&self, name: &str, args: Value, client: &str) -> Option<CallToolResult> {
        let args = if args.is_null() { json!({}) } else { args };
        let via = Via {
            client: client.to_string(),
            tool: name.to_string(),
            target: ["id", "selector", "path", "url", "page", "file"]
                .iter()
                .find_map(|k| args.get(*k).and_then(Value::as_str).map(str::to_string)),
        };
        macro_rules! go {
            ($f:ident) => {
                match args_of(args) {
                    Ok(a) => self.$f(a).await,
                    Err(e) => fail(e),
                }
            };
        }
        let run = async move {
            Some(match name {
                "get_site" => go!(get_site),
                "get_page" => go!(get_page),
                "get_node" => go!(get_node),
                "get_styles" => go!(get_styles),
                "get_page_html" => go!(get_page_html),
                "set_text" => go!(set_text),
                "set_attributes" => go!(set_attributes),
                "set_styles" => go!(set_styles),
                "insert_html" => go!(insert_html),
                "insert_preset" => go!(insert_preset),
                "set_layer" => go!(set_layer),
                "check_site" => go!(check_site),
                "make_styles_editable" => go!(make_styles_editable),
                "get_site_map" => go!(get_site_map),
                "check_links" => go!(check_links),
                "find_icons" => go!(find_icons),
                "set_icon" => go!(set_icon),
                "set_search" => go!(set_search),
                "import_into_site" => go!(import_into_site),
                "export_components" => go!(export_components),
                "replace_link" => go!(replace_link),
                "remove_node" => go!(remove_node),
                "list_classes" => go!(list_classes),
                "rename_class" => go!(rename_class),
                "remove_class" => go!(remove_class),
                "apply_commands" => go!(apply_commands),
                "undo" => go!(undo),
                "redo" => go!(redo),
                "copy_online_images" => go!(copy_online_images),
                "save_as_template" => go!(save_as_template),
                "publish_template" => go!(publish_template),
                "get_data" => go!(get_data),
                "set_data" => go!(set_data),
                "list_collections" => go!(list_collections),
                "get_entry" => go!(get_entry),
                "set_entry_field" => go!(set_entry_field),
                _ => return None,
            })
        };
        VIA.scope(via, run).await
    }

    /// Description OpenAPI 3.1 des outils (`POST /api/<outil>`, corps : arguments de l'outil).
    pub fn openapi(server: &str) -> Value {
        let mut paths = serde_json::Map::new();
        for t in Self::tool_router().list_all() {
            let mut schema = Value::Object((*t.input_schema).clone());
            if let Some(o) = schema.as_object_mut() {
                o.remove("$schema");
            }
            let description = t.description.as_deref().unwrap_or_default();
            let summary = description
                .split(". ")
                .next()
                .unwrap_or_default()
                .trim_end_matches('.');
            paths.insert(
                format!("/api/{}", t.name),
                json!({ "post": {
                    "operationId": t.name,
                    "summary": summary,
                    "description": description,
                    "requestBody": { "required": true, "content": { "application/json": { "schema": schema } } },
                    "responses": {
                        "200": { "description": "Result (text for the model)", "content": { "application/json": { "schema": {
                            "type": "object", "properties": { "result": { "type": "string" } }, "required": ["result"] } } } },
                        "422": { "description": "The tool could not do it (readable reason)", "content": { "application/json": { "schema": {
                            "type": "object", "properties": { "error": { "type": "string" } }, "required": ["error"] } } } },
                        "401": { "description": "Missing or wrong access key" }
                    }
                } }),
            );
        }
        json!({
            "openapi": "3.1.0",
            "info": { "title": "Revel", "version": env!("CARGO_PKG_VERSION"), "description": INSTRUCTIONS },
            "servers": [{ "url": server }],
            "components": { "securitySchemes": { "bearer": { "type": "http", "scheme": "bearer" } } },
            "security": [{ "bearer": [] }],
            "paths": paths,
        })
    }
}

/// Texte d'un résultat d'outil.
pub(crate) fn text_of(r: &CallToolResult) -> String {
    r.content
        .iter()
        .filter_map(|c| c.as_text().map(|t| t.text.clone()))
        .collect::<Vec<_>>()
        .join("\n")
}

#[tool_router]
impl Revel {
    #[tool(
        description = "Overview of the website open in Revel: name, folder, address, languages, breakpoints (screen sizes), pages (address, title, id), collections and components. Call this first."
    )]
    async fn get_site(&self, Parameters(a): Parameters<SiteArg>) -> CallToolResult {
        let (d, pages) = match (self.doc(&a.site).await, self.pages(&a.site).await) {
            (Ok(d), Ok(p)) => (d, p),
            (Err(e), _) | (_, Err(e)) => return fail(e),
        };
        let path = self
            .call("site_path", &a.site, json!({}))
            .await
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default();
        let mut out = vec![format!("Site « {} » — folder {path}", d.name)];
        if let Some(u) = &d.base_url {
            out.push(format!("Address: {u}"));
        }
        let mut langs = vec![format!("{} (main)", d.default_locale)];
        langs.extend(d.locales.iter().map(|l| l.code.clone()));
        out.push(format!("Languages: {}", langs.join(", ")));
        out.push(format!(
            "Breakpoints: {}",
            d.breakpoints
                .iter()
                .map(|b| match (b.max_width, b.min_width) {
                    (Some(w), _) => format!("{} (≤ {w}px)", b.id),
                    (_, Some(w)) => format!("{} (≥ {w}px)", b.id),
                    _ => format!("{} (base)", b.id),
                })
                .collect::<Vec<_>>()
                .join(", ")
        ));
        out.push("Pages:".into());
        for p in pages.iter().filter(|p| p.page.is_some()) {
            let name = p
                .name
                .clone()
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| p.title.clone());
            out.push(format!(
                "  {}{}{}{}",
                p.url,
                if name.trim().is_empty() {
                    String::new()
                } else {
                    format!(" — « {} »", name.trim())
                },
                p.page
                    .as_ref()
                    .map(|i| format!(" (page id {i})"))
                    .unwrap_or_default(),
                if p.draft { " [draft]" } else { "" }
            ));
        }
        let entries = pages.iter().filter(|p| p.collection.is_some()).count();
        if entries > 0 {
            out.push(format!(
                "  + {entries} collection entry pages (see list_collections)"
            ));
        }
        if !d.collections.is_empty() {
            out.push(format!(
                "Collections: {}",
                d.collections
                    .iter()
                    .map(|c| c.id.clone())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if !d.components.is_empty() {
            out.push(format!(
                "Components: {}",
                d.components
                    .iter()
                    .map(|c| format!("{} ({})", c.label(), c.id))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if !d.redirects.is_empty() {
            out.push(format!(
                "Redirections: {}",
                d.redirects
                    .iter()
                    .map(|r| format!("{} → {}", r.from, r.to))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        ok(out.join("\n"))
    }

    #[tool(
        description = "Structure of a page: every element (layouts and page content) with its tag, classes, id (#id) and a text excerpt. Ids are needed by the editing tools."
    )]
    async fn get_page(&self, Parameters(a): Parameters<PageArg>) -> CallToolResult {
        let (d, pages) = match (self.doc(&a.site).await, self.pages(&a.site).await) {
            (Ok(d), Ok(p)) => (d, p),
            (Err(e), _) | (_, Err(e)) => return fail(e),
        };
        let Some(info) = pages.iter().find(|p| p.url == a.url) else {
            return fail(format!(
                "No page at {}. Pages: {}",
                a.url,
                pages
                    .iter()
                    .filter(|p| p.page.is_some())
                    .map(|p| p.url.clone())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        };
        ok(outline::page(&d, info))
    }

    #[tool(
        description = "Full JSON of one element (attributes, children) and the template that owns it."
    )]
    async fn get_node(&self, Parameters(a): Parameters<NodeArg>) -> CallToolResult {
        let d = match self.doc(&a.site).await {
            Ok(d) => d,
            Err(e) => return fail(e),
        };
        let Some(t) = target_of(&d, &a.id) else {
            return fail(format!("No element #{} (ids come from get_page).", a.id));
        };
        match address::node(&d, &t) {
            Ok(n) => ok(
                serde_json::to_string_pretty(&json!({ "at": t, "node": n })).unwrap_or_default()
            ),
            Err(e) => fail(e.to_string()),
        }
    }

    #[tool(
        description = "CSS rules of the site's stylesheet (selector, media query, declarations), optionally filtered by selector text."
    )]
    async fn get_styles(&self, Parameters(a): Parameters<StylesArg>) -> CallToolResult {
        let d = match self.doc(&a.site).await {
            Ok(d) => d,
            Err(e) => return fail(e),
        };
        let q = a.selector.unwrap_or_default();
        let mut out = Vec::new();
        for r in d.style_rules() {
            if !q.is_empty() && !r.selector.contains(&q) {
                continue;
            }
            let decls: Vec<String> = r
                .decls
                .iter()
                .map(|x| {
                    format!(
                        "{}: {}{};",
                        x.prop,
                        x.value,
                        if x.important { " !important" } else { "" }
                    )
                })
                .collect();
            let rule = format!("{} {{ {} }}", r.selector, decls.join(" "));
            out.push(match &r.media {
                Some(m) => format!("@media {m} {{ {rule} }}"),
                None => rule,
            });
            if out.len() >= 400 {
                out.push("… (more rules: filter with `selector`)".into());
                break;
            }
        }
        if out.is_empty() {
            return ok("No matching rule.");
        }
        let bps: Vec<String> = d
            .breakpoints
            .iter()
            .filter_map(|b| b.media().map(|m| format!("{} = {m}", b.id)))
            .collect();
        ok(format!(
            "{}\n\nBreakpoints: {}",
            out.join("\n"),
            bps.join(", ")
        ))
    }

    #[tool(
        description = "HTML of a page as it will be published (rendered by Revel). Long pages are cut."
    )]
    async fn get_page_html(&self, Parameters(a): Parameters<PageArg>) -> CallToolResult {
        match self
            .call("page_html", &a.site, json!({ "url": a.url }))
            .await
        {
            Ok(Value::String(h)) => {
                let max = 60_000;
                if h.len() > max {
                    let mut end = max;
                    while !h.is_char_boundary(end) {
                        end -= 1;
                    }
                    ok(format!(
                        "{}\n<!-- … cut ({} bytes in all) -->",
                        &h[..end],
                        h.len()
                    ))
                } else {
                    ok(h)
                }
            }
            Ok(_) => fail(format!("No page at {}.", a.url)),
            Err(e) => fail(e),
        }
    }

    #[tool(
        description = "Replace the text of an element that contains only text (heading, paragraph, button, link…). With `parts`, the text is formatted: bold, italic, underline, strikethrough, superscript, subscript, links, and spans whose own CSS (size, weight, font, color, letter spacing, case, highlight) is written as a class rule of that part — the way letters are styled in the canvas."
    )]
    async fn set_text(&self, Parameters(a): Parameters<SetTextArg>) -> CallToolResult {
        let d = match self.doc(&a.site).await {
            Ok(d) => d,
            Err(e) => return fail(e),
        };
        let Some(t) = target_of(&d, &a.id) else {
            return fail(format!("No element #{}.", a.id));
        };
        if let Some(parts) = &a.parts {
            let parts: Vec<TextPart> = match parts
                .iter()
                .map(|v| serde_json::from_value(v.clone()))
                .collect::<Result<_, _>>()
            {
                Ok(p) => p,
                Err(e) => return fail(format!("parts: {e}")),
            };
            let pieces: Vec<revel_edit::inline::Piece> =
                parts.iter().map(TextPart::piece).collect();
            let typo = d.settings.typography.as_deref() == Some("fr");
            return match revel_edit::inline::set_inline_at(&d, &t, &pieces, typo, a.media.clone()) {
                Ok(Some(cmd)) => {
                    self.apply(&a.site, cmd, &format!("Formatted text of #{} set", a.id))
                        .await
                }
                Ok(None) => ok("Text unchanged."),
                Err(e) => fail(format!(
                    "#{}: {e} (formatted text needs an element holding only text and formatting parts).",
                    a.id
                )),
            };
        }
        let Ok(Node::Element { children, .. }) = address::node(&d, &t) else {
            return fail(format!("#{} is not an HTML element.", a.id));
        };
        let parent = Parent::of(&t, Branch::Children);
        let texts: Vec<usize> = children
            .iter()
            .enumerate()
            .filter(|(_, c)| matches!(c, Node::Text { .. }))
            .map(|(i, _)| i)
            .collect();
        let only_text = children.iter().all(|c| match c {
            Node::Text { .. } => true,
            Node::Html { html } => html.trim().is_empty(),
            _ => false,
        });
        let cmd = match (texts.as_slice(), only_text) {
            ([], true) => Command::Insert {
                parent,
                index: 0,
                node: Node::Text { text: a.text },
            },
            ([i], true) => Command::SetText {
                parent,
                index: *i,
                text: a.text,
            },
            _ => {
                return fail(format!(
                    "#{} contains other elements or expressions: set the text of a child element, or replace its content with insert_html / remove_node.",
                    a.id
                ));
            }
        };
        self.apply(&a.site, cmd, &format!("Text of #{} replaced", a.id))
            .await
    }

    #[tool(
        description = "Set or remove attributes of an element (class, href, src, alt, id, aria-*, data-*…)."
    )]
    async fn set_attributes(&self, Parameters(a): Parameters<SetAttrsArg>) -> CallToolResult {
        let d = match self.doc(&a.site).await {
            Ok(d) => d,
            Err(e) => return fail(e),
        };
        let Some(t) = target_of(&d, &a.id) else {
            return fail(format!("No element #{}.", a.id));
        };
        // `null` retire l'attribut (un `SetAttr` sans valeur l'écrirait vide : `tabindex`,
        // `aria-hidden` sans valeur) ; absent : rien à retirer.
        let present = attr_names(&d, &a.id);
        let mut commands: Vec<Command> = a
            .attributes
            .into_iter()
            .filter_map(|(name, value)| match value {
                Some(v) => Some(Command::SetAttr {
                    at: t.clone(),
                    name,
                    value: Some(v),
                }),
                None if present.contains(&name) => Some(Command::RemoveAttr {
                    at: t.clone(),
                    name,
                }),
                None => None,
            })
            .collect();
        if commands.is_empty() {
            return ok("No attribute to change.");
        }
        let cmd = if commands.len() == 1 {
            commands.remove(0)
        } else {
            Command::Batch { commands }
        };
        self.apply(&a.site, cmd, &format!("Attributes of #{} set", a.id))
            .await
    }

    #[tool(
        description = "Set or remove CSS properties of a class, for the base styles or one breakpoint and state. Every element with this class changes (like Webflow classes)."
    )]
    async fn set_styles(&self, Parameters(a): Parameters<SetStylesArg>) -> CallToolResult {
        let d = match self.doc(&a.site).await {
            Ok(d) => d,
            Err(e) => return fail(e),
        };
        if d.stylesheet.is_none() {
            return fail("This site has no stylesheet managed by Revel.");
        }
        let media = match &a.breakpoint {
            None => None,
            Some(id) => match d.breakpoints.iter().find(|b| &b.id == id) {
                Some(b) => b.media(),
                None => {
                    return fail(format!(
                        "No breakpoint {id}. Breakpoints: {}",
                        d.breakpoints
                            .iter()
                            .map(|b| b.id.clone())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                }
            },
        };
        let state = a.state.clone().unwrap_or_default();
        let full = match state.strip_prefix('^') {
            Some(outer) => format!("{} {}", outer.trim(), a.selector.trim()),
            None => format!("{}{state}", a.selector.trim()),
        };
        let rule = revel_edit::style::find_rule(&d, &full, &media);
        match revel_edit::style::style_command(
            rule,
            full.clone(),
            media,
            a.properties.into_iter().collect(),
        ) {
            Some(cmd) => {
                self.apply(&a.site, cmd, &format!("Styles of {full} set"))
                    .await
            }
            None => ok("Nothing changed (the values were already set)."),
        }
    }

    #[tool(
        description = "Insert HTML (one or more elements) inside an element, before or after an element, or at the end of a page's content. Returns the new elements' ids."
    )]
    async fn insert_html(&self, Parameters(a): Parameters<InsertHtmlArg>) -> CallToolResult {
        let d = match self.doc(&a.site).await {
            Ok(d) => d,
            Err(e) => return fail(e),
        };
        let place = self
            .place(&d, &a.site, &a.inside, &a.before, &a.after, &a.page)
            .await;
        let Some((parent, index)) = place else {
            return fail(
                "Say where to insert: `inside`, `before` or `after` an element id, or `page`.",
            );
        };
        // Page XML (flux RSS) ou texte (`.htaccess`) : lue comme telle, comme à l'import.
        let mode = match &parent.owner {
            Owner::Page(id) => d
                .pages
                .iter()
                .find(|p| &p.id == id)
                .map_or(revel_markup::Mode::Html, |p| page_mode(&p.path)),
            _ => revel_markup::Mode::Html,
        };
        let mut nodes = match revel_markup::parse(
            &a.html,
            &revel_markup::Options {
                dialect: revel_markup::Dialect::Nunjucks,
                mode,
            },
        ) {
            Ok(p) => p.nodes,
            Err(e) => return fail(format!("HTML not understood: {e}")),
        };
        if mode == revel_markup::Mode::Html {
            nodes.retain(|n| !matches!(n, Node::Text { text } if text.trim().is_empty()));
        }
        // Gabarit : `{{ content }}` devient l'emplacement de la page (la page reste dans les
        // calques, comme un gabarit fait dans Revel).
        if matches!(parent.owner, Owner::Layout(_)) {
            revel_model::content_to_slot(&mut nodes);
        }
        if nodes.is_empty() {
            return fail("Nothing to insert.");
        }
        let mut taken = d.node_ids();
        for n in &mut nodes {
            revel_edit::make::refresh_ids(n, &mut taken);
        }
        let ids: Vec<String> = nodes
            .iter()
            .filter_map(|n| revel_model::ids::node_id(n).map(str::to_string))
            .collect();
        let mut commands: Vec<Command> = nodes
            .into_iter()
            .enumerate()
            .map(|(i, node)| Command::Insert {
                parent: parent.clone(),
                index: index + i,
                node,
            })
            .collect();
        let cmd = if commands.len() == 1 {
            commands.remove(0)
        } else {
            Command::Batch { commands }
        };
        let what = format!(
            "Inserted ({})",
            ids.iter()
                .map(|i| format!("#{i}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let before = revel_edit::editable::audit(&d);
        let result = self.apply(&a.site, cmd, &what).await;
        self.with_audit(&a.site, before, result).await
    }

    #[tool(
        description = "Insert an element of Revel's Add panel, exactly as the interface does (with its style rules): structure, text, media, collection list, interactive elements (navbar with mobile menu, ticker, carousel, slideshow, tabs, accordion) and ready-made blocks. Prefer this to insert_html for anything the panel offers."
    )]
    async fn insert_preset(&self, Parameters(a): Parameters<InsertPresetArg>) -> CallToolResult {
        let d = match self.doc(&a.site).await {
            Ok(d) => d,
            Err(e) => return fail(e),
        };
        let want: String = a
            .preset
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_lowercase();
        let Some(preset) = revel_edit::make::Preset::ALL
            .into_iter()
            .find(|p| format!("{p:?}").to_ascii_lowercase() == want)
        else {
            return fail(format!("Unknown preset `{}`.", a.preset));
        };
        let Some((parent, index)) = self
            .place(&d, &a.site, &a.inside, &a.before, &a.after, &a.page)
            .await
        else {
            return fail(
                "Say where to insert: `inside`, `before` or `after` an element id, or `page`.",
            );
        };
        let text = a
            .text
            .unwrap_or_else(|| preset_text(preset, &d.default_locale));
        let before = revel_edit::editable::audit(&d);
        let result = self
            .apply(
                &a.site,
                Command::InsertPreset {
                    parent,
                    index,
                    preset,
                    text,
                    per_layer: false,
                },
                &format!("Inserted {preset:?} (see its ids with get_page)"),
            )
            .await;
        self.with_audit(&a.site, before, result).await
    }

    #[tool(
        description = "Rename a layer (name shown in Revel's Layers panel, never written in the pages) and/or hide it (hidden layers are not published)."
    )]
    async fn set_layer(&self, Parameters(a): Parameters<LayerArg>) -> CallToolResult {
        let d = match self.doc(&a.site).await {
            Ok(d) => d,
            Err(e) => return fail(e),
        };
        let Some(at) = target_of(&d, &a.id) else {
            return fail(format!("No element #{}.", a.id));
        };
        let mut commands = Vec::new();
        if let Some(n) = &a.name {
            match revel_edit::layer::rename(&d, &at, n) {
                Ok(c) => commands.extend(c),
                Err(e) => return fail(e.to_string()),
            }
        }
        if let Some(h) = a.hidden {
            match revel_edit::layer::set_hidden(&d, &at, h) {
                Ok(c) => commands.extend(c),
                Err(e) => return fail(e.to_string()),
            }
        }
        if commands.is_empty() {
            return ok("Nothing changed.");
        }
        self.apply(
            &a.site,
            Command::Batch { commands },
            &format!("Layer #{} updated", a.id),
        )
        .await
    }

    #[tool(
        description = "List what Revel's interface cannot edit in the site: in layers (variables, computed expressions, written conditions and lists, computed attributes…) and in styles (style_selector: selectors the Styles panel cannot target, such as `.a > .b`, `.a .b`, `::before`, `h1, h2`; style_media: media queries other than the site breakpoints, class rules in prefers-color-scheme; style_code: @keyframes and other CSS blocks; style_variable: custom properties other than site colors and sizes; style_property: properties without a Styles panel control). Everything a user builds in the interface has zero issues: rebuild each listed place with interface structures (literal text, component properties, collection lists, presets, data-revel-* attributes; one class or combo class per rule with a panel state, component variants for hover effects on children, site colors with a dark value for dark mode, Revel animations instead of keyframes)."
    )]
    async fn check_site(&self, Parameters(a): Parameters<SiteArg>) -> CallToolResult {
        let d = match self.doc(&a.site).await {
            Ok(d) => d,
            Err(e) => return fail(e),
        };
        let issues = revel_edit::editable::audit_all(&d);
        if issues.is_empty() {
            return ok("Everything in this site is editable in Revel's interface.");
        }
        ok(serde_json::to_string_pretty(&json!({
            "summary": revel_edit::editable::summary(&issues)
                .into_iter()
                .map(|(k, n)| json!({ "kind": k, "count": n }))
                .collect::<Vec<_>>(),
            "issues": issues,
        }))
        .unwrap_or_default())
    }

    #[tool(
        description = "Make every style editable in the Styles panel (Classes panel › Make editable): rules the panel cannot target (`.a .b`, `h1, h2`, `::after`, local variables, media queries other than the site breakpoints, Framer attribute selectors…) are moved onto the elements' classes with the same rendering, computed from the rendered pages (cascade, breakpoints, states, variables); a combo class is added when a class is shared, a pseudo-element with content becomes an element. One undo step. Returns the report and the rules kept as they are with the reason (rich text from the CMS, element repeated with different values, state in an ancestor outside a component). Imports and new sites from templates already do this."
    )]
    async fn make_styles_editable(&self, Parameters(a): Parameters<SiteArg>) -> CallToolResult {
        let v = match self.call("edit_flatten_plan", &a.site, json!({})).await {
            Ok(v) => v,
            Err(e) => return fail(e),
        };
        let plan: revel_edit::styleaudit::FlattenPlan = match serde_json::from_value(v) {
            Ok(p) => p,
            Err(e) => return fail(e.to_string()),
        };
        let r = &plan.report;
        let kept: Vec<String> = r
            .kept
            .iter()
            .map(|(s, why)| format!("- {s}: {why}"))
            .collect();
        let what = format!(
            "Styles made editable: {} rules moved onto classes ({} classes added, {} pseudo-elements became elements), {} unused rules removed, {} declarations translated, {} dropped, {} rules kept{}{}",
            r.flattened,
            r.classes,
            r.pseudo,
            r.dead,
            r.translated,
            r.dropped,
            r.kept.len(),
            if kept.is_empty() { "" } else { ":\n" },
            kept.join("\n")
        );
        if matches!(&plan.command, Command::Batch { commands } if commands.is_empty()) {
            return ok(format!("Nothing to change. {what}"));
        }
        self.apply(&a.site, plan.command, &what).await
    }

    #[tool(
        description = "Site map: pages, collections (one page per entry), site menus and shared parts (components, templates) with every link between them: written links (with the element id), lists of entries, menu links, redirects. Lists addresses linked to without a page (broken links) and pages no link leads to (orphans). Change a link with set_attributes (href) or apply_commands; node positions on the Sitemap view are `set_map_positions` commands."
    )]
    async fn get_site_map(&self, Parameters(a): Parameters<SiteArg>) -> CallToolResult {
        let (_, _, _, map) = match self.site_map(&a.site).await {
            Ok(m) => m,
            Err(e) => return fail(e),
        };
        let broken: Vec<&str> = map
            .nodes
            .iter()
            .filter(|n| n.kind == revel_edit::linkmap::NodeKind::Missing)
            .filter_map(|n| n.path.as_deref())
            .collect();
        ok(serde_json::to_string_pretty(&json!({
            "nodes": map.nodes,
            "links": map.links,
            "broken": broken,
            "orphans": map.orphans(),
        }))
        .unwrap_or_default())
    }

    #[tool(
        description = "Check that the addresses of other sites used by the site still answer: videos (YouTube, Vimeo…), social networks, other sites, from pages, CMS entries and site information. Results are kept a day; `refresh` checks again. States: ok, redirected (final_url), missing, restricted (private video or embedding refused), blocked (the site refuses automatic checks: open it in a browser), failing, unreachable."
    )]
    async fn check_links(&self, Parameters(a): Parameters<CheckLinksArg>) -> CallToolResult {
        let (_, _, _, map) = match self.site_map(&a.site).await {
            Ok(m) => m,
            Err(e) => return fail(e),
        };
        let groups = external_urls(&map);
        let urls: Vec<String> = groups.iter().map(|(u, _, _)| u.clone()).collect();
        let mode = if a.refresh { "all" } else { "stale" };
        let checks = match self
            .call(
                "links_check",
                &a.site,
                json!({ "urls": urls, "mode": mode }),
            )
            .await
        {
            Ok(v) => v,
            Err(e) => return fail(e),
        };
        let checks: Vec<Option<revel_protocol::LinkCheck>> =
            serde_json::from_value(checks).unwrap_or_default();
        let out: Vec<Value> = groups
            .iter()
            .zip(checks)
            .map(|((url, group, uses), c)| {
                json!({
                    "url": url,
                    "group": group,
                    "uses": uses,
                    "check": c,
                })
            })
            .collect();
        ok(serde_json::to_string_pretty(&out).unwrap_or_default())
    }

    #[tool(
        description = "Find icons by name in Revel's built-in icons and in online icon libraries (public GitHub repositories of SVG files: Lucide, Tabler, Phosphor, Heroicons, Feather, or any owner/repository/folder). Returns icon names to pass to set_icon. The list of names of a library is read once and kept."
    )]
    async fn find_icons(&self, Parameters(a): Parameters<FindIconsArg>) -> CallToolResult {
        let terms: Vec<String> = a
            .query
            .to_ascii_lowercase()
            .split_whitespace()
            .map(str::to_string)
            .collect();
        let hit = |n: &str| {
            terms
                .iter()
                .all(|t| n.to_ascii_lowercase().contains(t.as_str()))
        };
        let wanted = a.library.clone().unwrap_or_default();
        let mut out: Vec<Value> = Vec::new();
        if wanted.is_empty() || wanted.eq_ignore_ascii_case("revel") {
            // Icônes intégrées : identifiant français (« croix ») ou nom anglais (« Close »).
            let en = revel_i18n::Localizer::new("en");
            out.extend(
                revel_edit::icons::ICONS
                    .iter()
                    .map(|(n, _)| (*n, en.t(&format!("icon-{n}"), &[])))
                    .filter(|(n, label)| hit(&format!("{} {label}", n.replace('-', " "))))
                    .map(|(n, label)| json!({ "icon": n, "name": label, "library": "Revel" })),
            );
        }
        let libs: Vec<revel_protocol::IconLibrary> = if wanted.is_empty() {
            revel_protocol::suggested_icon_libraries()
                .into_iter()
                .take(1)
                .collect()
        } else if wanted.eq_ignore_ascii_case("revel") {
            Vec::new()
        } else {
            match library_of(&wanted) {
                Some(l) => vec![l],
                None => return fail(format!("Unknown icon library {wanted}.")),
            }
        };
        for l in libs {
            let idx = match self
                .call("icon_library", &a.site, json!({ "library": l }))
                .await
            {
                Ok(v) => serde_json::from_value::<revel_protocol::IconIndex>(v).unwrap_or_default(),
                Err(e) => return fail(e),
            };
            out.extend(
                idx.names
                    .iter()
                    .filter(|n| hit(n))
                    .map(|n| json!({ "icon": format!("{}:{n}", l.key()), "library": l.name })),
            );
        }
        let total = out.len();
        out.truncate(80);
        ok(
            serde_json::to_string_pretty(&json!({ "total": total, "icons": out }))
                .unwrap_or_default(),
        )
    }

    #[tool(
        description = "Import pages, components or CMS collections into the site from another Revel site, HTML files or a .revel-component file, with what they use (components, styles of their classes, variables, media, the collections the pages read with their entries and page layout). Conflicts are resolved without touching the site: taken addresses get -2, identical components, layouts and files are reused, classes whose styles differ are renamed, a taken collection id or folder gets _2. Call with empty pages, components and collections to list the source first. One undo step."
    )]
    async fn import_into_site(&self, Parameters(a): Parameters<ImportArg>) -> CallToolResult {
        let Some(first) = a.from.first() else {
            return fail("from is empty.");
        };
        let source =
            if a.from.len() == 1 && first.to_ascii_lowercase().ends_with(".revel-component") {
                revel_protocol::ImportSource::Component {
                    path: first.clone(),
                }
            } else if a.from.len() == 1
                && std::path::Path::new(first)
                    .join("site.revel.json")
                    .is_file()
            {
                revel_protocol::ImportSource::Site {
                    path: first.clone(),
                }
            } else {
                revel_protocol::ImportSource::Html {
                    paths: a.from.clone(),
                    components: a.html_as_components,
                }
            };
        let list: revel_protocol::ImportList = match self
            .call("import_list", &a.site, json!({ "source": source }))
            .await
        {
            Ok(v) => serde_json::from_value(v).unwrap_or_default(),
            Err(e) => return fail(e),
        };
        if a.pages.is_empty() && a.components.is_empty() && a.collections.is_empty() {
            let mut out = format!("Source \"{}\"\n", list.name);
            out.push_str(&format!("Pages ({}):\n", list.pages.len()));
            for p in &list.pages {
                out.push_str(&format!("- {} {} \"{}\"\n", p.id, p.path, p.name));
            }
            out.push_str(&format!("Components ({}):\n", list.components.len()));
            for c in &list.components {
                out.push_str(&format!(
                    "- {} \"{}\" ({} properties)\n",
                    c.id, c.name, c.props
                ));
            }
            if !list.collections.is_empty() {
                out.push_str(&format!("Collections ({}):\n", list.collections.len()));
                for c in &list.collections {
                    out.push_str(&format!(
                        "- {} \"{}\" {} ({} entries)\n",
                        c.id, c.name, c.path, c.entries
                    ));
                }
            }
            return ok(out);
        }
        let mut pages = Vec::new();
        for want in &a.pages {
            match list.pages.iter().find(|p| p.id == *want || p.path == *want) {
                Some(p) => pages.push(p.id.clone()),
                None => return fail(format!("No page {want} in the source.")),
            }
        }
        for want in &a.components {
            if !list.components.iter().any(|c| c.id == *want) {
                return fail(format!("No component {want} in the source."));
            }
        }
        for want in &a.collections {
            if !list.collections.iter().any(|c| c.id == *want) {
                return fail(format!("No collection {want} in the source."));
            }
        }
        let bring = a.bring.unwrap_or(true);
        let html_pages = matches!(
            source,
            revel_protocol::ImportSource::Html {
                components: false,
                ..
            }
        );
        let choice = revel_protocol::ImportChoice {
            pages,
            components: a.components.clone(),
            uses: bring || html_pages || !a.components.is_empty(),
            styles: bring || html_pages,
            media: bring,
            collections: a.collections.clone(),
        };
        match self
            .call(
                "import_apply",
                &a.site,
                json!({ "source": source, "choice": choice }),
            )
            .await
        {
            Ok(v) => {
                let plan: revel_protocol::ImportPlan = v
                    .get(1)
                    .cloned()
                    .and_then(|p| serde_json::from_value(p).ok())
                    .unwrap_or_default();
                let mut out = String::from("Imported.\n");
                for (id, path) in &plan.pages {
                    out.push_str(&format!("- page {id} at {path}\n"));
                }
                for c in &plan.components {
                    out.push_str(&format!("- component {c}\n"));
                }
                for (from, to) in &plan.collections {
                    if from == to {
                        out.push_str(&format!("- collection {to}\n"));
                    } else {
                        out.push_str(&format!("- collection {from} as {to}\n"));
                    }
                }
                if !plan.collections.is_empty() {
                    out.push_str(&format!(
                        "{} entries and {} layouts added.\n",
                        plan.entries, plan.layouts
                    ));
                }
                out.push_str(&format!(
                    "{} identical components reused, {} style rules, {} variables, {} media files added.\n",
                    plan.reused, plan.styles, plan.vars, plan.media
                ));
                for (a, b) in &plan.renamed {
                    out.push_str(&format!(
                        "Class .{a} renamed .{b} (its styles differ in the site).\n"
                    ));
                }
                ok(out)
            }
            Err(e) => fail(e),
        }
    }

    #[tool(
        description = "Export components of the site, with what they use (components, styles of their classes, variables, media), to a .revel-component file that import_into_site (or Import component… in Revel) reads."
    )]
    async fn export_components(
        &self,
        Parameters(a): Parameters<ExportComponentsArg>,
    ) -> CallToolResult {
        match self
            .call(
                "export_components",
                &a.site,
                json!({ "ids": a.ids, "dest": a.dest }),
            )
            .await
        {
            Ok(v) => ok(format!("Written: {}", v.as_str().unwrap_or_default())),
            Err(e) => fail(e),
        }
    }

    #[tool(
        description = "Set up a search tool (preset \"search\"): its scope (this page, the site's pages indexed at publish, or a CMS list of the page), its look, the list and fields searched, and its filter buttons. The parts (field, results, result, section, empty, filter buttons) are ordinary layers that keep their styles. Other settings are attributes of the element (see the instructions: data-revel-search-*). Each change is one undo step."
    )]
    async fn set_search(&self, Parameters(a): Parameters<SearchArg>) -> CallToolResult {
        use revel_model::search::{Look, Scope};
        let mut done = Vec::new();
        let d = match self.doc(&a.site).await {
            Ok(d) => d,
            Err(e) => return fail(e),
        };
        let Some(t) = target_of(&d, &a.id) else {
            return fail(format!("No element #{}.", a.id));
        };
        let text = preset_text(revel_edit::make::Preset::Search, &d.default_locale);
        let all = revel_i18n::Localizer::new(&d.default_locale).t("filters-all", &[]);
        let mut steps: Vec<(String, SearchStep)> = Vec::new();
        if let Some(v) = a.scope.clone() {
            let Some(sc) = Scope::parse(&v) else {
                return fail(format!("Unknown scope {v} (page, site, list)."));
            };
            let (t, text) = (t.clone(), text.clone());
            steps.push((
                format!("scope {v}"),
                Box::new(move |d| {
                    revel_edit::search::set_scope(d, &t, sc, &text).map_err(|e| e.to_string())
                }),
            ));
        }
        if let Some(v) = a.look.clone() {
            let l = Look::parse(&v);
            let (t, text) = (t.clone(), text.clone());
            steps.push((
                format!("look {}", l.as_str()),
                Box::new(move |d| {
                    revel_edit::search::set_look(d, &t, l, &text).map_err(|e| e.to_string())
                }),
            ));
        }
        if a.list_collection.is_some() || a.fields.is_some() {
            let (t, col, fields) = (t.clone(), a.list_collection.clone(), a.fields.clone());
            steps.push((
                "list".into(),
                Box::new(move |d| {
                    let cur = revel_edit::search::read(d, &t).map_err(|e| e.to_string())?;
                    let lists = revel_edit::listfilters::lists(d, &t.owner);
                    let each = match &col {
                        Some(c) => lists
                            .iter()
                            .find(|l| l.collection == *c)
                            .map(|l| l.each.clone()),
                        None => lists.first().map(|l| l.each.clone()),
                    }
                    .ok_or_else(|| "No CMS list of that collection on this page.".to_string())?;
                    let fields = fields.clone().unwrap_or(cur.fields);
                    revel_edit::search::bind_list(d, &t, &each, &fields).map_err(|e| e.to_string())
                }),
            ));
        }
        if let Some(v) = a.filter_field.clone() {
            let (t, all) = (t.clone(), all.clone());
            steps.push((
                "filter buttons".into(),
                Box::new(move |d| {
                    revel_edit::search::site_filters(
                        d,
                        &t,
                        (!v.is_empty()).then_some(v.as_str()),
                        &all,
                    )
                    .map_err(|e| e.to_string())
                }),
            ));
        }
        if let Some(v) = a.filter_group.clone() {
            let t = t.clone();
            steps.push((
                "list filters".into(),
                Box::new(move |d| {
                    revel_edit::search::link_filters(d, &t, (!v.is_empty()).then_some(v.as_str()))
                        .map_err(|e| e.to_string())
                }),
            ));
        }
        if steps.is_empty() {
            return fail("Nothing to change.".to_string());
        }
        for (what, f) in steps {
            let d = match self.doc(&a.site).await {
                Ok(d) => d,
                Err(e) => return fail(e),
            };
            let cmd = match f(&d) {
                Ok(c) => c,
                Err(e) => return fail(format!("{e} (done: {})", done.join(", "))),
            };
            let r = self.apply(&a.site, cmd, &what).await;
            if r.is_error == Some(true) {
                return r;
            }
            done.push(what);
        }
        ok(format!("Search #{}: {}", a.id, done.join(", ")))
    }

    #[tool(
        description = "Set the drawing of an icon element (`<svg>`) to an icon found with find_icons. The drawing is copied into the site (it never depends on the online library); stroke or fill follow the library's own drawing. One undo step."
    )]
    async fn set_icon(&self, Parameters(a): Parameters<SetIconArg>) -> CallToolResult {
        let d = match self.doc(&a.site).await {
            Ok(d) => d,
            Err(e) => return fail(e),
        };
        let Some(t) = target_of(&d, &a.id) else {
            return fail(format!("No element #{}.", a.id));
        };
        let cmd = if let Some(path) = revel_edit::icons::icon(&a.icon) {
            revel_edit::icons::set_icon(&d, &t, &a.icon, "0 0 24 24", path, true)
        } else {
            let Some((key, name)) = a.icon.rsplit_once(':') else {
                return fail(format!("Unknown icon {}.", a.icon));
            };
            let Some(l) = library_of(key) else {
                return fail(format!("Unknown icon library {key}."));
            };
            let list = match self
                .call(
                    "icon_drawings",
                    &a.site,
                    json!({ "library": l, "names": [name] }),
                )
                .await
            {
                Ok(v) => serde_json::from_value::<Vec<revel_protocol::IconDrawing>>(v)
                    .unwrap_or_default(),
                Err(e) => return fail(e),
            };
            let Some(dr) = list.into_iter().next() else {
                return fail(format!("Icon {name} not found in {key}."));
            };
            let full = format!("{}:{name}", l.key());
            revel_edit::icons::set_icon_painted(&d, &t, &full, &dr.view_box, &dr.inner, &dr.paint)
        };
        self.apply(
            &a.site,
            cmd,
            &format!("Icon of #{} set to {}", a.id, a.icon),
        )
        .await
    }

    #[tool(
        description = "Replace an address of another site (video, social network, external link) everywhere the site uses it: links, embedded media, component values, menus, redirects, CMS entry fields and text, site information. One undo step."
    )]
    async fn replace_link(&self, Parameters(a): Parameters<ReplaceLinkArg>) -> CallToolResult {
        let (d, info, texts, map) = match self.site_map(&a.site).await {
            Ok(m) => m,
            Err(e) => return fail(e),
        };
        let links: Vec<&revel_edit::linkmap::MapLink> =
            map.links.iter().filter(|l| l.href == a.url).collect();
        if links.is_empty() {
            return fail(format!("The site does not use {}.", a.url));
        }
        let Some(cmd) =
            revel_edit::linkmap::replace_url(&d, info.as_ref(), &texts, &links, &a.url, &a.new_url)
        else {
            return ok("Nothing to change.");
        };
        self.apply(
            &a.site,
            cmd,
            &format!("{} replaced by {} ({} uses)", a.url, a.new_url, links.len()),
        )
        .await
    }

    #[tool(
        description = "Classes of the site: for each, the number of elements that have it and of style rules that use it (unused classes are listed too)."
    )]
    async fn list_classes(&self, Parameters(a): Parameters<SiteArg>) -> CallToolResult {
        let d = match self.doc(&a.site).await {
            Ok(d) => d,
            Err(e) => return fail(e),
        };
        let lines: Vec<String> = revel_edit::classes::inventory(&d)
            .into_iter()
            .map(|c| {
                format!(
                    ".{} — {} element(s), {} rule(s)",
                    c.name,
                    c.uses.len(),
                    c.rules.len()
                )
            })
            .collect();
        if lines.is_empty() {
            return ok("No class.");
        }
        ok(lines.join("\n"))
    }

    #[tool(
        description = "Rename a class everywhere: stylesheet rules, elements of pages, templates and components, interaction targets. Refused if the new name is already a class."
    )]
    async fn rename_class(&self, Parameters(a): Parameters<RenameClassArg>) -> CallToolResult {
        let to = a.to.trim().trim_start_matches('.').to_string();
        let from = a.from.trim().trim_start_matches('.').to_string();
        self.apply(
            &a.site,
            Command::RenameClass {
                from: from.clone(),
                to: to.clone(),
            },
            &format!(".{from} renamed .{to}"),
        )
        .await
    }

    #[tool(
        description = "Remove a class: from the elements that have it, and its style rules (a rule with several selectors keeps the others)."
    )]
    async fn remove_class(&self, Parameters(a): Parameters<ClassArg>) -> CallToolResult {
        let d = match self.doc(&a.site).await {
            Ok(d) => d,
            Err(e) => return fail(e),
        };
        let name = a.name.trim().trim_start_matches('.').to_string();
        let cmds = match revel_edit::classes::remove_commands(&d, &name) {
            Ok(c) => c,
            Err(e) => return fail(e.to_string()),
        };
        if cmds.is_empty() {
            return ok("Nothing to change.");
        }
        self.apply(
            &a.site,
            Command::Batch { commands: cmds },
            &format!(".{name} removed"),
        )
        .await
    }

    #[tool(description = "Remove an element (and everything inside it).")]
    async fn remove_node(&self, Parameters(a): Parameters<NodeArg>) -> CallToolResult {
        let d = match self.doc(&a.site).await {
            Ok(d) => d,
            Err(e) => return fail(e),
        };
        let Some(at) = target_of(&d, &a.id) else {
            return fail(format!("No element #{}.", a.id));
        };
        self.apply(
            &a.site,
            Command::Remove { at },
            &format!("#{} removed", a.id),
        )
        .await
    }

    #[tool(
        description = "Advanced: apply Revel edit commands (the same JSON commands the Revel interface uses) as one undo step. Prefer the simpler tools."
    )]
    async fn apply_commands(&self, Parameters(a): Parameters<CommandsArg>) -> CallToolResult {
        let mut commands = Vec::new();
        for (i, c) in a.commands.into_iter().enumerate() {
            match serde_json::from_value::<Command>(c) {
                Ok(c) => commands.push(c),
                Err(e) => return fail(format!("Command {i} not understood: {e}")),
            }
        }
        if commands.is_empty() {
            return ok("No command.");
        }
        let cmd = if commands.len() == 1 {
            commands.remove(0)
        } else {
            Command::Batch { commands }
        };
        self.apply(&a.site, cmd, "Commands applied").await
    }

    #[tool(description = "Undo the last change made in Revel (by the user or an assistant).")]
    async fn undo(&self, Parameters(a): Parameters<SiteArg>) -> CallToolResult {
        match self.call("edit_undo", &a.site, json!({})).await {
            Ok(v) => {
                let st: Option<EditState> = serde_json::from_value(v).ok();
                match st {
                    Some(s) if s.applied.is_some() => {
                        ok(format!("Undone (revision {}).", s.revision))
                    }
                    _ => ok("Nothing to undo."),
                }
            }
            Err(e) => fail(e),
        }
    }

    #[tool(
        description = "Download the site's online images (free photos linked by a template, images of another server) into its media folder (`photos/`) and replace their addresses everywhere: elements, images, component values, site information, CMS entries. One undo step; an image that cannot be downloaded keeps its address."
    )]
    async fn copy_online_images(&self, Parameters(a): Parameters<SiteArg>) -> CallToolResult {
        match self.call("media_localize", &a.site, json!({})).await {
            Ok(v) => {
                let n = v.get("count").and_then(Value::as_u64).unwrap_or(0);
                ok(format!(
                    "{n} image(s) copied into the site's media. Visible in Revel now; undo with the `undo` tool."
                ))
            }
            Err(e) => fail(e),
        }
    }

    #[tool(
        description = "Save the site as a light template file (`.revel-template`) that anyone can open in Revel's New site gallery: texts, pages, components, styles, CMS entries, icons (SVG) and fonts included; the site's own images are replaced by online placeholder images of the same size, videos, sounds and documents are left out, code files are never included."
    )]
    async fn save_as_template(&self, Parameters(a): Parameters<TemplateArg>) -> CallToolResult {
        let Some(dest) = a.dest.clone() else {
            return fail("`dest` is required");
        };
        match self
            .call(
                "template_save",
                &a.site,
                json!({ "share": a.share(), "dest": dest }),
            )
            .await
        {
            Ok(v) => ok(format!(
                "Template saved: {} ({} bytes, {} image(s) replaced by placeholders, {} media file(s) left out).",
                v["path"].as_str().unwrap_or_default(),
                v["size"],
                v["placeholders"],
                v["missing"]
            )),
            Err(e) => fail(e),
        }
    }

    #[tool(
        description = "Send the site as a complete template (all images, videos and files included, code excluded) to a GitHub templates catalog (`owner/name`, listed in its catalog.json). Added directly when the GitHub account connected in Revel can write to the repository, otherwise proposed as a pull request."
    )]
    async fn publish_template(&self, Parameters(a): Parameters<TemplateArg>) -> CallToolResult {
        let Some(repo) = a.repo.clone() else {
            return fail("`repo` is required");
        };
        match self
            .call(
                "template_publish",
                &a.site,
                json!({ "share": a.share(), "repo": repo }),
            )
            .await
        {
            Ok(v) => ok(format!(
                "{} {}",
                if v["pull_request"].as_bool() == Some(true) {
                    "Pull request opened:"
                } else {
                    "Template added to the catalog:"
                },
                v["url"].as_str().unwrap_or_default()
            )),
            Err(e) => fail(e),
        }
    }

    #[tool(description = "Redo the last undone change.")]
    async fn redo(&self, Parameters(a): Parameters<SiteArg>) -> CallToolResult {
        match self.call("edit_redo", &a.site, json!({})).await {
            Ok(v) => {
                let st: Option<EditState> = serde_json::from_value(v).ok();
                match st {
                    Some(s) if s.applied.is_some() => {
                        ok(format!("Redone (revision {}).", s.revision))
                    }
                    _ => ok("Nothing to redo."),
                }
            }
            Err(e) => fail(e),
        }
    }

    #[tool(
        description = "Read a value from the site's data files (texts, lists and settings used by the pages), by data path."
    )]
    async fn get_data(&self, Parameters(a): Parameters<DataArg>) -> CallToolResult {
        let segs = data_path(&a.path);
        if segs.is_empty() {
            return fail("Empty path.");
        }
        let v = match self
            .call(
                "readable_data",
                &a.site,
                json!({ "paths": [segs], "collections": [] }),
            )
            .await
        {
            Ok(v) => v,
            Err(e) => return fail(e),
        };
        let value = serde_json::from_value::<revel_protocol::ReadableData>(v)
            .ok()
            .and_then(|d| d.values.into_iter().next().flatten());
        match value {
            Some(v) => {
                let mut t = serde_json::to_string_pretty(&v).unwrap_or_default();
                if t.len() > 20_000 {
                    let mut end = 20_000;
                    while !t.is_char_boundary(end) {
                        end -= 1;
                    }
                    t.truncate(end);
                    t.push_str("\n… (cut: ask for a longer path)");
                }
                ok(t)
            }
            None => fail(format!("No data at {}.", a.path)),
        }
    }

    #[tool(
        description = "Change a text value in the site's data files (written in its YAML or JSON file, formatting kept)."
    )]
    async fn set_data(&self, Parameters(a): Parameters<SetDataArg>) -> CallToolResult {
        use revel_edit::canvas::{Binding, Seg, Source};
        let segs = data_path(&a.path);
        if segs.is_empty() {
            return fail("Empty path.");
        }
        let path = segs
            .into_iter()
            .map(|s| match s.parse::<usize>() {
                Ok(i) => Seg::Index(i),
                Err(_) => Seg::Key(s),
            })
            .collect();
        let cmd = Command::SetBound {
            binding: Binding {
                source: Source::Data,
                path,
            },
            value: a.value,
        };
        self.apply(&a.site, cmd, &format!("Data {} set", a.path))
            .await
    }

    #[tool(
        description = "CMS collections of the site (projects, articles…): their fields and entries (file name, title, page address)."
    )]
    async fn list_collections(&self, Parameters(a): Parameters<SiteArg>) -> CallToolResult {
        let cols = match self.collections(&a.site).await {
            Ok(c) => c,
            Err(e) => return fail(e),
        };
        if cols.is_empty() {
            return ok("No collection.");
        }
        let mut out = Vec::new();
        for c in cols {
            out.push(format!(
                "Collection {}{} — folder {} — fields: {}",
                c.id,
                c.label
                    .as_ref()
                    .map(|l| format!(" (« {l} »)"))
                    .unwrap_or_default(),
                c.folder,
                c.fields
                    .iter()
                    .map(|f| format!("{} ({})", f.name, f.kind.as_deref().unwrap_or("text")))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            for e in c.entries.iter().take(200) {
                let title = e
                    .data
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                out.push(format!(
                    "  {} — « {title} »{}",
                    e.file,
                    e.url
                        .as_ref()
                        .map(|u| format!(" — {u}"))
                        .unwrap_or_default()
                ));
            }
        }
        ok(out.join("\n"))
    }

    #[tool(description = "Fields (front matter) and text (Markdown body) of one CMS entry.")]
    async fn get_entry(&self, Parameters(a): Parameters<EntryArg>) -> CallToolResult {
        let cols = match self.collections(&a.site).await {
            Ok(c) => c,
            Err(e) => return fail(e),
        };
        let Some(c) = cols.iter().find(|c| c.id == a.collection) else {
            return fail(format!("No collection {}.", a.collection));
        };
        let Some(e) = c.entries.iter().find(|e| e.file == a.file) else {
            return fail(format!("No entry {} in {}.", a.file, a.collection));
        };
        ok(
            serde_json::to_string_pretty(
                &json!({ "fields": e.data, "body": e.body, "url": e.url }),
            )
            .unwrap_or_default(),
        )
    }

    #[tool(
        description = "Set one field of a CMS entry (or its Markdown body with field \"body\"). The entry file is rewritten like Pages CMS would."
    )]
    async fn set_entry_field(&self, Parameters(a): Parameters<EntryFieldArg>) -> CallToolResult {
        let cols = match self.collections(&a.site).await {
            Ok(c) => c,
            Err(e) => return fail(e),
        };
        let Some(c) = cols.iter().find(|c| c.id == a.collection) else {
            return fail(format!("No collection {}.", a.collection));
        };
        if !c.entries.iter().any(|e| e.file == a.file) {
            return fail(format!("No entry {} in {}.", a.file, a.collection));
        }
        let cmd = if a.field == "body" {
            Command::SetEntryBody {
                folder: c.folder.clone(),
                file: a.file.clone(),
                body: a.value.as_str().unwrap_or_default().to_string(),
            }
        } else {
            Command::SetEntryField {
                folder: c.folder.clone(),
                file: a.file.clone(),
                key: a.field.clone(),
                value: (!a.value.is_null()).then_some(a.value),
            }
        };
        self.apply(
            &a.site,
            cmd,
            &format!("Field {} of {}/{} set", a.field, a.collection, a.file),
        )
        .await
    }
}

#[tool_handler]
impl ServerHandler for Revel {
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let target = request.arguments.as_ref().and_then(|a| {
            ["id", "selector", "path", "url", "page", "file"]
                .iter()
                .find_map(|k| a.get(*k).and_then(Value::as_str).map(str::to_string))
        });
        let via = Via {
            client: client_of(&context),
            tool: request.name.to_string(),
            target,
        };
        let tcc = rmcp::handler::server::tool::ToolCallContext::new(self, request, context);
        VIA.scope(via, self.tool_router.call(tcc)).await
    }

    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(
                Implementation::new("revel", env!("CARGO_PKG_VERSION")).with_title("Revel"),
            )
            .with_instructions(INSTRUCTIONS)
    }
}

/// Lecture d'un contenu inséré dans une page : HTML, XML (`.xml`, `.rss`, `.atom`, `.svg`) ou
/// texte (autres fichiers : `.htaccess`, `robots.txt`), comme `revel_render::DocKind`.
fn page_mode(path: &str) -> revel_markup::Mode {
    let last = path.rsplit('/').next().unwrap_or("");
    if path.ends_with('/') || last.ends_with(".html") || last.ends_with(".htm") {
        revel_markup::Mode::Html
    } else if [".xml", ".rss", ".atom", ".svg"]
        .iter()
        .any(|e| last.ends_with(e))
    {
        revel_markup::Mode::Xml
    } else {
        revel_markup::Mode::Text
    }
}

/// Bibliothèque d'icônes d'après son nom proposé (« Lucide ») ou `propriétaire/dépôt/dossier`.
fn library_of(text: &str) -> Option<revel_protocol::IconLibrary> {
    let t = text.trim().trim_matches('/');
    let sugg = revel_protocol::suggested_icon_libraries();
    if let Some(l) = sugg
        .iter()
        .find(|l| l.name.eq_ignore_ascii_case(t) || l.key().eq_ignore_ascii_case(t))
    {
        return Some(l.clone());
    }
    let mut it = t.splitn(3, '/');
    let (o, n) = (it.next()?, it.next()?);
    if o.is_empty() || n.is_empty() {
        return None;
    }
    Some(revel_protocol::IconLibrary {
        name: n.to_string(),
        repo: format!("{o}/{n}"),
        dir: it.next().unwrap_or("").to_string(),
        license: String::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_page_sans_adresse_lit_l_accueil() {
        // Audit P15 : `get_page` sans `url` répondait « missing field `url` ».
        let a: super::PageArg = serde_json::from_str("{}").unwrap();
        assert_eq!(a.url, "/");
        let a: super::PageArg = serde_json::from_str(r#"{"url":"/about/"}"#).unwrap();
        assert_eq!(a.url, "/about/");
    }
    use crate::Reply;
    use revel_protocol::Failure;

    struct Nothing;

    impl Invoke for Nothing {
        fn invoke(&self, _: &str, _: Value) -> Reply {
            Box::pin(async { Err(Failure::new("error-mcp-no-site")) })
        }
    }

    /// Contenu inséré lu selon la page : flux RSS en XML (`<link>…</link>` gardé), `.htaccess` en
    /// texte, pages en HTML.
    #[test]
    fn lecture_selon_la_page() {
        use revel_markup::Mode;
        assert_eq!(page_mode("/"), Mode::Html);
        assert_eq!(page_mode("/agence/"), Mode::Html);
        assert_eq!(page_mode("/404.html"), Mode::Html);
        assert_eq!(page_mode("/feed.xml"), Mode::Xml);
        assert_eq!(page_mode("/.htaccess"), Mode::Text);
        assert_eq!(page_mode("/robots.txt"), Mode::Text);
    }

    /// Chaque outil du protocole est aussi appelable sans MCP, et décrit sans référence externe.
    #[tokio::test]
    async fn outils_sans_mcp() {
        let r = Revel::new(Arc::new(Nothing));
        for t in Revel::tool_router().list_all() {
            assert!(r.run(&t.name, json!({}), "t").await.is_some(), "{}", t.name);
        }
        assert!(r.run("inconnu", json!({}), "t").await.is_none());
        let doc = Revel::openapi("http://127.0.0.1:1").to_string();
        assert!(!doc.contains("\"$ref\""), "{doc}");
    }
}
