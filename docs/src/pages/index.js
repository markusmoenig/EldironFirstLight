import React, {useState} from 'react';
import useBrokenLinks from '@docusaurus/useBrokenLinks';
import Layout from '@theme/Layout';
import Head from '@docusaurus/Head';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import useBaseUrl from '@docusaurus/useBaseUrl';
import Link from '@docusaurus/Link';
import patrons from '../patrons.json';
import counts from '../library-counts.json';
import githubSponsors from '../github-sponsors.json';
import Rigging from '../components/Rigging';
import Screenshots from '../components/Screenshots';
import threeViews from '../three-views.json';
import innkeeper from '../innkeeper.json';
import css from './index.module.css';

const locations = [
  ['Overland', 'valley', 'Cross the timber bridge and follow the torchlit road to the fork.', 'A bridge above a ravine leads to the crypt gate and tavern'],
  ['Tavern', 'tavern', 'Turn right at the fork. The Innkeeper offers lanterns and healing by the hearth.', 'A timber gallery over a glowing tavern fireplace'],
  ['Crypt', 'styles/crypt-0', 'Head north past the gravestones and enter the Crypt. Inspect the Warden, then try the locked east door. Open its graph to see where the key check leads.', 'A torch lights a stone arch and a skeleton beyond it'],
];

const styles = [
  ['First Light', 'Warm torchlight falls across the stone floor. Cool mist fills the next room.'],
  ['Classic', 'A sixteen-color palette breaks the shadows into bands of color.'],
  ['Gothic', 'Deep shadows and grain give the stonework a rougher surface.'],
  ['Storybook', 'Soft light and ink outlines pick out the edges of the room.'],
  ['Woodcut', 'Two inks turn the light and shade into a print.'],
];

function Frame({src, alt, play = false}) {
  const image = useBaseUrl('/img/' + src + '.png');
  return (
    <div className={css.frame}>
      <div className={play ? css.landscape : css.scene}>
        <img src={image} alt={alt} loading="lazy" />
      </div>
    </div>
  );
}

function CreatorNote() {
  return (
    <section className={css.note} aria-labelledby="note-title">
      <div className={css.kicker}>A note from Markus</div>
      <h2 id="note-title">Why First Light?</h2>
      <p>
        After more than five years of trying to make Eldiron a general-purpose RPG creator
        that does everything for everyone, I give up on the “everything” part.
      </p>
      <p>
        I built <a href="https://ultimaterpg.app/">Ultimate RPG Creator</a> to help fund Eldiron.
        It’s a tool for making top-down adventures in the spirit of <em>Ultima IV</em> and <em>Ultima V</em>.
        I have a great time developing it. What surprises me is how much fun I have actually <em>using</em> it. There’s a lot to be said for specializing.
      </p>
      <p>
        After a lot of thought, I’ve decided to focus Eldiron on first-person RPGs.
        With <strong>Eldiron: First Light</strong>, I want to recapture the magic of <em>Dungeon Master</em>, <em>Ultima Underworld</em> and <em>Daggerfall</em> in one easy-to-use but <strong>VERY</strong> powerful package.
      </p>
      <p className={css.support}>
        Thank you to everyone who continues to support First Light through the <a href="https://www.patreon.com/eldiron">Eldiron Patreon</a>.
        Every purchase of Ultimate RPG Creator also helps fund Eldiron.
        If you’ve contributed more than $20 on Patreon, contact me on the <a href="https://discord.gg/ZrNj6baSZU">Eldiron Discord</a> to
        claim your free Ultimate RPG Creator license.
      </p>
    </section>
  );
}

