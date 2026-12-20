// Older versions open /journal/ for updates. Keep article links and feeds alive.
import {copyFileSync, mkdirSync, readdirSync, writeFileSync} from 'node:fs';
import {dirname, join, relative, sep} from 'node:path';

const news = join('build', 'news');
for (const file of readdirSync(news, {recursive: true})) {
  const target = join(news, file);
  const legacy = join('build', 'journal', file);
  if (file.endsWith('index.html')) {
    const url = relative(dirname(legacy), dirname(target)).split(sep).join('/') + '/';
    mkdirSync(dirname(legacy), {recursive: true});
    writeFileSync(legacy, `<!doctype html><meta charset="utf-8"><title>News</title>
<meta http-equiv="refresh" content="0;url=${url}"><a href="${url}">News</a>`);
  } else if (file.endsWith('.xml')) {
    mkdirSync(dirname(legacy), {recursive: true});
    copyFileSync(target, legacy);
  }
}
