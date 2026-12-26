import sharp from 'sharp';
import {copyFileSync, mkdirSync, readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {execFileSync} from 'node:child_process';

const project = new URL('../', import.meta.url);
const construction = JSON.parse(readFileSync(new URL('./src/construction.json', import.meta.url), 'utf8'));
const threeViews = JSON.parse(readFileSync(new URL('./src/three-views.json', import.meta.url), 'utf8'));
const innkeeper = JSON.parse(readFileSync(new URL('./src/innkeeper.json', import.meta.url), 'utf8'));
const captures = {
  render_construction: ['house-wing', 'draw-bridge', 'edit-bridge', 'extend-bridge', 'level-pad'],
  render_directions: ['character-turns'],
  render_rigging: Array.from({length: 8}, (_, i) => 'rigging-' + i),
  render_creator: ['character-creator', 'creator-equipment', 'character-lineup', 'character-portraits', 'innkeeper-creator'],
  render_humanoid: ['humanoid-rig', 'humanoid-gear'],
  render_actor_directions: ['actor-directions', 'actor-grips'],
  render_three_views: ['viewport-cameras', ...threeViews.map(({file}) => file)],
  render_isometric: ['perspective', 'iso-overland', 'iso-crypt', 'iso-tavern'],
  render_tile_blocking: ['tile-blocking'],
  render_ceilings: ['crypt-ceiling','ceiling-brush','ceiling-open'],
  render_brass_seal: ['brass-plan', 'brass-graph', 'brass-text', 'brass-editor', 'brass-choice'],
  render_feature_art: ['tiles', 'actors', 'items', 'spells', 'terrain', 'buildings', 'lighting', 'behavior'].map(name => 'feature-' + name),
  render_prop_modes: ['props-billboards', 'props-3d', 'props-setting'],
  render_starter_props: ['rotate-prop', ...['study', 'torch', 'treasury', 'hearth'].flatMap(name => [name + '-billboards', name + '-3d'])],
  render_art_sets: ['artwork', 'art-first-light', 'art-classic'],
  render_desktop_menu: ['desktop-menu'],
  render_libraries: ['actors', 'actor-art', 'actor-events', 'watch-graph', 'items', 'spells', 'on-use', 'on-cast', 'cast-presets', 'tavern-trade', 'tavern-offer', 'tavern-shop', 'tavern-dialogue', 'spell-aim'],
  render_event_graph: ['event-graph', 'vault-graph'],
  render_crypt_encounter: ['crypt-encounter', 'crypt-rules'],
  render_terrain_joins: ['terrain-joins'],
  terrain_previews: ['valley', 'valley-torchlight', 'water-tool', 'terrain-paint', 'under-bridge'],
  render_authoring_materials: ['openings', 'build-tools', 'timber-house', 'tavern-edit-wing', 'tavern-resize-wing', 'tavern-add-wing', 'house-materials', 'fencing', 'door-landing'],
  render_tavern: ['tavern', 'tavern-wing', 'gallery', 'tavern-plan'],
  render_overland: ['map-settings', 'overland-dusk'],
  render_overland_header: ['overland-header', 'canyon-water', 'canyon-dry'],
  render_previews: ['mixed', 'skeleton'],
  render_style_inspector: ['style-inspector'],
  render_output_palette: ['output'],
  render_styles: [0, 1, 2, 3, 4].map(i => 'styles/crypt-' + i),
};

execFileSync('cargo', ['test', '--locked', '--lib', '--', '--ignored', ...Object.keys(captures)], {
  cwd: fileURLToPath(project), stdio: 'inherit',
});
mkdirSync(new URL('./static/examples/', import.meta.url), {recursive: true});
copyFileSync(new URL('target/the-brass-seal.efl', project), new URL('./static/examples/the-brass-seal.efl', import.meta.url));
copyFileSync(new URL('target/starter-plans.txt', project), new URL('./static/starter-plans.txt', import.meta.url));
copyFileSync(new URL('target/library-counts.json', project), new URL('./src/library-counts.json', import.meta.url));
copyFileSync(new URL('target/rigging.json', project), new URL('./src/rigging.json', import.meta.url));
const images = new URL('./static/img/', import.meta.url);
mkdirSync(new URL('styles/', images), {recursive: true});
for (const name of Object.values(captures).flat()) {
  const source = new URL('target/' + name + '.png', project);
  if (name === 'overland-header' || name.startsWith('rigging-')) {
    await sharp(fileURLToPath(source))
      .webp({lossless: true})
      .toFile(fileURLToPath(new URL(name + '.webp', images)));
  } else {
    // Keep full-size PNGs for the guide. The canyon pair only appears on the homepage.
    if (!name.startsWith('canyon-')) copyFileSync(source, new URL(name + '.png', images));
    if (name.startsWith('canyon-') || name.startsWith('treasury-')) {
      await sharp(fileURLToPath(source))
        .webp({quality: 92, smartSubsample: true})
        .toFile(fileURLToPath(new URL(name + '.webp', images)));
    }
  }
}
copyFileSync(new URL('assets/first-light-ui.png', project), new URL('interface.png', images));
copyFileSync(new URL('apple/Assets.xcassets/AppIcon.appiconset/Mac-32@2x.png', project), new URL('lantern.png', images));

const shots = JSON.parse(readFileSync(new URL('./src/screenshots.json', import.meta.url), 'utf8'));
const thumbnails = new URL('thumbnails/', images);
mkdirSync(thumbnails, {recursive: true});
for (const {file} of [...construction, ...threeViews, ...innkeeper, ...shots]) {
  await sharp(fileURLToPath(new URL(file + '.png', images)))
    .resize(720, 450, {fit: 'contain', background: '#0c1117'})
    .webp({quality: 86})
    .toFile(fileURLToPath(new URL(file + '.webp', thumbnails)));
}

// Rebuild the toolbar lantern and Open Graph card from the refreshed scene.
await import('./social-card.mjs');
