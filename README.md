<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="apps/revel-app/logo/revel-sombre.svg">
    <img src="apps/revel-app/logo/revel-clair.svg" width="104" height="104" alt="Revel">
  </picture>
</p>

<h1 align="center">Revel</h1>

<p align="center">
  <b>Design, animate and publish real websites.</b><br>
  No code, no account, no subscription. Your site is plain HTML that you own and host anywhere.
</p>

<p align="center">
  <a href="https://github.com/matv-studio/Revel/releases"><img alt="Latest release" src="https://img.shields.io/github/v/release/matv-studio/Revel?include_prereleases&label=release&color=7c5cff&style=flat-square"></a>
  <img alt="Windows, macOS, Linux" src="https://img.shields.io/badge/Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-desktop-0b0a0f?style=flat-square">
  <img alt="15 languages" src="https://img.shields.io/badge/interface-15%20languages-ff5a36?style=flat-square">
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-c6ff3d?style=flat-square&labelColor=0b0a0f"></a>
</p>

<p align="center">
  <a href="https://github.com/matv-studio/Revel/releases"><b>Download</b></a> ·
  <a href="#meet-eyecandy">Eyecandy demo</a> ·
  <a href="#what-you-can-do">Features</a> ·
  <a href="#install">Install</a> ·
  <a href="#first-steps">First steps</a> ·
  <a href="#for-developers">Developers</a>
</p>

<p align="center">
  <img src="docs/readme/eyecandy.webp" width="880" alt="Eyecandy Demo, the site Revel installs on first launch: a giant split-letter headline over a liquid chrome drop, then a pinned horizontal gallery of generative pieces">
</p>

> **Version 1.0.0.** First stable release. Revel keeps your site in plain files and its versions on your
> computer; keep a copy of important sites all the same.

## Why Revel

<table>
  <tr>
    <td width="33%" valign="top">
      <h3>🎨 Visual, for real</h3>
      Layers, styles, breakpoints, components and a CMS, edited on the page itself. If you know Webflow,
      Framer or Figma, you already know how it works.
    </td>
    <td width="33%" valign="top">
      <h3>✺ Motion without code</h3>
      Appear, text, hover, press, loop and scroll animations, springs, drag, overlays, 3D objects,
      page transitions. Set on any layer, played by a few kilobytes of script.
    </td>
    <td width="33%" valign="top">
      <h3>📦 Yours, everywhere</h3>
      Everything runs on your computer. The site is standard files: publish to any SFTP host or GitHub
      Pages, or copy the folder wherever you like. It keeps working without Revel.
    </td>
  </tr>
</table>

## Meet Eyecandy

The first time Revel starts, it creates **Eyecandy Demo** in your projects folder: an exhibition in seven
rooms about motion, made only with Revel's tools. Open it, take it apart, reuse anything.

<table>
  <tr>
    <td width="50%"><img src="docs/readme/eyecandy-hero.webp" alt="Eyecandy hero in the dark theme: EYE CANDY in huge letters over a chrome drop"></td>
    <td width="50%"><img src="docs/readme/eyecandy-gallery.webp" alt="Pinned horizontal gallery of generative pieces, driven by the page scroll"></td>
  </tr>
  <tr>
    <td><sub><b>Arrival.</b> Split letters on a spring, a pixel trail, glows that follow the cursor, a liquid navigation bar.</sub></td>
    <td><sub><b>Pieces.</b> A pinned horizontal gallery fed by the CMS: add a piece and it joins the line.</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/readme/eyecandy-touch.webp" alt="Stickers to throw around a desk, next to an image that reveals another one under the pointer"></td>
    <td width="50%"><img src="docs/readme/eyecandy-light.webp" alt="The same site in the light theme"></td>
  </tr>
  <tr>
    <td><sub><b>Touch.</b> Stickers to throw (momentum, collisions, elastic edges) and a map that hides an aurora.</sub></td>
    <td><sub><b>Light and dark.</b> Every color follows the theme; visitors switch with one tap.</sub></td>
  </tr>
</table>

## What you can do