const features = [
  ['tiles', 'Built-in tiles', '/guide/artwork/',
    `Paint with ${counts.brushes} pixel-art brushes in ${counts.categories} categories. Choose which tiles block movement. Copy a tile or animation frame, edit it and paste it back across your game.`],
  ['actors', 'Actors', '/guide/libraries/',
    `Start with ${counts.actors} actors or design heroes and NPCs in the Character Creator. Rig weapons and shields for eight directions. Portraits follow each character into dialogue and trade.`],
  ['items', 'Items', '/guide/libraries/#place-an-item',
    `Choose from ${counts.items} starter items. Stock a shop, hide a key in a chest or turn grain into flour and bake a loaf of bread.`],
  ['spells', 'Spells', '/guide/libraries/#make-a-spell-that-consumes-an-item',
    `Customize ${counts.spells} spells or invent your own. Choose the ingredients, mana cost and how far a fireball reaches.`],
  ['terrain', 'Terrain', '/guide/terrain/',
    'Raise a hill, carve a valley and paint a road through it. Keep the plan open as you walk the route in 3D.'],
  ['buildings', 'Buildings', '/guide/floors/',
    'Cut an arch one to three tiles wide and fit it with double doors. Build a tavern with a gallery, choose the roof tiles and hang a sign.'],
  ['lighting', 'Light and time', '/guide/lighting/',
    'Drag the clock from noon to dusk. Set the color, reach and flicker of each torch along the road.'],
  ['behavior', 'Visual scripting', '/guide/behavior/',
    'Give each event its own graph. Check for a key, test the player’s dexterity or leave a clue when the lock won’t budge.'],
];

function Features() {
  const path = useBaseUrl('/img/feature-');
  return (
    <section id="features" className={css.showcase} aria-labelledby="features-title">
      <h2 id="features-title">Features</h2>
      <ul className={css.features}>
        {features.map(([art, title, guide, text]) => (
          <li key={art}>
            <Link to={guide}>
              <img src={path + art + '.png'} width={136} height={68} loading="lazy" alt="" />
              <h3>{title}</h3>
              <p>{text}</p>
            </Link>
          </li>
        ))}
      </ul>
    </section>
  );
}

function Characters() {
  return (
    <section id="characters" className={css.showcase} aria-labelledby="characters-title">
      <h2 id="characters-title">Character rigging &amp; animation</h2>
      <p className={css.comparisonIntro}>
        Heroes and NPCs share a humanoid rig. <Link to="/guide/libraries/#equip-a-humanoid">Equip a sword and shield</Link> and
        they follow the hands in all eight directions. You can <Link to="/guide/artwork/#place-the-hands">adjust each grip</Link> frame by frame.
      </p>
      <Rigging />
      <h2>Meet the Innkeeper</h2>
      <p className={css.comparisonIntro}>
        The Character Creator draws the portrait and sprite together. Change the Innkeeper’s hair or vest
        and you’ll see it when he gives directions or sells you a lantern.
      </p>
      <Screenshots shots={innkeeper} comparison />
    </section>
  );
}

function Tour() {
  const [place, visit] = useState(0);
  const [, src, , alt] = locations[place];
  return (
    <section id="world" className={css.spread} aria-labelledby="tour-title">
      <div className={css.copy}>
        <div className={css.kicker}>In play</div>
        <h2 id="tour-title">The starter world</h2>
        <div className={css.places} role="group" aria-label="Preview a location">
          {locations.map(([name, , description], i) => (
            <button key={name} type="button" aria-pressed={place === i} onClick={() => visit(i)}>
              <span aria-hidden="true">{['I', 'II', 'III'][i]}</span>
              <span><strong>{name}</strong>{description}</span>
            </button>
          ))}
        </div>
        <p>Start with an empty room in <Link to="/guide/brass-seal/">The Brass Seal tutorial</Link>. Build a lock and key puzzle, meet the Warden and download the finished adventure.</p>
        <p>Try the <Link to="/guide/libraries/">starter libraries</Link>. Place the Scout in the tavern, recruit a companion or aim a fireball in the Crypt.</p>
        <p>Curious how the bridge works? <Link to="/guide/authoring/">Rebuild the starter world</Link> with floor plans and brush numbers. Then <Link to="/guide/floors/#building-materials">give the tavern a new sign</Link>.</p>
        <Link to="/guide/first-walk/">Take your first walk →</Link>
      </div>
      <Frame src={src} alt={alt} play />
    </section>
  );
}

