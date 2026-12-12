# Getting started

Revel builds a website without writing code: you place elements on the page, set them up in the panels, then publish. Everything happens on your computer; nothing is sent anywhere without your consent.

## Create or open a site

1. On Revel's home screen, choose **New site**.
2. Name it and pick a template: **Blank**, or one of Revel's templates (showcase, blog, shop, portfolio…), written per layer, in light and dark.
3. Revel opens the **Editor**. Your recent sites stay on the home screen.

Each site card shows a picture of its home page, taken again after each publication and each synchronisation. **Thumbnail** (right-click the card) picks a colour instead, or takes the picture again now.

On first install, Revel creates **Eyecandy Demo** in the projects folder: a demo site (scroll animations, dragging, 3D, overlays, CMS) to open, take apart and reuse.

A Revel site opens with **Open a site**, or by dropping its folder on the home screen. An existing site comes in with **Import**:

- **Folder**: a folder of HTML pages (hand-made, or an unzipped Webflow code export) or an Eleventy project. Each page keeps its address; the shared header and footer go into a layout, the styles into the Styles panel. Webflow export: add the collections' CSV files (CMS › collection › Export) or a Webflow API token to bring in the CMS content.
- **Link**: the address of a live site (made with Framer, Webflow or anything else). Revel reads its pages and copies its images, fonts and styles into the projects folder; appear animations become Revel animations.
- **Git repository**: paste a repository address (`https://github.com/account/site`, or a folder's: `…/tree/main/docs`). Revel copies it into the projects folder, history included, then imports it. A site that needs building (SvelteKit, Next, Astro, Hugo, Jekyll…) can be built by Revel (**Build**: the tools it needs are downloaded once, then kept in **Settings › Build tools**); you can also import its published site or the folder produced by its build. Your team's repository in a shared folder is picked with **Folder…**.
- **Figma**: the file link (Share › Copy link) and a personal access token (Figma › Settings › Security › Personal access tokens). Choose the frames: each one becomes a page, the first one is the home page.
- **WordPress**: the export file (Tools › Export › All content). Posts become a collection, pages keep their address, images are copied from the site.

At the end, the dialog shows what was brought in and the points to check, then opens the site in the editor.

**Into an open site**: **Pages › Import pages…** (right-click in the panel, or the button at its foot) brings pages from another Revel site or from HTML files; **Components › Import component…** brings components from a Revel site, a component file (`.revel-component`) or HTML files (each file becomes a component). What they use comes along (components, the styles of their classes, variables, images and fonts); nothing in your site is overwritten: a taken address gets `-2`, an identical component or file is reused, a class whose styles differ is renamed. Imported HTML pages take your site's layout. From a Revel site, the dialog also lists its **collections**: tick one to bring it with its items, fields and page template; a collection the chosen pages read comes with them (with “Bring what these pages use”). A taken collection name or folder gets `_2`. **Export component…** (right-click a component) writes a component file to share. One undo cancels the whole import.

## The editor

- **In the middle, the canvas**: the page as it will be published. A click selects an element; Shift+click adds another one to the selection.
- **On the left**: **Pages** (site pages and collection pages) and **Assets** (components, media, the site's text styles and colors), then **Layers** (the page tree) and **Insert**. **Separate asset tabs** (Revel settings › Editor, or the panels menu): components, media and styles in three tabs of their own; the files tab is then called **Media**.
- **On the right**: **Styles** (look of the selected element) and **Effects** (animations and actions).
- **At the top**: the screens (desktop, tablet, phone), zoom, preview and **Publish**.

Panels can move: drag a tab to another column, or onto the canvas to make it a window.

## Insert elements

1. Select where to add (a section, a block).
2. In **Insert**, double-click an element or drag it onto the page. A group's less used tools are behind “N more”; search finds them all.
3. **Ready-made sections** (hero, features, FAQ, form…) add a whole section. Each layer of the block gets its own settings, and its texts take the site's text styles (Heading 2, Body…).

To move an element, drag it on the page or in **Layers**. Alt+drag makes a copy.

The items of a **Ticker**, a **Slideshow**, **Tabs** or a menu are set in **Styles**: **Add an image** (or a tab, a link), replace, reorder, remove. In an **Accordion**, choosing a closed panel (or something inside it, in Layers or on the canvas) opens it on the canvas while it is selected, without changing the site; on the published site its content slides open and closed.

- **Ticker**: one layer and one menu. Its items are texts, images or icons, typed in place; the **separator** (none, a text or an icon, and its spacing) is placed by the tool between the items. **Edit items** and **Edit separator** select them all to style them at once.
- **Clock**: shows the time, the date, both, or the **year** alone (for “© 2026”); seconds, 12-hour clock, a **time zone** (the visitor's or a city's), the language, and the text shown without script.
- **Horizontal scroll** (Insert › Interactive): its items move sideways while the page scrolls, the element staying pinned; direction, length, pinned position, smoothing, stop on an item, progress bar, phones (same, swipe or stacked).
- **Drag zone** (Insert › Interactive): every item inside can be dragged, with the zone's settings (axis, elastic edge, momentum, collisions, back on release, bring to front, random tilt). An item can change a setting for itself in **Effects › Drag**; the zone's values show in orange.

## Set the look

The look is set in **Styles**, per **layer**: setting an element only changes it.

1. Select the element.
2. Set layout, spacing, size, text, background, border, effects.
3. A **blue** label is set on this layer; an **orange** label is inherited (from a wider screen or from the normal state); a **violet** label comes from the layer's **text style**. Click a label to see where the value comes from, or to remove it.

**Screens**: pick tablet or phone at the top; what you set then only applies to that screen and smaller ones.

**States**: the menu next to the layer's name sets hover, pressed, focus, or “Current page” on a link; it also offers the states of the two layers around it (“Hover on Card”). The canvas shows the state while you set it. **Effects › Hover** and **Press** presets write into these states.

**Text styles**: shared text settings (font, size per screen, line height…). The **Text style** row at the top of **Text** applies one, detaches the layer from it (its look is kept), updates the style with the layer's values, or creates one from the layer. A value set on the layer changes this layer only. **Settings › Styles › Text styles** lists, edits, renames, duplicates and deletes them; drag the handle of a row to reorder them. Sizes show the value at each screen width (hover for the formula).

**Colors and themes**: in a color picker, **+** adds the color to the site colors. **Settings › Styles › Colors** lists the themes (light, dark, and themes you add, such as a pink one) with their luminance and contrast, then every color with one column per theme. **New theme** builds a palette from a tint and a main color; click a color to adjust it. **Visitors see** chooses the theme of the first visit. The **Theme switch** tool lets visitors choose (button, menu or icons), and the moon button of the toolbar shows the site in any theme. Fonts are managed in **Settings › Styles › Fonts**.

**Masonry**: the grid layout button stacks items of different heights in columns, without gaps; “Columns in turn” places them in order, one column after the other.

**Classes (advanced)**: **Settings › Editor › Classes** brings back styles per class, as in Webflow: every element with the same class changes together, and the **Classes** panel lists them. When a stronger rule elsewhere wins over a value set on the class, an orange alert appears next to its label: it names that rule and offers to go to it or to set your value there. A site built with classes is offered **Switch to per-layer styles** when it opens (the published site stays the same; one undo step); **Settings › Styles › Classes** offers it again, and **Group layers into classes** goes the other way.

## Text

- **Double-click** a text to type on the page. **Enter** confirms, **Shift+Enter** adds a line break, **Esc** cancels.
- Select words: a bar offers **bold**, *italic*, **link** and **span** (a part of the text styled on its own).
- The **Text** field at the top of **Styles** also edits the selected element's text.

## Images and media

1. Add an **Image**, then **Choose an image** in **Styles**.
2. Import your files in **Assets › Media** (drag and drop). Revel makes light images for each screen.
3. Write an **alternative text**: it describes the image to people who cannot see it.

**Videos**, **Lottie animations** (`.json` or `.lottie` file) and documents are added the same way. In **Media**, a video shows a frame of the film and its length; the play button on its thumbnail plays it on the spot, without sound. Its details play it with sound (Space to play or pause, ← → to move by 5 seconds, loop, full screen) and give its length, size and format.

**On click** (in **Styles**, for an image or a video): **Enlarge** shows it large over the page, closed with Esc, a click beside it or ×. It grows from its place (**Zoom**), fades in or appears at once; the backdrop colour is yours; **Gallery** lets visitors go through the other enlarged media of the same section with the arrows, the ← → keys or a swipe, with the caption (alternative text) and the counter (“3 / 9”). **Open the file** opens it at its largest size in a new tab; **Link** puts it in a link whose address you then set. The same action is in **Interactions**; **Preview** shows it. A **Hover reveal** shows a second image on hover (sketch, then finished work): entirely, up to the pointer or around it.

**Icons**: in **Styles**, **Library** chooses where icons come from: Revel's own, Lucide, or other libraries added in Revel settings › **Icon libraries** (Tabler, Phosphor, Heroicons, Feather in one click, or any public GitHub repository of SVG files). Search by name; the chosen icon is copied into your site.

## Components

A component is a piece of page reused everywhere (header, footer, card, service, tool). Right-click an element in the layers › **Create component**. Editing the component changes all its uses; each use can have its own texts, images and links (its **properties**, in **Styles**) and variant (hover, pressed…). In the component canvas, arrows link the primary variant to the variants taken by a gesture; **+ › On click…** creates a variant taken on click on the component.

**Slot**: in the component, the **Content slot** switch of an element (a card's list of tools, a service's points) lets each use put its own content there. On the page, **Edit here** copies the component's content into the use to change it there only; **Back to the component content** undoes it.

The CMS is for content that has its own page (projects, articles); blocks of a page, even repeated (services, tools, rankings), are components placed on the page.

## Content (CMS)

1. Open **CMS** at the top. Create a **collection** (Projects, News…) and its **fields** (title, date, image, rich text…).
2. Add **items**: each one is a file of the site, also editable with Pages CMS.
3. In the editor, add a **Collection list**: one element per item. Select a text or an image of the list and link it to a field in **Styles › Linked to the entry**.
4. Each item has its **page**, made from a shared template created with the collection: set it once for all from **Pages**.
5. On that template, **Insert › CMS › Previous / Next** adds a link to the item before or after the page, with its title: choose **Previous** or **Next**, and whether the last item leads back to the first (**Loop**). **Order** is the order of the collection.

A long list can **show first** only a few items (list setting): the rest appears when the visitor reaches the bottom.

A list is filtered by a field: **Filter**, then **Is** (exact value) or **Contains**, then the value. Advanced fields (**Code**, **Field group**, **Blocks**) are under **Advanced** in the add field menu.

A linked date is written the way you want (October 16, 2026, 16.10.2026…); an element can be shown only when a field is set.

**Color** (swatch or hex code), **Link** (address, text, new tab) and **Gallery** (several images) fields: written in a form Pages CMS reads too. A Link field linked on the page becomes a link.

## Animations and actions

- **Effects › Animations**: pick a moment (appear, text, hover, press, loop, scroll), then an animation. Set duration and delay; the ▶ button replays it.
- **Curve**: a ready-made curve, a custom curve (handles or four numbers) or a **spring** (time and bounce; the duration comes from the spring).
- **Scroll › Custom**: each property (opacity, scale, X, Y, rotation, blur) goes from one value to another while scrolling, following the element, its section or the page; X and Y take pixels or a percentage of the element's size (type `%`, for example `-75%`); **Smoothing** softens it, **Speed** scrolls it slower or faster than the page.
- **Drag**: **Zone** (container, section or page) the element stays in, **elastic edge**, **back to its place** on release. In a **Drag zone**, the zone's settings show in orange.
- **Effects › Actions**: a press, a hover or scrolling acts on an element (open a menu, make the header opaque, close a banner).
- **Open as overlay**: the chosen element opens over the page, centered (window, form) or next to what is pressed (menu, tooltip), with a backdrop and an animation; closed by Escape, an outside click or a button set to **Close the overlay**. **Text when open** and **Icon when open** change the button while the overlay is open (Menu → Close, ☰ → ✕).
- **Copy the page address**: **Copied text** (“Link copied”) replaces the button's text for a moment.
- **Settings › General › Page transition**: fade or slide from one page to the next.
- **Settings › General › Smooth scrolling**: the page, or the column under the pointer, glides to its destination with the wheel.
- **Insert › Progress bar**: fills as the column that contains it, or the page, scrolls (“Follows” setting).
- **Follows the visible section** (element containing links to sections of the page): the link of the section being read gets the “Active” state.
- An action can target **the enclosing element of a class**: each card of a list opens on its own.

## Languages

**Localization** adds a language to the site. Texts are translated by hand or automatically, on your computer (language downloaded in **Settings › Automatic translation**). A machine translation is marked in purple until it is reviewed. The **Data** tab lists the site information and menus (address, link labels…): once translated, they are used wherever the same text appears.

## Publish

**Settings › General**: the site's name, description, address and language are written there, once. **Site information** and **SEO** use them (link button to go back to the field); **Site name in page titles** adds it to page titles. **Settings › SEO › Preview** shows how a page appears in Google (computer or phone) and when its link is shared; a page's own title, description and share image are in its **page settings**, with their length (orange beyond what Google shows). **Custom code** added to every page is also in General. A menu's links are edited in **Settings › Navigation** or directly in **Styles**, with the navigation bar selected.

1. **Settings › Publishing**: add a hosting (OVHcloud, o2switch, Infomaniak, Hostinger, IONOS, any SFTP host, or GitHub Pages). Revel guides each step.
2. **Publish** at the top right sends the changed pages. A test version can come before the public site.

   GitHub Pages on the branch that holds your site's sources (one branch only): the site goes into its `docs` folder and the sources stay; GitHub Pages is set to serve `/docs`.
3. **Preview** opens the site as it will be published, animations and links included.

## Undo and versions

- **Ctrl+Z** undoes, **Ctrl+Shift+Z** redoes.
- **Settings › Versions** keeps the site's history: save a version, compare, go back. A version's detail says in plain words what changed (texts of a page, text style, color, content, media); files and lines are under **Technical details**.

## Work as a team

- **Settings › Versions › Team work**: choose **Shared folder** (a folder on the team's network, NAS or server: no account) or **Online repository** (GitHub, GitLab: usable anywhere). The window that turns it on compares both.
- Everyone works on their own copy of the site, then clicks **Sync**: the others' versions come in, theirs go out. Changes made in different places are combined.
- One place changed by two people: choose **Mine** or **Received** for each, then **Apply**.
- The others open the site with **Import › Git repository**, pasting the copied address or using **Folder…**. **Settings › Accounts › Your name** puts each person's name on their versions.
- Online repository: everyone has their own GitHub account, invited to the repository (Settings › Collaborators); GitHub forbids sharing an account.

## Revel updates

- Each time it starts, Revel checks for a newer version; a **Version x.y.z** button then appears at the top right.
- **Settings › Updates** installs it and restarts Revel. Each version is checked by its signature before it is installed.
- **Receive pre-releases** also offers test versions, published before the stable release.

## Useful shortcuts

Keys can be changed in **Settings › Shortcuts**.

| Action | Shortcut |
|---|---|
| Search a command | Ctrl+K |
| Undo, redo | Ctrl+Z, Ctrl+Shift+Z |
| Duplicate, delete | Ctrl+D, Del |
| Parent, child element | Shift+Enter, Enter |
| Wrap in a block | Ctrl+G |
| Fit zoom, 100 % | Shift+1, Shift+0 |
| Hide panels | Ctrl+\ |

The full list is in the **?** menu of the editor bar.