<table>
  <tr>
    <td width="55%"><img src="docs/readme/editor.webp" alt="Revel's editor: pages and layers on the left, the page in the middle, the selected layer's styles on the right"></td>
    <td valign="top">
      <h3>Build on the page</h3>
      Place sections, text, images, buttons and ready-made blocks; write directly in the page. Each layer
      carries its own styles, shared on purpose through text styles, site colors and components (classes
      stay available as an advanced mode). Every screen size is set separately.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>Animate everything</h3>
      Four moments on any layer (appear, hover, press, scroll) plus loops and text effects, with ready-made
      curves, custom curves and springs. Custom scroll animations follow an element, its section or the page.
      Overlays, drag, tabs, accordions, carousels, Lottie, 3D models and pixel canvases are tools, not code.
    </td>
    <td width="55%"><img src="docs/readme/motion.webp" alt="The Effects panel: a custom scroll animation moving a track from 0 to minus 100 percent"></td>
  </tr>
  <tr>
    <td width="55%"><img src="docs/readme/templates.webp" alt="The New site gallery: templates by trade, with their palettes"></td>
    <td valign="top">
      <h3>Start from 28 templates</h3>
      Agency, restaurant, shop, clinic, event, portfolio, 3D gallery and more, written per layer, in light and
      dark, in English and French. Share your own as a file or a GitHub catalog.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>Content, languages, shop</h3>
      A CMS compatible with Pages CMS (text, images, galleries, colors, links), a site map with broken-link
      checks, multilingual sites with on-device machine translation, a cart with Stripe or PayPal links,
      forms received by email.
    </td>
    <td width="55%"><img src="docs/readme/cms.webp" alt="The CMS: the Pieces collection of Eyecandy Demo with its fields"></td>
  </tr>
</table>

<details>
<summary><b>Publish, import, work with others</b></summary>

- **Publish.** A guided first publication to your host (OVHcloud, o2switch, Infomaniak, Hostinger, IONOS or any
  SFTP host) or to GitHub Pages; then one click. Checks before each publication, rollback, domain and form help.
- **Import.** A folder of HTML pages, a live site from its address (Framer included), a Webflow export and its CMS,
  a Figma file, a WordPress export, a Git repository or an Eleventy project. Sites that need building (SvelteKit,
  Next.js, Astro, Hugo, Jekyll…) are built by Revel. Imported sites become editable in the panels.
- **AI assistants.** Claude, ChatGPT, LM Studio, Open WebUI and others can edit your site through a local connector
  (MCP), at your request.
- **Versions and teams.** Save versions, compare them in plain words, go back. Work together through a shared
  network folder or an online repository; changes in different places merge, conflicts are a click.

</details>

## Install

