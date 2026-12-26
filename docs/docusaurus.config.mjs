import {existsSync, readFileSync} from 'node:fs';

function release(platform) {
  const manifest = new URL('./static/downloads/' + platform + '/manifest.json', import.meta.url);
  return existsSync(manifest) ? JSON.parse(readFileSync(manifest, 'utf8')) : null;
}
const site = new URL(process.env.SITE_URL || 'https://eldiron.com/');

const imageAlt = 'Eldiron: First Light — torchlight on the river below the bridge to the tavern at dusk.';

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
          path: 'news',
          routeBasePath: 'news',
          blogTitle: 'News',
          blogDescription: 'Release notes and news from Eldiron: First Light.',
          blogSidebarCount: 0,
          showReadingTime: false,
        },
        theme: {customCss: './src/css/custom.css'},
        gtag: {trackingID: 'G-35R29223CG', anonymizeIP: true},
      },
    ],
  ],
  themeConfig: {
    image: 'img/first-light-social.jpg',
    metadata: [
      {property: 'og:site_name', content: 'Eldiron: First Light'},
      {property: 'og:type', content: 'website'},
      {property: 'og:image:type', content: 'image/jpeg'},
      {property: 'og:image:width', content: '1200'},
      {property: 'og:image:height', content: '630'},
      {property: 'og:image:alt', content: imageAlt},
      {name: 'twitter:image:alt', content: imageAlt},
      {name: 'robots', content: 'max-image-preview:large'},
    ],
    colorMode: {defaultMode: 'dark', disableSwitch: true},
    navbar: {
      title: 'Eldiron: First Light',
      logo: {src: 'img/toolbar-lantern.png', alt: '', width: 40, height: 48},
      items: [
        {to: '/#downloads', label: 'Download', position: 'right', className: 'download-link', activeBaseRegex: '^$'},
        {to: '/guide/', label: 'Guide', position: 'right'},
        {to: '/#features', label: 'Features', position: 'right', activeBaseRegex: '^$'},
        {to: '/#screenshots', label: 'Screenshots', position: 'right', activeBaseRegex: '^$'},
        {to: '/#styles', label: 'Styles', position: 'right', activeBaseRegex: '^$'},
        {to: '/news/', label: 'News', position: 'right'},
        ...communityLinks.map(link => ({...link, position: 'right'})),
      ],
    },
    footer: {
      style: 'dark',
      links: [
        {label: 'Home', to: '/'},
        {label: 'Download', to: '/#downloads'},
        {label: 'Creator’s guide', to: '/guide/'},
        {label: 'News', to: '/news/'},
        ...communityLinks,
      ],
      copyright: 'Eldiron: First Light by Markus Moenig',
    },
  },
};

export default config;
