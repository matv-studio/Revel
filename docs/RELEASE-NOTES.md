# Release notes

Release notes, in English. Each version's notes also live in `docs/notes/vX.Y.Z.md`, which the draft
release takes automatically when the installers are built; the draft is published by the maintainer.

## v1.0.6

Revel 1.0.6 lets a component read a single reference field of the CMS, adds tags to filtered items from a
yes/no field, gives the slideshow a cross-fade and settings for its dots, and fixes the conversion of a site
to layer styles for buttons that show an **Active** state.

### New
- **Single reference in a component.** A text property of a component can point to an entry of a
  collection (a brand, an author, a category). Link it to a single **reference** field in the **Content**
  section of a use (in a list or for a chosen entry): the property takes the collection, and the preview
  shows the entry's title instead of its identifier. Inside the component, **Source** of a list now offers
  these properties (group **Component property**), so the card can read the brand's logo, name, link or
  color. In a list, a single reference field is also offered as a source, like a list field.
- **Add tag if** (List filters › filtered item). Besides the tags read from a field, add a tag when a
  yes/no field or property is on: one row per tag (field → tag), then **+ Add tag if**. A filter button
  can then show, for example, only the items marked as events. Tags can also come from a field or property
  holding a single value.
- **Slideshow cross-fade** (Scrolling › **Cross-fade**, in seconds). Slides are stacked by Revel itself,
  so the next ones stay hidden before the site script loads.
- **Dot settings** (Controls, under **Dots**): size, active width (an elongated active dot), spacing, color
  and active color, each color chosen from the site colors with an opacity. Carousels and slideshows keep
  their current dots until one of these is set.

### Improved
- The slideshow panel opens on a slideshow whose track is placed deeper in the layers (for example a
  section › media › track built by an import).
- The `revel audit` command recognizes the chosen entry of a use, lists read from a reference
  property and tags added with **Add tag if**, so a site built with these tools reports nothing to fix.
- Assistants (MCP): the instructions describe chosen-entry values, single reference properties, the
  **Add tag if** form, the cross-fade and the dot variables.

### Fixed
- **Converting a site to layer styles** (classes to layers): a filter button or tab that showed its
  **Active** look (`is-active`, also `is-ready` and `is-copied`) kept that look frozen on the button that
  had it at first, so the highlight no longer followed the clicked filter. The state is now converted as
  the layer's **Active** state, like hover. Classes used by the site code (Settings › Code) are kept on
  their elements, so the code keeps finding them. Sixteen templates of the catalog that had the same
  issue (Beauty, Blog, Docs, Eyecandy, Shop and others) are fixed for new sites.

## v1.0.5

Revel 1.0.5 adds a **Search** tool (this page, the whole site or a CMS list), remembers panel sizes for
what they show and animates the interface, takes Cleis's accent color, and fixes the video player on sites
published from Windows.

### New
- **Search tool** (Add › Interactive › **Search**). One tool, three scopes, chosen in **Search in**:
  - **Site**: the pages of the site, indexed at each publish in each language (titles, headings, text,
    descriptions, image texts). **Pages** chooses what can appear in the results: the whole site, one
    collection, or the pages under an address. Results open under the field as you type, with the found
    words highlighted, a short **excerpt**, the **sections** of the page that contain the words (links to
    their heading) and results **grouped** by collection. **Add filter buttons** turns a field of the pages
    (a category, a section) into buttons that narrow the results, with their counts.
  - **List**: the items of a CMS list on the same page are hidden as you type; choose the **fields** read,
    highlight the words in the items, and combine with the page's **List filters** (words **and** filter,
    or words **or** filter).
  - **This page**: like Ctrl F — matches highlighted, **counter** (2 / 7), previous / next (Enter,
    Shift Enter), closed accordions and tabs opened on a match; case, whole words, accents.
