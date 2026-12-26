# Eldiron: First Light website

The [First Light website](https://eldiron.com/) uses Docusaurus. The checked-in images and fonts let you build and read it without a Rust checkout of RPGCore, a GPU or a running editor.

## Publish on GitHub Pages

The [First Light website workflow](../.github/workflows/docs.yml) builds on pushes to `main` and can also run manually from GitHub Actions. Only `main` deploys. GitHub Pages serves the contents of `docs/build/` at the root of `https://eldiron.com/`. The workflow sets `SITE_URL` to the public URL, including its trailing slash. Local previews default to the root path.

Production builds use the original Eldiron Google Analytics property (`G-35R29223CG`) through the classic preset’s `gtag` plugin. Use `npm start` for local browsing without sending visits to Analytics.

To check the Pages build locally from `docs/`, run `SITE_URL=https://eldiron.com/ npm run build` after installing dependencies.

## Character Creator captures

The homepage rigging demo uses the same six outfits as the equipment guide. The image refresh runs `render_rigging` to export twelve native poses in eight directions per preset. It packs each preset into a lossless WebP sheet and copies the clip timings, names and directions to [rigging.json](src/rigging.json). Check the attack from the front and back, pause playback and switch portraits after changing the rig.

The image refresh includes both creator tabs and a comparison of the eight portraits with their game sprites. To preview just those files, run `cargo test --locked --lib render_creator -- --ignored` at the repository root. The homepage’s [Meet the Innkeeper](src/innkeeper.json) section shows the starter Innkeeper in the Appearance tab. The eight portraits above it select the character in the rigging demo. The matching dialogue and shop captures come from `render_libraries`. Keep the same Innkeeper appearance across the three views.

## Preview

From this directory with Node.js 20.9 or newer, run

```sh
npm ci
npm start -- --host 127.0.0.1
```

Open [the homepage](http://127.0.0.1:3000/) or [the guide](http://127.0.0.1:3000/guide/). The development server reloads edited pages. Stop it before serving the production build on the same port.

## Maintain the guide

- When an editor workflow changes, update the corresponding page in [how-to](how-to/). Keep plans in [CONCEPT.md](../concepts/CONCEPT.md).
- For a new chapter, add a Markdown file with a title and a short description, then add the file stem to [sidebars.mjs](sidebars.mjs). The [searchable index](how-to/index.mdx) uses the sidebar order, labels, titles and descriptions. Include the words creators are likely to search for.
- Link to sibling Markdown files by filename. For a screenshot, use the shared `<Screenshot file="terrain-paint.png" alt="…" />` component as in [Terrain](how-to/terrain.md).
- Refresh the [homepage credits](src/patrons.json) from the Active filter in Patreon’s Relationship manager. Keep only display names grouped by current tier.
- Update [GitHub sponsor handles](src/github-sponsors.json) from the public Current sponsors section on [GitHub Sponsors](https://github.com/sponsors/markusmoenig). Enter usernames without the leading `@`.
- Record user-facing changes in [CHANGELOG.md](../CHANGELOG.md) under **Unreleased** as you work. Include any upgrade steps and link to a relevant guide or screenshot when useful.
- Reserve release posts in [News](news/) for milestones. Cover every patch since the last milestone, as in [0.4](news/2026-12-26-first-light-0-4.md). Update the Latest blurb and `releasePost` in [the homepage](src/pages/index.js) and the guide introduction together. Group related changes together and link the published post from the milestone entry in the changelog. Give the post a stable slug and put `<!-- truncate -->` after the preview.
- Run `npm run build` before sharing changes. The build checks links and anchors. Register new custom React section IDs with `collectAnchor` on the homepage. Run `npm run serve -- --host 127.0.0.1` to check the production build.

## Refresh captures

Run `npm run refresh-images` here after changing the editor or renderer. This step requires the [native build dependencies](../DEVELOPMENT.md) and a GPU. The [refresh script](refresh-images.mjs) runs the relevant Rust tests, copies their PNGs into `static/img/` and refreshes the UI sheet and app icon. Regenerate the app icons first if the lantern changed.

The [social card script](social-card.mjs) uses the hill capture to build the 1200 × 630 sharing image and the 1440 × 420 [README banner](../.github/first-light-banner.png). It also extracts the toolbar lantern from the UI sheet. The image refresh runs it automatically. To regenerate just these assets, run `node social-card.mjs` in `docs/` and check the result before committing. The production build uses the checked-in files. The postbuild step keeps older Journal links and feed subscriptions working after the move to News.

The [terrain close-up](how-to/terrain.md#joins) uses `render_terrain_joins`. Compare `target/terrain-joins.png` with `target/terrain-plain.png` from the same camera. Only the first goes into the guide. Check that the dirt path meets the first planks and the centre of the deck stays clear.

The homepage [construction preview](src/construction.json) pairs the Terrain pad and bridge captures from `render_construction` with the selected tavern wing from `render_authoring_materials`. Check the handles in Plan and the matching roof in 3D. The refresh script generates the three WebP thumbnails alongside the other galleries.

The homepage section **One scene, three views** uses `render_three_views`. That test also renders `viewport-cameras.png` for the guide. Keep the player on the same Overland bridge plank, facing the same way at dusk across all three captures. Frame the overhead shots to include the Crypt gate, both sides of the fork, the Tavern entrance and the Traveller. [The comparison list](src/three-views.json) controls their order, captions and thumbnails.

The `render_isometric` test captures the project and map settings plus Overland, Crypt and Tavern through the native camera. Check [Choosing a perspective](how-to/perspective.md) and the gallery when changing camera framing or cutaways.

The homepage header uses the Overland hill at 18:12. The `render_overland_header` test matches the camera in `valley-torchlight.png` and leaves out the Play interface. The refresh script saves the header as a lossless WebP. Keep shading for the title in the homepage CSS. Check that both entrances, both banks and the reflections remain visible on narrow screens.

The homepage comparisons below **One scene, three views** use `canyon-dry` and `canyon-water` from the same test, plus `treasury-billboards` and `treasury-3d` from `render_starter_props`. Keep the camera, clock and flame frame fixed within each pair. Switch both sets of buttons independently with the keyboard and a pointer. The refresh produces compact WebPs for the comparisons and keeps the full-size prop PNGs for the guide.

The eight feature illustrations use the editor’s own sprite frames. The `render_feature_art` test counts the brushes shown under **Tiles** and the starter definitions. Run `npm run refresh-images` after changing either library to refresh [the counts](src/library-counts.json) and artwork together.

The homepage screenshot gallery uses [screenshots.json](src/screenshots.json) for its order, captions, guide links and alt text. Each thumbnail opens the full-size viewer and its caption links to the corresponding task. Use the PNG filename without its extension. The refresh command also builds compact WebP thumbnails.

The `render_brass_seal` test creates the [tutorial](how-to/brass-seal.md) screenshots and saves [the downloadable adventure](static/examples/the-brass-seal.efl). Change the editor steps in [the test](../src/editor/tests/preview.rs) and regenerate both together.

The `render_ceilings` test shows the stone Crypt ceiling, then adds crossed beams and a skylight to the test copy. Check the [ceiling guide](how-to/floors.md#ceilings) after changing map defaults or room overrides.

The `render_authoring_materials` test captures `tavern-add-wing.png` during a drag in Plan + 3D and `timber-house.png` after adding the side entrance. It also generates the [printable starter plans](static/starter-plans.txt) from the example maps. Check the placement list and [rebuild guide](how-to/authoring.md) together after changing the starter.

Review the affected pages and keep the updated captures with the guide. For a new screenshot, add a render to [the editor tests](../src/editor/tests.rs) and register the output under its test name in the refresh script. The website build uses the saved PNGs directly.

The site bundles the editor fonts with their OFL notices under `static/fonts/`. If the fonts change, update both copies.

## Publish desktop downloads

1. Set the new version in `Cargo.toml` and update `Cargo.lock`. The editor offers an update only when the version increases. Move the **Unreleased** notes into a dated entry in [CHANGELOG.md](../CHANGELOG.md). Leave an empty **Unreleased** heading at the top. Skip News for patch previews.
2. Push a matching tag such as `rust-v0.1.0`, or run **First Light desktop builds** on `main` with **Update the website downloads** selected. Leave the box clear for a test build that only uploads workflow artifacts.
3. The workflow tests and packages both platforms, signs the update metadata and APT index, tests the repository with APT and replaces `website-desktop.zip` on the rolling `website-desktop-downloads` release. It then triggers **First Light website** on `main`.
4. Check the [download buttons](https://eldiron.com/#downloads), checksums and **File → Check for Updates…**. Ordinary site deployments reuse the current bundle. Before the first release the site omits the file links.

The publish job requires the repository secrets `FL_UPDATE_SIGNING_KEY` (Ed25519 PEM) and `FL_APT_SIGNING_KEY` (armored OpenPGP secret key). Keep offline backups. The public keys under `packaging/` are pinned by existing installations. Changing either key requires a migration for installed clients.

For a local preview with downloads, extract the current website bundle into `static/downloads/desktop/` before building the site. The directory is ignored by Git. The updater and APT source use `https://eldiron.com/downloads/desktop/`, so keep those paths available if the site moves.

If you switch between a local root URL and a project path in `SITE_URL`, run `npx docusaurus clear` before rebuilding. Webpack can otherwise reuse font and image paths from the previous build.

## Publish the Mac download

Push a matching `rust-v*` tag to start the Mac and Windows/Linux builds together. To publish just the Mac app, run **First Light macOS release** on `main`. Increase the numeric `x.y.z` version in Cargo for each new release. The Mac packaging script uses it for both bundle version fields. Keep Xcode’s marketing version in sync. Never replace a published version with a different build.

The `mac-release` GitHub environment is limited to `main` and release tags. Its encrypted secrets are `FL_MAC_P12` (base64 Developer ID Application identity), `FL_MAC_P12_PASSWORD`, `FL_MAC_API_KEY` (base64 App Store Connect .p8), `FL_MAC_API_KEY_ID`, `FL_MAC_ISSUER` and `FL_MAC_SPARKLE_KEY` (exported Sparkle key). Keep the private keys outside the checkout. Renewing the Apple certificate does not require changing the Sparkle key. Existing installations trust `packaging/mac-update-key.base64`.

The Mac workflow verifies the universal app, signs the app and disk image, waits for Apple, staples the ticket, then signs the DMG and feed for Sparkle. Only verified builds reach the rolling `website-mac-downloads` release. Pages retrieves `website-mac.zip` separately so updating one platform leaves the other downloads intact. For local previews extract that bundle into `static/downloads/mac/`.

Keep the published feed at `https://eldiron.com/downloads/mac/appcast.xml` available when moving the site. Check the DMG on a clean Mac and choose **Check for Updates…** in a previous release before announcing an update.
