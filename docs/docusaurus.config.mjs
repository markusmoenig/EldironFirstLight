import {existsSync, readFileSync} from 'node:fs';

function release(platform) {
  const manifest = new URL('./static/downloads/' + platform + '/manifest.json', import.meta.url);
  return existsSync(manifest) ? JSON.parse(readFileSync(manifest, 'utf8')) : null;
}
const site = new URL(process.env.SITE_URL || 'http://localhost:3000/');

const communityLinks = [
  {label: 'Patreon', href: 'https://www.patreon.com/eldiron'},
  {label: 'YouTube', href: 'https://www.youtube.com/channel/UCCmrO356zLQv_m8dPEqBUfA'},
  {label: 'GitHub', href: 'https://github.com/markusmoenig/EldironFirstLight'},
  {label: 'Ultimate RPG Creator', href: 'https://ultimaterpg.app/'},
].map(link => ({
  ...link,
  className: 'community-link community-' + link.label.toLowerCase().replaceAll(' ', '-'),
  title: link.label,
  'aria-label': link.label,
}));

/** @type {import('@docusaurus/types').Config} */
const config = {
  title: 'Eldiron: First Light',
  tagline: 'An RPG maker for first-person, 2.5D top-down and isometric games',
  url: site.origin,
  baseUrl: site.pathname,
  trailingSlash: true,
  customFields: {desktopRelease: release('desktop'), macRelease: release('mac')},
  favicon: 'img/lantern.png',
  onBrokenLinks: 'throw',
  onBrokenAnchors: 'throw',
  markdown: {hooks: {onBrokenMarkdownLinks: 'throw'}},
  presets: [
    [
      'classic',
      {
        docs: {
          path: 'how-to',
          routeBasePath: 'guide',
          sidebarPath: './sidebars.mjs',
        },
        blog: {
          path: 'journal',
          routeBasePath: 'journal',
          blogTitle: 'Development journal',
          blogDescription: 'Design and engineering notes from Eldiron: First Light.',
          blogSidebarCount: 0,
          showReadingTime: false,
        },
        theme: {customCss: './src/css/custom.css'},
      },
    ],
  ],
  themeConfig: {
    colorMode: {defaultMode: 'dark', disableSwitch: true},
    navbar: {
      title: 'Eldiron: First Light',
      items: [
        {to: '/#downloads', label: 'Download', position: 'right', className: 'download-link', activeBaseRegex: '^$'},
        {to: '/guide/', label: 'Guide', position: 'right'},
        {to: '/#features', label: 'Features', position: 'right', activeBaseRegex: '^$'},
        {to: '/#screenshots', label: 'Screenshots', position: 'right', activeBaseRegex: '^$'},
        {to: '/#styles', label: 'Styles', position: 'right', activeBaseRegex: '^$'},
        {to: '/journal/', label: 'Journal', position: 'right'},
        ...communityLinks.map(link => ({...link, position: 'right'})),
      ],
    },
    footer: {
      style: 'dark',
      links: [
        {label: 'Home', to: '/'},
        {label: 'Download', to: '/#downloads'},
        {label: 'Creator’s guide', to: '/guide/'},
        {label: 'Development journal', to: '/journal/'},
        ...communityLinks,
      ],
      copyright: 'Eldiron: First Light by Markus Moenig',
    },
  },
};

export default config;
