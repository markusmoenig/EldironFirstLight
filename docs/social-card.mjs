// Compose the link preview from the same pixels, lantern and fonts as the site.
import sharp from 'sharp';
import {fileURLToPath} from 'node:url';

const asset = name => fileURLToPath(new URL('./static/' + name, import.meta.url));
const width = 1200, height = 630, center = 302;
const background = await sharp(asset('img/bridge-first-person.png'))
  .resize(width, height, {position: 'center', kernel: 'nearest'}).png().toBuffer();
const shade = Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="630">
  <defs>
    <linearGradient id="d">
      <stop stop-color="#0d141e" stop-opacity=".98"/>
      <stop offset=".32" stop-color="#0d141e" stop-opacity=".91"/>
      <stop offset=".57" stop-color="#0d141e" stop-opacity="0"/>
    </linearGradient>
    <radialGradient id="glow">
      <stop stop-color="#fd9832" stop-opacity=".36"/>
      <stop offset="1" stop-color="#fd9832" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <rect width="1200" height="630" fill="url(#d)"/>
  <circle cx="302" cy="159" r="131" fill="url(#glow)"/>
  <path d="M51 392H118M486 392H553" stroke="#da9657" stroke-width="2"/>
</svg>`);

const layers = [{input: shade}];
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
await sharp(background).composite(layers).jpeg({quality: 92, chromaSubsampling: '4:4:4'})
  .toFile(asset('img/first-light-social.jpg'));