1. Open the [releases page](https://github.com/matv-studio/Revel/releases) and take the most recent one.
2. Under "Assets", download **one** file, the one for your computer:

| Your computer | File |
|---|---|
| Windows 10 or 11 | `Revel_…_x64-setup.exe` |
| Mac with Apple silicon (M1, M2, M3, M4…) | `Revel_…_aarch64.dmg` |
| Mac with an Intel processor | `Revel_…_x64.dmg` |
| Linux (any recent distribution) | `Revel_…_amd64.AppImage` |

<details>
<summary>Which Mac do I have? What are the other files for?</summary>

Apple menu › "About This Mac" shows "Chip Apple M…" or "Processor Intel".

The `.app.tar.gz` and `latest.json` files are used by automatic updates: no need to download them.
`SHA256SUMS.txt` lists the SHA-256 checksum of every file, to check a download
(`sha256sum -c SHA256SUMS.txt --ignore-missing` on Linux, `shasum -a 256 -c SHA256SUMS.txt --ignore-missing`
on macOS). Versions up to 1.0.1 also offered `.msi`, `.deb` and `.rpm` installers and one `.sig` file per
update package.

</details>

<details>
<summary><b>First launch: your system's warning</b></summary>

Revel is not yet signed with a publisher certificate, so your system warns you the first time:

- **Windows**: on "Windows protected your PC", click "More info", then "Run anyway".
- **macOS**: open the `.dmg` and drag Revel to Applications. On first launch macOS refuses to open it: go to
  System Settings › Privacy & Security, scroll to the message about Revel and click "Open Anyway". On macOS 14
  or older, right-click Revel › "Open" is enough.
- **Linux (AppImage)**: make the file executable (right-click › Properties › "Allow executing", or
  `chmod +x Revel_*.AppImage`), then double-click it. On Ubuntu, if nothing happens, install FUSE 2:
  `sudo apt install libfuse2t64` (Ubuntu 24.04 and later) or `sudo apt install libfuse2` (Ubuntu 22.04).

</details>

## First steps

1. **Open Eyecandy Demo, create or bring a site.** The home screen lists your sites. "New site" starts from a
   blank page or a template; "Import" brings an existing site; "Open a site" reopens a Revel site.
2. **Edit.** Pages, components, media and layers on the left; the page in the middle; the selected layer's
   styles and effects on the right. Double-click a text to write. "Insert" offers the elements to place.
3. **Preview.** "Preview" shows the site as visitors will see it, before anything goes online.
4. **Publish.** "Publish" guides you the first time, then updates the site in one click.

The built-in guide opens from the "?" button in the editor, and every setting explains itself when you hover it.
The interface speaks 15 languages (Settings › General).

<details>
<summary><b>Updates</b></summary>

Revel looks for a new version at each launch (since 0.6.0). When one is found, a "Version x.y.z" button appears
at the top right; Settings › Updates installs it and restarts Revel. Each update is checked against its signature
before it is installed. Pre-releases are offered only if "Receive pre-releases" is checked in Settings › Updates.

</details>

<details>
<summary><b>Your data</b></summary>

Your sites stay in folders you choose on your computer. Revel has no account, measures nothing and sends nothing
on its own, apart from looking for updates and reading the template catalog (on GitHub). It connects elsewhere
only when you ask: publishing to your host, downloading a translation language or a Google font, importing from a
link, Figma or Webflow, checking your domain, using your GitHub account. Passwords and access tokens are kept in
your system's secure keychain, never in a file.

</details>

<details>
<summary><b>Project status</b></summary>

Revel moves forward in steps; the first seven are done (foundations, opening and publishing a site, visual editor,
content and complete sites, AI assistants, direct publishing, finishing touches, imports). The current step adds
tools as needs arise and polishes the interface toward 1.0. Code signing, which will remove the first-launch
warnings, is planned. Details in [docs/PLAN.md](docs/PLAN.md) and the decisions in
[docs/DECISIONS.md](docs/DECISIONS.md) (in French), release notes in [docs/RELEASE-NOTES.md](docs/RELEASE-NOTES.md).

</details>

A problem, an idea? Open an [issue](https://github.com/matv-studio/Revel/issues).

## For developers

<details>
<summary>Architecture, crates, tests</summary>

Revel is written in Rust: a [Tauri 2](https://tauri.app) desktop app, a [Leptos](https://leptos.dev) interface
compiled to WebAssembly, and a core split into independent libraries.

| Folder | Role |
|---|---|
| `crates/revel-model` | Site document (versioned schema, migrations) |
| `crates/revel-edit` | Reversible editing commands, undo/redo history |
| `crates/revel-render` | Static site generation, page rendering for the editor, site runtime scripts |
| `crates/revel-style` | Style sheets: parsing, writing, breakpoints |
| `crates/revel-markup` | Template reading (Nunjucks/Jinja) into Revel's tree |
| `crates/revel-project` | Project on disk: site document, content, data, build |
| `crates/revel-cms` | Markdown/YAML content compatible with Pages CMS |
| `crates/revel-assets` | Images (AVIF, WebP, JPEG, PNG), social images |
| `crates/revel-import` | Imports: Eleventy, static HTML, live sites, Webflow, Figma, WordPress; style flattening |
| `crates/revel-deploy` | Publishing: hosts, capabilities, warnings |
| `crates/revel-dns` | Domain names |
| `crates/revel-git` | Git and GitHub: versions, teamwork, branch publishing, sign-in, GitHub Pages |
| `crates/revel-build` | Building sites that need it (Node.js, Hugo, Jekyll) before import |
| `crates/revel-translate` | Offline machine translation (OPUS-MT models) |
| `crates/revel-mcp` | MCP server for AI assistants |
| `crates/revel-i18n` | Interface text in 15 languages (Fluent) |
| `crates/revel-protocol` | Messages between the interface and the core |
| `crates/revel-core` | Services shared by the app, the CLI and the MCP server; site templates |
| `apps/revel-app` | Desktop app (Tauri 2) |
| `apps/revel-ui` | Interface (Leptos, WebAssembly); design system: [docs/DESIGN.md](docs/DESIGN.md) |
| `apps/revel-cli` | `revel` command line (import, build, audit, templates) |
| `templates/`, `catalog/` | Template sources (Nunjucks) and the compiled catalog the app reads |
| `docs/` | Architecture, plan, decisions, step details |

Details: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

```sh
cargo test --workspace                          # all tests
cargo run -p revel-cli -- info                  # command line
cargo tauri dev                                 # the app (from apps/revel-app; tauri-cli and trunk required)
revel templates-compile templates catalog       # rebuild the template catalog
```

The Rust version is pinned by `rust-toolchain.toml`. End-to-end tests (Linux): `tools/editor-e2e.mjs` (the
interface in Chromium, connected to a real core by `revel canvas-serve --bridge`) and `tools/app-e2e.mjs` (the
app itself, through `tauri-driver`); exact commands are in `.github/workflows/ci.yml`. Installers are built by
the *Installateurs* workflow, tags by the *Étiquette* workflow. Each finished step has a `step-N` tag.

</details>

## License

Revel is free software under the [MIT license](LICENSE): use, copy, modify and redistribute it, commercial use
included, as long as the copyright notice and the license text are kept. Third-party components keep their own
licenses: [docs/LICENCES-TIERCES.md](docs/LICENCES-TIERCES.md).

## Code signing policy

Windows installer signing, team roles and privacy: [Code signing policy](docs/CODE-SIGNING-POLICY.md).
