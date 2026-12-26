// Compose the link preview from the same pixels, lantern and fonts as the site.
import sharp from 'sharp';
import {fileURLToPath} from 'node:url';

const asset = name => fileURLToPath(new URL('./static/' + name, import.meta.url));
const width = 1200, height = 630, center = 302;
const background = await sharp(asset('img/overland-header.webp'))
  .resize(width, height, {position: 'center', kernel: 'nearest'}).png().toBuffer();
function gradient(w, h, from, to) {
  return Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}">
    <linearGradient id="d">
      <stop offset="${from}" stop-color="#0d141e"/>
      <stop offset="${to}" stop-color="#0d141e" stop-opacity="0"/>
    </linearGradient>
    <rect width="100%" height="100%" fill="url(#d)"/>
  </svg>`);
}

const glow = Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="600" height="630">
  <defs>
    <radialGradient id="glow">
      <stop stop-color="#fd9832" stop-opacity=".36"/>
      <stop offset="1" stop-color="#fd9832" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <circle cx="302" cy="159" r="131" fill="url(#glow)"/>
  <path d="M51 392H118M486 392H553" stroke="#da9657" stroke-width="2"/>
</svg>`);

const layers = [{input: glow, left: 0, top: 0}];
const sprite = await sharp(asset('img/interface.png'))
  .extract({left: 0, top: 64, width: 20, height: 24}).png().toBuffer();
await sharp(sprite).resize(40, 48, {kernel: 'nearest'}).toFile(asset('img/toolbar-lantern.png'));
const lantern = await sharp(sprite)
  .resize(120, 144, {kernel: 'nearest'}).png().toBuffer();
layers.push({input: lantern, left: center - 60, top: 87});

async function line(text, font, color, tracking, targetWidth, y) {
  const glyphs = await sharp({text: {
    text: `<span foreground="${color}" letter_spacing="${tracking * 1024}">${text}</span>`,
    font: font + ' 120', fontfile: asset(`fonts/${font}-Variable.ttf`), rgba: true,
  }}).png().toBuffer();
  const {data, info} = await sharp(glyphs).resize(targetWidth).png().toBuffer({resolveWithObject: true});
  layers.push({input: data, left: center - targetWidth / 2, top: y - Math.round(info.height / 2)});
}
await line('ELDIRON', 'Cinzel', '#fff0d1', 2, 502, 298);
await line('FIRST LIGHT', 'Cinzel', '#ffbd71', 22, 328, 392);
await line('Retro RPG Creator', 'Roboto', '#f3e4cc', 3, 320, 486);
const logo = await sharp({create: {width: 600, height, channels: 4, background: '#0000'}})
  .composite(layers).png().toBuffer();
await sharp(background).composite([
  {input: gradient(width, height, 0.28, 0.57)},
  {input: logo, top: 0, left: 0},
]).jpeg({quality: 92, chromaSubsampling: '4:4:4'})
  .toFile(asset('img/first-light-social.jpg'));

// Frame the bridge and both banks beside the title in the wide README banner.
const panorama = await sharp(asset('img/overland-header.webp'))
  .resize(984, 420, {kernel: 'nearest'}).png().toBuffer();
const title = await sharp(logo).resize(462).extract({left: 0, top: 32, width: 462, height: 420})
  .png().toBuffer();
await sharp({create: {width: 1440, height: 420, channels: 3, background: '#0d141e'}})
  .composite([
    {input: panorama, left: 456, top: 0},
    {input: gradient(820, 420, 0.63, 1), left: 0, top: 0},
    {input: title, left: 69, top: 0},
  ]).png().toFile(fileURLToPath(new URL('../.github/first-light-banner.png', import.meta.url)));