- Four looks (**Field**, **Line**, **Pill**, **Window** — a button that opens a centered window, like
  documentation sites), highlight and active-result colors (site colors accepted), keyboard shortcut
  (**Ctrl K** / ⌘K or **/**), words kept in the address (`?q=`) so a search can be shared, and a **Preview**
  field to see the results on the canvas. Every part (field, results, result, section, filter buttons,
  "No result") is an ordinary layer: style it like any element; the **Parts** chips select it.
- Assistants (MCP): the `search` preset and a new `set_search` tool.

### Improved
- **Panel sizes are remembered for what they show.** A column keeps its own width for each panel shown,
  and an overlay such as **Page settings** or a media's details has its own width: open it, the column
  slides to that width; close it, the column slides back. Floating windows keep their size per panel, and
  the CMS side panel keeps one width for an entry and another for a field. Double-click a handle to go back
  to the default size, animated.
- **A smoother interface.** View tabs slide in the direction of the tab you click, menus and lists drop
  into place, the selected option of a choice slides to the new one, settings that appear after a click
  (a fold opened, a new option) fade in, panels slide out and back when hidden (Ctrl+\). Animations are
  short and never delay an action; they follow the system's "reduce motion" setting.
- **Accent color**: Revel now uses Cleis's default accent (`#494a6a`) with the **Extended** accent scope.
  Focus rings, outlines and accent text are lifted to stay readable on the dark theme; filled buttons keep
  the exact color. If you kept Revel's former default blue, it changes once; a color you choose afterwards
  stays.
- **Video player colors** can use the site's colors, and its color settings are now named **Progress** and
  **Background**.
- **Site icon in Google results.** Google only shows a square icon (an SVG, or an image of 48 px or a
  multiple of 48). When the site icon is an SVG that is not square, or has a dark version, Revel now
  publishes one square SVG holding both versions, which switches with the browser theme (Chrome and
  Firefox) and which Google can show. Your files are not changed. A new check before publishing warns when
  no icon of the home page can appear in Google. Publish your site again with 1.0.5 to update the icon.
- **Previous / Next** links can follow a filtered list (items sharing a field value), and the tool keeps
  the filter when you change its settings.

### Fixed
- **Video player on the published site (Windows)**. With Revel 1.0.4 for Windows, a video set to the
  **Minimal** or **Cinema** player style kept the browser's own controls on the published site (the
  canvas showed the right player). The site script was built without the player. Publish your site again
  with 1.0.5 to get the Revel player. macOS and Linux were not affected.
- A site file changed outside Revel while it was open (by an assistant, a script or a sync) is no longer
  overwritten by the next edit in Revel: Revel reloads it first.
- Assistants (MCP): `set_attributes` with `null` now removes the attribute, as described, instead of
  writing it empty.
- A tooltip or menu shown next to the element that opens it (Interactions › Overlay, target **Next
  element**) no longer appears in the page while the site script loads.
- A tooltip opened with the keyboard now closes when the focus leaves it, and closing it with the mouse no
  longer moves the focus.

## v1.0.4

Revel 1.0.4 brings letter-by-letter text formatting, shows every linked value in clear (videos first),
lets videos placed in the page use the Revel player styles, and builds imported sites with per-layer styles.

### New
- **Format letters, not only whole texts**. Double-click a text and select some letters: a formatting bar
  in Revel's colors appears above them, with **text style**, **font**, **weight**, **size**, **color**,
  **bold**, **italic**, **underline**, **link**, and **More** (letter spacing, case, superscript, subscript,
  highlight, strikethrough, **Make a text style…**, **Clear formatting**). The **Styles** panel follows the
  selection (**Selection “…”**, only the **Text** section, **Mixed** when the letters differ). The styled
  part is saved as its own small style, not as a separate layer, and **Clear formatting** removes it.
- **A fresh Text field**: the **Text** field of the panel shows the real formatting (colors, bold,
  italic…), with its own bar (bold, italic, underline, strikethrough) and the number of letters.
- **Video player styles on any video**. A video placed in the page (function **Video**) now offers
  **Native**, **Minimal** and **Cinema**, with the same **Advanced** settings as the cover player, right
  under **Playback controls**. On the published site the video keeps its place, size, rounding and fit; the
  browser's controls are replaced by Revel's (central button, bar, time, sound, speed, full screen,
  keyboard). The canvas shows the chosen style over the video. Videos without controls (animated
  backgrounds) are left as they are.

### Improved
- **Linked video address shown in clear**. A video whose address comes from a CMS field no longer shows
  `{{ video }}`: its **Source** shows a frame of the real film, its file name and a violet pill naming the
  field; **Replace** writes the chosen video into the item, and **Ctrl+Z** puts it back. The same applies to
  a linked sound.
- **Empty CMS fields**. Replacing a linked image or video of an item whose field is still empty now adds
  the field to the item (it did nothing before).
- **One address field per video**. The duplicate **Video (address)** field at the top of the panel is gone;
  **Source** in **Playback** is the only one, shown like a media tile (frame, name, size and duration,
  **Replace**, menu).
- **Linked values everywhere**: alternative texts, video poster images, the video player address, Lottie
  and 3D model files linked to a CMS field now show their real value with the field's pill, like images.
- **Selecting videos and embeds**: clicking a video or sound with controls, an embedded frame or an object
  in the canvas now selects it.

### Fixed
- **Preview reload**: the reload button of the preview did nothing; it now reloads the page shown
  (the one you navigated to), with your latest changes.

### Import
- **Per-layer styles**: with classes switched off (the default), an imported site is built with per-layer
  styles, like the templates; text styles are named by role (Heading 1, Body…) instead of the other tool's
  class names. Nothing is converted if the rendering would change.
- **Framer videos** keep their autoplay, controls, loop and sound settings (they stayed still before).

## v1.0.3

Revel 1.0.3 shows linked values as they really are instead of code, lets you style the video player,
gives Media multiple selection and deletion, publishes images at their native quality when you ask, and
fixes several things published sites, the canvas and sync did.

### New
- **Linked values shown in clear**. An image, a link or an attribute that takes its value from a CMS field,
  site information, a page variable or a component property now shows the real value of the content on
  screen, never an expression such as `{{ item.data.cover }}`:
  - **Images**: the real picture of the item shown in the canvas, its file name and a violet pill naming the
    field. **Replace** writes the chosen media into that item (the CMS file, the data file or the
    component use), and **Ctrl+Z** puts it back. The link menu offers the item's other image fields, **Show
    in Media**, **Edit this item in the CMS**, **Unlink, keep this image** and, for experts, **Edit the
    expression**.
  - **Links** to an item's page show an **Entry page** pill and the real address.
  - **Attributes** show their real value under the setting; computed values show a **Computed** pill and
    the value, with the expression one click away.
  - The **CMS field** tool now shows a written image linked to a field as **Image**.
- **Video player styles**. **Player › Style** offers **Native** (the browser's controls), **Minimal** (thin
  bar, few icons) and **Cinema** (central play button, floating bar), shown as thumbnails. **Advanced** sets
  the accent, bar and icon colours, line or solid icons, the play button (round, square, none) and its size,
  the bar shape (pill, square, wide), the controls shown (time, volume, full screen, speed) and how long
  before they hide. Keyboard: Space or K, arrows (±5 s), M, F. YouTube and Vimeo keep their own player.
- **"Do not optimize"**. Images are optimised when the site is published (smaller sizes, AVIF and WebP),
  written images included, now that they get the same lightning as optimised images. Turn the **lightning**
  off on the Image line of Styles to publish one image at its native quality, or switch **Do not optimize**
  on in a file's sheet in **Media** for every page using it (the sheet shows how the file is published, its
  thumbnail a mark). Written images keep their own markup: only lighter versions are offered to the
  browser.
- **Media: select several files**. Ctrl/Cmd+click and Shift+click select files; Ctrl/Cmd+A selects every
  file shown; Esc clears. The selection bar moves them to a folder or deletes them in one go; dragging one
  selected file onto a folder moves the whole selection.
- **Media: delete files**, from a file's menu, its sheet, the selection bar or the Delete key. Revel asks
  first and says when files are still used; deleted files go to the site's trash folder (`.revel/corbeille`),
  where they can be recovered.
- **Layers**: hide, duplicate and delete on hover; **Fold** button with two modes (fold everything, or keep
  frames, stacks, grids and page content open), chosen from its arrow and remembered.
- **Panels**: double-click a resize handle to restore the default size. **Insert** shows every tool by
  default.

### Fixes
- **Publishing refused by GitHub ("pre-receive hook declined")**. GitHub refuses any file over 100 MB, even
  one only present in an earlier, unsent version. Revel now checks before sending: when the large file is no
  longer in the site, the unsent versions are combined into one without it; when it still is, Revel names
  the file and its size. GitHub's own explanation is shown with any refusal.
- **False sync conflicts**: a file saved again without its empty lists no longer counts as changed.
- **Project lists that disappeared**: a masonry grid rewritten by a canvas update could grow to thousands
  of pixels (endless scrolling); it is now rebuilt.
- **Changing a tool's function** (Image ⇄ Reveal, Video ⇄ Player ⇄ Hover) keeps its classes, styles,
  attributes, animations, alternative text and image settings.
- **Language switch keeps your place**: switching language on a published page returns to the same spot.
- **Image viewer**: no arrows for a single image; a card holding a single image browses the images of its
  section.
- **Show in Media** opens the file's folder, clears the search and highlights the file.
- **Icons on Windows**: the canvas and preview no longer render small icons with jagged edges.
- **Links to a section in a scrolling column** work on Windows and Linux; enlarged images always fit the
  window.
- **Built-in guide**: the hosting list under Publish names the hosts Revel has guides for.
- **No accent colour chosen**: drop lines when reordering lists, column resize handles, CMS drop zones and
  picked images are now visible (they used the accent colour only).

## v1.0.2

Revel 1.0.2 gives optimised images (the ones **Insert › Image** adds, and every image of a site imported
from Eleventy) the same tools as other images.

### Fixes
- **Optimised images now have every image tool**. Until now they lacked several of them. They now have:
  - **On click** (Enlarge, Open the file, Link);
  - every **animation** (Appear, Hover, Press, Scroll, Loop, Drag…), set on the image itself instead of a
    block wrapped around it;
  - **Crop** (zoom, focal point, Crop window);
  - **Advanced settings** (identifier, added class, theme, classes that follow a CMS field).

  The mark in Layers and the actions in Interactions work for them too. Layers and Styles name them by
  their class, like other images.
- **One image panel for every image**: thumbnail, file name, size, Replace and its menu, in the same order.
  Written images also get **Function** (Image, Reveal) and can take their address from a site variable or a
  component property, like optimised images.
- **Enlarged-media gallery**: images inside a `<picture>` are counted and reached with the keyboard even
  when the `<picture>` has no box of its own.

### Downloads
- **Fewer files per release**: `.exe` (Windows), `.dmg` (Mac with Apple silicon or Intel) and `.AppImage`
  (Linux), plus the files used by automatic updates. One `SHA256SUMS.txt` lists the checksum of every file
  (`sha256sum -c SHA256SUMS.txt --ignore-missing`); the separate `.sig` files are gone (automatic updates
  read the signatures from `latest.json`).
- **No more `.msi`, `.deb` or `.rpm`**. If you installed Revel with one of them, reinstall it once with the
  `.exe` (Windows) or the `.AppImage` (Linux) to keep receiving updates.

## v1.0.1

Revel 1.0.1 fixes publishing to GitHub Pages on the branch that holds a site's sources, keeps your
account and your sites safe across updates, and adds video thumbnails, a media player and an **On click**
setting for images and videos.

### New
- **Enlarge on click** (Styles › On click, for an image or a video): the media opens large over the page
  and closes with Esc, a click beside it or ×. It grows from its place (Zoom), fades in or appears at once,
  over a backdrop colour of your choice. **Gallery** lets visitors go through the other enlarged media of the
  same section with arrows, the ← → keys or a swipe, with a caption (the alternative text) and a counter
  ("3 / 9"). Keyboard and screen readers are handled (focus kept inside, given back on close, page frozen
  behind). **Open the file** opens the media at its largest size in a new tab; **Link** puts it in a link.
  Choose several images together (Shift + click) to set them all at once. The same action is available in
  Interactions, and the layer shows a mark.
- **Videos in Media**: each video shows a frame of the film (a bright one, not the black opening) and its
  length; the play button on the thumbnail plays it on the spot, without sound, without opening it.
- **Media player** in a video's or a sound's details: play and pause (Space), position bar (← → to move by 5
  seconds), loop, sound, full screen; length, size and format (container and codecs read from the file).
- **Home thumbnails**: a site card shows a picture of its home page by default, taken again after each
  publication and each synchronisation. **Thumbnail** still picks a colour instead.
- **Separate asset tabs** are on by default: Components, Media and Styles each have their own tab (the
  single Assets panel stays one switch away, in the panels menu).
- **Accordion panels open on the canvas while you work in them**, and accordions slide open and closed on
  the published site (no motion when the visitor's system asks for reduced motion).

### Fixes
- **GitHub Pages on the branch that holds your sources** (one branch only): publishing replaced the whole
  branch with the generated site, so the next synchronisation removed the site's sources from your computer
  and the site disappeared from the home screen. The site now goes into the branch's `docs` folder, the rest
  of the branch is kept, and GitHub Pages is set to serve `/docs`. If this happened to you with 1.0.0,
  restore the last version before the publication (Settings › Versions), then publish with 1.0.1.
- **Sites no longer vanish from the home screen** when their folder is briefly missing its site file; they
  come back with their publishing settings as soon as it is there again. An unreadable settings file is kept
  aside and read field by field instead of starting from scratch.
- **The GitHub account no longer signs itself out** when two token renewals happen at the same time (GitHub
  accepts each renewal token once).
- **Menus of the top bar** (Preview) open above the editor toolbar instead of behind it.
- **New subfolder** opens the folder and shows the name field at once (Pages and Media).
- **Page settings** follow the width of their column and its resize handle.
- **The state chosen in Styles** (Hover, Pressed…) is shown on the canvas of a component too, including
  "Hover on <component>", and while a value is being dragged.
- **Site thumbnails** include the images of the home page (WebP and AVIF pictures, images loaded late).
- **Selecting a layer in a column that scrolls on its own** (a sidebar) scrolls that column to it.

## v1.0.0

Revel 1.0 is the first stable release: a visual editor for real websites (HTML, CSS, your files, your
hosting), in 15 languages, on Windows, macOS and Linux. This version adds the tools below to 0.9 and was
checked end to end on the Eyecandy Demo site (more than 400 editor checks).

### New
- **Ticker in one menu**: a ticker is one layer; its items (text, image or icon) are typed in place, and a
  **separator** (text or icon, with its spacing) is placed by the tool between them. **Edit items** and
  **Edit separator** style them all at once.
- **Clock**: the year alone (for "© 2026"), a time zone (the visitor's or a city's), a language, and the
  current value shown in its settings.
- **Horizontal scroll** (Insert › Interactive): items move sideways while the page scrolls, pinned, with
  smoothing, stop on items, a progress bar and a phone mode (swipe, same, stacked). One layer instead of four.
- **Drag zone** (Insert › Interactive): every item inside can be thrown around with the zone's settings
  (elastic edge, momentum, collisions, bring to front, random tilt); an item can change its own, and shows the
  zone's values in orange.
- **Component labels**: each use of a component shows a label next to its name in Layers (by default the
  texts that differ between uses; set in **Label** or with **Label from** in the component).
- **Overlay buttons**: **Text when open** and **Icon when open** (Menu → Close); **Copied text** for the
  "Copy the page address" action.
- **SEO previews**: how a page appears in Google (computer or phone) and when its link is shared, in the page
  settings (with title and description lengths, and the share image as a thumbnail) and at the top of
  **Settings › SEO**.
- **Separate asset tabs** in Revel settings › Editor: Components, Media and Styles in tabs of their own.
- **Eyecandy Demo rebuilt** with these tools, without code.
- **Previous / Next** (Insert › CMS): on the page template of a collection, a link to the item before or
  after the page, with its fields (title, image). Choose Previous or Next, whether the last item leads back
  to the first (Loop), and the collection's order. Eyecandy's "Next piece" now shows the next piece's title.
- **Import CMS collections**: "Import pages" from another Revel site lists its collections too. A collection
  comes with its items, fields, page template and the media its items use; a collection read by the pages
  you import comes with them. Nothing in your site is overwritten: a taken name or folder gets `_2`, a taken
  address `-2`. Assistants can import collections too (`import_into_site`).
- **Text styles**: reorder them by dragging; sizes show their value at each screen width (the formula in a
  tooltip).
- **A stronger rule wins** (classes mode): when another rule overrides a value set on the class, an orange
  alert next to its label names that rule and offers to go to it or to set your value there.
- **Built-in icon names** are translated into the interface language, and searchable in it and in English.
- **Icon library licenses** are shown as soon as a well-known library is added, even offline; libraries
  that could not be reached are read again when the connection comes back.
- **Translate the site's information and menus**: in Localization › Data, a site's own information and
  menus (address, link labels…) are listed and translated like page texts; a translation is used wherever
  the same text appears (machine translation and review included).

### Fixes
- **Preview in the workspace**: its bar (screen sizes, reload, open in a window, Close) was hidden under the
  editor toolbar. Fixed.
- **Truncated labels** in the Styles panel in thirteen languages (German to Turkish): shorter words, measured
  in the interface font with a safety margin, so every label and button reads in full. Russian is now shown
  in the interface font (Geist Cyrillic) instead of a system font, and Align and Justify no longer share
  one Russian name.
- **Editing a text that contains a clock**: typing at the end of the text went into the clock and was
  lost, and saving wrote the current time into the page. The clock now stays in one piece while you type,
  and keeps its own text.
- **Pattern message**: a field whose pattern has its own message (`pattern: { regex, message }`, as Pages
  CMS allows, and as Revel writes for Color fields) now shows that message instead of "Invalid format".
- **Deleting a site from its right-click menu** did nothing: the menu was gone before the confirmation and the
  action lost the site's path. Fixed.
- **Drives without a trash** (USB stick, network or external drive): instead of silently failing, Revel offers
  **Show folder** or **Delete permanently**.
- **Deleting a site on Windows**: clicking "Move to trash" could do nothing. Deletion now runs off the
  window's thread; Revel releases the site first (editor, canvas, preview) and checks before moving anything
  that no file of the site is open in another program. If one is, nothing is moved and a message says which
  kind of program to close. The folder is checked again after the trash.
- **Layer names**: a title drawn as a monogram shows its spoken name (`aria-label`); an empty `span` keeps
  its name; a component's default label is one text, not a number.
- **Shared title**: the site name is no longer added twice when the page title already contains it
  ("MATV — Portfolio | MATV" becomes "MATV — Portfolio").

## v0.9.0

### Eyecandy Demo
- New **Eyecandy Demo** template: an exhibition in seven rooms about motion, built only with Revel's
  tools. Split-letter headline on a spring, liquid-chrome drop, pixel trail and cursor-following glows,
  liquid "drops" navigation bar, marquee bands, word-by-word manifesto, split-flap numbers, a pinned
  horizontal gallery fed by the CMS, stickers to throw (momentum, collisions, elastic edges), a map that
  reveals an aurora under the pointer, a real-time glTF object with material layers, a specimen of the
  four motion moments, a departure board with a live clock, a full-screen menu and a contact form opened
  as overlays, light and dark themes.
- Pieces collection (10 entries, Color field for the tint, optional 3D object), filterable pieces page,
  piece layout with an unveiled cover, 3D viewer, carousel, next piece and more pieces.
- 33 generative renders made for the template (shaders, Clifford attractor, chrome, velvet, glass with
  dispersion) and two Khronos glTF objects (CC BY 4.0).
- **Pre-installed on first install**: Revel creates Eyecandy Demo in the projects folder the first time it
  starts with no site (French if Revel is in French, English otherwise). Existing users are not affected.

### Per-layer styles (new default)
- Each layer now carries its own settings: changing an element changes only that element. Sharing is
  explicit, through named text styles, site colors and components. Classes remain available as an
  advanced mode in Revel's settings.
- Hover and press states are shown and edited on the layer itself; the Hover/Press presets in
  Interactions write into those states. They now work with interactions and components.
- **Text styles**: "Text style" row at the top of Styles › Text (create from a layer, follow, update
  the style with the layer's values, detach). Values coming from a style are shown in violet. Text style
  names are unique.
- **Settings › Styles**: Text styles, Colors, Fonts and Classes in one section below General (Sizes
  removed).
- **Themes**: edit the luminance and contrast of the light and dark themes; add your own themes (start
  from light or dark, hue, intensity, main color, palette editable color by color, contrast preview);
  choose what visitors see first.
- **Theme switch** tool: button, menu or icons, chosen themes, names shown or hidden, choice remembered.
- **Switch to per-layer styles**: offered once when a site built with classes is opened (and always in
  Settings › Styles › Classes), with a preview of what moves, what becomes a text style and what stays
  as site CSS, and a check that the site looks the same. One undo step.
- **Group into classes**: the reverse conversion, with exact or close values.
- Ready-made blocks arrive without shared classes; their texts take the site's text styles.
- **Templates written per layer**: the catalog (`catalog/`) holds each template as a Revel document
  written per layer, in both languages and both color themes, editable in Revel like any site. With
  classes enabled, a new site from a template is grouped into classes (same rendering). All 27 templates
  were rebuilt and checked against their sources (computed styles at two widths, French, light, dark,
  classes).
- `revel layers <dir> [--dry-run]`: switch a site to per-layer styles from the command line;
  `revel templates-compile <sources> <catalog>`: build the catalog from the Nunjucks sources.
- Component variants no longer affect other elements that share the root class.

### Interface (1.0 audit)
- **New Revel logo** in the app, its icon and the installers (light version everywhere; Settings ›
  General › Logo switches the top bar mark to the dark version).
- **Insert** panel (formerly Add): ten groups (Layout, Text, Media, Navigation, Interactive, CMS, Forms,
  Shop, Sections, Code); less used tools behind "N more", remembered per group; search finds them all.
  Columns removed (Grid or a horizontal Stack).
- New **Cart badge** tool: cart icon with the number of items, linked to the cart page, hidden count
  while the cart is empty.
- **Assets** panel: Components, Media and Styles views. Styles lists the site's text styles (click:
  the selected layer follows the style) and colors (click: text color; right-click: background,
  border, copy). "Individual assets" in the panels menu shows Components, Assets and Styles as three
  panels.
- Framer's vocabulary: Insert, Stack, Frame, Text, Hero, Navigation, Slideshow, Cookie banner, Theme
  switch, FAQ, Filters, Effects, Variables.
- Styles: wrapping, truncation and text outline under "Wrapping and more"; outline under "Outline";
  folds open by themselves when one of their settings is used.
- Image settings: thumbnail, file name and size, Replace and a menu (Media, address, show in Media,
  remove); "Media on hover" folded.
- **Versions**: a version's detail says in plain words what changed (page texts and images, elements
  added or moved, text style values, colors, content fields, media, site settings); files and line
  diffs under "Technical details".
- Duplicate settings removed: one "Heading" entry in Tag (the level is set by Level); one source field
  for videos.
- `revel import-check` tells rewritten markup (same text) from lost text.
- **Site name, description, address and language** are entered once, in Settings › General (new
  Description field). Site information shows them read-only with a link to the General field, and follows
  every change; SEO uses the General description, and "Site name in page titles" replaces the separate
  display name. Custom code moved from Publish to General.
- Menu links are edited in Styles (navigation bar selected) as well as in Settings › Navigation.
- Collection lists have a single Filter (field, then Is / Contains, then the value).
- Less used settings folded: Code, Field group and Blocks under "Advanced" when adding a CMS field;
  cursor, pointer events and isolation in Effects; hover, keys and sound of Tabs. Settings that only apply
  in one context (consent role, component content slot, ticker loop) are offered only there.
- **One list model** everywhere (slideshow and carousel images, navigation and menu links, tool parts,
  form fields): 32 px rows with thumbnail, name and detail; Duplicate and Remove on hover; right-click
  menu (Rename F2, Address, Replace and Crop for images, Duplicate Ctrl+D, Select on the page, Remove);
  Delete and Enter keys; name and link address edited in place with a double-click. Image sizes shown.
- The Variables panel is now **Template code**, in an "Advanced" section of the panels menu.
- **Curve** menu for animations: ready-made curves, a custom curve (drag the handles or type four
  numbers) and a **spring** (time and bounce).

### Imports and icons
- Import pages from another Revel site or from HTML files; import components from a Revel site, a
  `.revel-component` file or HTML files; export a component.
- Icon libraries: Revel's icons built in; Lucide, Tabler, Phosphor, Heroicons, Feather or any GitHub
  repository; search, pages of results, chosen icons copied into the site.

### Tools and content
- **Custom scroll animation**: opacity, scale, X, Y, rotation and blur go from one value to another while
  scrolling; follows the element, its section or the page; start and end points, smoothing, speed. X and
  Y take pixels or a percentage of the element's size (type `%`).
- **Drag**: keep the element in its container, its section or the page; elastic edge; back to its place
  on release.
- **Overlays** in Actions: "Open as overlay" (centered or next to the trigger, backdrop color and opacity,
  fade / rise / zoom, close on outside click, lock page scroll) and "Close the overlay". Built on the
  browser's top layer; Escape, focus kept inside and returned, reduced motion respected; readable without
  JavaScript.
- CMS **Color**, **Link** and **Gallery** fields, written in a form Pages CMS reads and edits too
  (pattern-checked text, group of URL / text / new tab, list of images). A Link field placed on the page
  becomes a link.
- Imports convert more template code into Revel settings: counters become filtered counts, "first item"
  variables become one-item lists, reversed lists become a date sort. Eleventy layouts outside
  `_includes/layouts` are found.
- Forms: message or page shown after sending, and recipient, per form.
- List filters bound to a collection field (buttons built from its values).
- Archive / unarchive a CMS entry; "Published" state shown in lists.
- "Add hosting" with a first free publication on GitHub Pages.
- Settings centered at every window width; "Backup" renamed "Versions".
- Components created from a list card, with one variable per field; number, choice and icon
  variables; CMS field outside a list; navigation bar links and form fields edited in place.
- Templates are read from the Revel repository online.

### Fixes
- Switching to per-layer styles keeps the rules that style a collection entry's body (rich text placed by
  a layout); grouping into classes no longer fails on sites with several groups.
- Interactions no longer crash after an animation; missing tooltips added.
- Dialogs stay above floating panels in narrow windows.
- Settings pages: a change in one part (General) is seen at once by the other parts (Site information,
  SEO).
- A filtered collection list no longer reloads its settings endlessly (field lists stayed empty).
- Several minor issues from the 1.0 audit (P6–P16): the top bar keeps the view tabs centered when
  undo/redo are hidden; text in buttons, tabs and fields sits on whole pixels at every zoom level;
  Framer imports keep variable fallbacks and the values read by kept rules (text sizes match the
  original); the canvas sends the page texts again after a refresh.

### License
- Revel is released under the MIT license.
