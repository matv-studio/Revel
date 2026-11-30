# Release notes

Notes for the next draft release, in English. Copy the section into the draft's description when the
installers are built; the draft is published by the maintainer.

## Unreleased (since v0.8.1)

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
- Templates are converted to per-layer styles when a site is created (`revel new --classes` keeps the
  classes).
- Component variants no longer affect other elements that share the root class.

### Imports and icons
- Import pages from another Revel site or from HTML files; import components from a Revel site, a
  `.revel-component` file or HTML files; export a component.
- Icon libraries: Revel's icons built in; Lucide, Tabler, Phosphor, Heroicons, Feather or any GitHub
  repository; search, pages of results, chosen icons copied into the site.

### Tools and content
- Forms: message or page shown after sending, and recipient, per form.
- List filters bound to a collection field (buttons built from its values).
- Archive / unarchive a CMS entry; "Published" state shown in lists.
- "Add hosting" with a first free publication on GitHub Pages.
- Settings centered at every window width; "Backup" renamed "Versions".
- Components created from a list card, with one variable per field; number, choice and icon
  variables; CMS field outside a list; navigation bar links and form fields edited in place.
- Templates are read from the Revel repository online.

### Fixes
- Interactions no longer crash after an animation; missing tooltips added.
- Dialogs stay above floating panels in narrow windows.
- Several minor issues from the 1.0 audit (P6–P16): the top bar keeps the view tabs centered when
  undo/redo are hidden; text in buttons, tabs and fields sits on whole pixels at every zoom level;
  Framer imports keep variable fallbacks and the values read by kept rules (text sizes match the
  original); the canvas sends the page texts again after a refresh.

### License
- Revel is released under the MIT license.
