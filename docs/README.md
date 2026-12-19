# Eldiron: First Light website

The [First Light website](https://markusmoenig.github.io/EldironFirstLight/) uses Docusaurus. The checked-in images and fonts let you build and read it without a Rust checkout of RPGCore, a GPU or a running editor.

## Publish on GitHub Pages

The [First Light website workflow](../.github/workflows/docs.yml) builds on pushes to `main` and can also run manually from GitHub Actions. Only `main` deploys. GitHub Pages serves the contents of `docs/build/` under `/EldironFirstLight/`. The workflow sets `SITE_URL` to the public URL, including its trailing slash. Local previews default to the root path.

To check the Pages build locally from `docs/`, run `SITE_URL=https://markusmoenig.github.io/EldironFirstLight/ npm run build` after installing dependencies.

## Preview

From this directory with Node.js 20.9 or newer, run

```sh
npm ci
npm start -- --host 127.0.0.1
```

Open [the homepage](http://127.0.0.1:3000/) or [the guide](http://127.0.0.1:3000/guide/). The development server reloads edited pages. Stop it before serving the production build on the same port.

## Maintain the guide

- When an editor workflow changes, update the corresponding page in [how-to](how-to/). Keep plans in [CONCEPT.md](../CONCEPT.md).
- For a new chapter, add a Markdown file with a title and a short description, then add the file stem to [sidebars.mjs](sidebars.mjs). The [searchable index](how-to/index.mdx) uses the sidebar order, labels, titles and descriptions. Include the words creators are likely to search for.
- Link to sibling Markdown files by filename. For a screenshot, use the shared `<Screenshot file="terrain-paint.png" alt="…" />` component as in [Terrain](how-to/terrain.md).
- Refresh the [homepage credits](src/patrons.json) from the Active filter in Patreon’s Relationship manager. Keep only display names grouped by current tier.
- Update [GitHub sponsor handles](src/github-sponsors.json) from the public Current sponsors section on [GitHub Sponsors](https://github.com/sponsors/markusmoenig). Enter usernames without the leading `@`.
- Add dated design notes to [journal](journal/). Give each a stable slug and put `<!-- truncate -->` after the preview. The homepage features a hand-picked article in [index.js](src/pages/index.js).
- Run `npm run build` before sharing changes. The build checks links and anchors. Register new custom React section IDs with `collectAnchor` on the homepage. Run `npm run serve -- --host 127.0.0.1` to check the production build.

## Refresh captures

Run `npm run refresh-images` here after changing the editor or renderer. This step requires the [native build dependencies](../DEVELOPMENT.md) and a GPU. The [refresh script](refresh-images.mjs) runs the relevant Rust tests, copies their PNGs into `static/img/` and refreshes the UI sheet and app icon. Regenerate the app icons first if the lantern changed.

The homepage gallery uses [screenshots.json](src/screenshots.json) for its order, captions and alt text. Use the PNG filename without its extension. The refresh command also builds compact WebP thumbnails.

Review the affected pages and keep the updated captures with the guide. For a new screenshot, add a render to [the editor tests](../src/editor/tests.rs) and register the output under its test name in the refresh script. The website build uses the saved PNGs directly.

The site bundles the editor fonts with their OFL notices under `static/fonts/`. If the fonts change, update both copies.

## Publish desktop downloads

1. Set the new version in `Cargo.toml` and update `Cargo.lock`. The editor offers an update only when the version increases. Keep the release notes in the journal.
2. Push a matching tag such as `rust-v0.1.0`, or run **First Light desktop builds** on `main` with **Update the website downloads** selected. Leave the box clear for a test build that only uploads workflow artifacts.
3. The workflow tests and packages both platforms, signs the update metadata and APT index, tests the repository with APT and replaces `website-desktop.zip` on the rolling `website-desktop-downloads` release. It then triggers **First Light website** on `main`.
4. Check the [download buttons](https://markusmoenig.github.io/EldironFirstLight/#downloads), checksums and **File → Check for Updates…**. Ordinary site deployments reuse the current bundle. Before the first release the site omits the file links.

The publish job requires the repository secrets `FL_UPDATE_SIGNING_KEY` (Ed25519 PEM) and `FL_APT_SIGNING_KEY` (armored OpenPGP secret key). Keep offline backups. The public keys under `packaging/` are pinned by existing installations. Changing either key requires a migration for installed clients.

For a local preview with downloads, extract the current website bundle into `static/downloads/desktop/` before building the site. The directory is ignored by Git. The updater and APT source use the GitHub Pages project URL, so keep those paths available if the site moves.

If you switch between a local root URL and a project path in `SITE_URL`, run `npx docusaurus clear` before rebuilding. Webpack can otherwise reuse font and image paths from the previous build.