function StyleGallery() {
  const [index, choose] = useState(0);
  return (
    <section id="styles" className={css.spread} aria-labelledby="styles-title">
      <div className={css.copy}>
        <div className={css.kicker}>Rendering styles</div>
        <h2 id="styles-title">One room, five looks</h2>
        <p>Switch styles to see the same moment in the Crypt through a different set of inks, colors and lighting.</p>
        <div className={css.tabs} role="group" aria-label="Rendering style">
          {styles.map(([name], i) => (
            <button key={name} type="button" aria-pressed={i === index} onClick={() => choose(i)}>{name}</button>
          ))}
        </div>
        <p className={css.caption} aria-live="polite">{styles[index][1]}</p>
        <Link to="/guide/styles/">Make your own style →</Link>
        <p>Choose the artwork separately. Try the <Link to="/guide/artwork/">original sprites and the First Light set</Link> with the same lighting.</p>
      </div>
      <Frame src={'styles/crypt-' + index} alt={'The Crypt in the ' + styles[index][0] + ' style'} />
    </section>
  );
}

function Downloads() {
  const {siteConfig: {customFields: {desktopRelease, macRelease}}} = useDocusaurusContext();
  const base = useBaseUrl('/downloads/desktop/');
  const mac = useBaseUrl('/downloads/mac/');
  return (
    <section id="downloads" className={css.downloads} aria-labelledby="downloads-title">
      <h2 id="downloads-title">Download First Light</h2>
      <p>Free alpha releases · Keep a backup of your projects while the file format evolves.</p>
      {desktopRelease && desktopRelease.version !== '0.3.0' && (
        <p>Using 0.3.0 or earlier on Windows or portable Linux? Download the latest version here once to resume automatic updates.</p>
      )}
      <div className={css.platforms} data-mac={Boolean(macRelease && desktopRelease)}>
        {macRelease && (
          <div>
            <h3>macOS</h3>
            <p>
              Apple silicon and Intel · macOS {macRelease.minimum} or later.
              Open the disk image and drag First Light to Applications.
              Use <Link to="/guide/updates/#macos">Check for Updates…</Link> in the app.
            </p>
            <a download href={mac + macRelease.file}>Mac .dmg · {macRelease.version}</a>
          </div>
        )}
        {desktopRelease && (
          <>
            <div>
              <h3>Windows</h3>
              <p>64-bit Intel or AMD. Extract the ZIP and run Eldiron First Light.exe. The editor checks for updates at startup.</p>
              <a download href={base + 'eldiron-first-light-x86_64-pc-windows-msvc.zip'}>Windows ZIP · {desktopRelease.version}</a>
            </div>
            <div>
              <h3>Linux x86-64</h3>
              <p>
                <strong>Choose the portable archive for in-app updates</strong>, including on Arch Linux.
                First Light checks automatically. Select <Link to="/guide/updates/#windows-and-portable-linux">Update &amp; Restart</Link> to install.
              </p>
              <a download href={base + 'eldiron-first-light-x86_64-unknown-linux-gnu.tar.gz'}>Portable .tar.gz · {desktopRelease.version}</a>
            </div>
            <div>
              <h3>Debian &amp; Ubuntu</h3>
              <p>Choose the amd64 .deb if you prefer to update through <Link to="/guide/updates/#debian-and-ubuntu">APT</Link>. For in-app updates, use the portable archive.</p>
              <a download href={base + 'eldiron-first-light_amd64.deb'}>Debian .deb · {desktopRelease.version}</a>
            </div>
          </>
        )}
      </div>
      <p>
        <Link to="/guide/updates/">Installation and updates</Link> ·{' '}
        <Link to="/news/">News</Link>
        {desktopRelease && <> · <a href={base + 'SHA256SUMS.txt'}>Windows &amp; Linux checksums</a></>}
        {macRelease && <> · <a href={mac + 'SHA256SUMS.txt'}>Mac checksums</a></>}
      </p>
      <p>{macRelease ? 'An iPad version is in development.' : 'macOS and iPad versions are in development.'}</p>
    </section>
  );
}

function SupporterCredits() {
  return (
    <section className={css.credits} aria-labelledby="credits-title">
      <h2 id="credits-title">Thank you to my supporters</h2>
      <dl>
        {Object.entries(patrons).map(([tier, names]) => (
          <div key={tier}>
            <dt className={css.kicker}>{tier}</dt>
            <dd>
              <ul>
                {names.map(name => <li key={name}>{name}</li>)}
              </ul>
            </dd>
          </div>
        ))}
        <div>
          <dt className={css.kicker}>GitHub Sponsors</dt>
          <dd>
            <ul>
              {githubSponsors.map(login => (
                <li key={login}><a href={'https://github.com/' + login}>@{login}</a></li>
              ))}
            </ul>
          </dd>
        </div>
      </dl>
      <div className={css.supportLinks}>
        <a href="https://www.patreon.com/eldiron">Support on Patreon →</a>
        <a href="https://github.com/sponsors/markusmoenig">Sponsor on GitHub →</a>
      </div>
    </section>
  );
}

function NotesOnAI() {
  return (
    <section id="notes-on-ai" className={css.note} aria-labelledby="ai-title">
      <h2 id="ai-title">Notes on AI</h2>
      <p>
        I get asked a lot whether I use AI to develop Eldiron.
      </p>
      <p>
        I started programming when I got my first Commodore 64 at the age of 12.
        More than 40 years later, I still enjoy writing and reviewing code.
        I’m a little less excited about writing my twentieth UI system.
      </p>
      <p>
        I design the APIs and write core modules myself. I use AI to help with repetitive
        work and to write specialized code where it makes sense. English isn’t my first
        language, so I find it especially helpful when I’m writing the documentation.
      </p>
      <p>
        As long as I understand my source code and stay in control of what goes into Eldiron,
        AI is just another tool.
      </p>
    </section>
  );
}

export default function Home() {
  const {siteConfig} = useDocusaurusContext();
  const url = siteConfig.url + siteConfig.baseUrl;
  const description = 'Build a retro RPG in first person, 2.5D or isometric view. Paint maps and script adventures with visual tools on macOS, Windows and Linux.';
  const software = {
    '@context': 'https://schema.org',
    '@type': 'SoftwareApplication',
    name: siteConfig.title,
    applicationCategory: 'DeveloperApplication',
    operatingSystem: ['macOS', 'Windows', 'Linux'],
    url,
    description,
    image: url + siteConfig.themeConfig.image,
    screenshot: url + 'img/mixed.png',
    downloadUrl: url + '#downloads',
    softwareHelp: url + 'guide/',
    releaseNotes: url + 'news/',
    author: {'@type': 'Person', name: 'Markus Moenig'},
  };
  const headerImage = useBaseUrl('/img/overland-header.webp');
  const links = useBrokenLinks();
  links.collectAnchor('downloads');
  links.collectAnchor('styles');
  links.collectAnchor('features');
  links.collectAnchor('screenshots');
  links.collectAnchor('characters');
  links.collectAnchor('world');
  links.collectAnchor('notes-on-ai');
  return (
    <Layout title="Retro RPG Creator" description={description}>
      <Head>
        <script type="application/ld+json">{JSON.stringify(software)}</script>
      </Head>
      <main className={css.home}>
        <header className={css.hero}>
          <img
            className={css.heroScene}
            src={headerImage}
            width={1024}
            height={704}
            fetchPriority="high"
            alt="Overland at midnight. A torchlit bridge leads to the crypt gate and tavern."
          />
          <div className={css.wrap}>
            <div className={css.title}>
              <h1>Eldiron<span>First Light</span></h1>
              <p>Paint your world tile by tile. Play in <Link to="/guide/perspective/">first person, 2.5D top down or isometric</Link>.</p>
              <div className={css.actions}>
                <Link className={css.start} to="#downloads"><i aria-hidden="true" />Download</Link>
                <Link to="/guide/">Open the guide →</Link>
              </div>
            </div>
          </div>
        </header>
        <CreatorNote />
        <Features />
        <section id="screenshots" className={css.showcase} aria-labelledby="views-title">
          <h2 id="views-title">One scene, three views</h2>
          <p className={css.comparisonIntro}>
            The same bridge in Overland at dusk. <Link to="/guide/perspective/#set-the-project-view">Choose a view for your game</Link> and change it on any map.
          </p>
          <Screenshots shots={threeViews} comparison />
        </section>
        <Characters />
        <section className={css.showcase} aria-labelledby="screenshots-title">
          <h2 id="screenshots-title">Screenshots</h2>
          <p className={css.comparisonIntro}>Open a screenshot for a closer look or follow its caption to the guide.</p>
          <Screenshots />
        </section>
        <div className={css.wrap}>
          <Tour />
          <StyleGallery />
          <Downloads />
          <SupporterCredits />
        </div>
        <NotesOnAI />
      </main>
    </Layout>
  );
}
