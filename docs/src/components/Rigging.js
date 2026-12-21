import React, {useEffect, useRef, useState} from 'react';
import useBaseUrl from '@docusaurus/useBaseUrl';
import demo from '../rigging.json';
import css from './Rigging.module.css';

const {characters, clips, views} = demo;

// Same order as wardrobe() in the native capture.
const outfits = [
  ['Unarmed', 'Base outfit'],
  ['Knife & buckler', 'Leather'],
  ['Sword & shield', 'Plate & helm'],
  ['Axe & shield', 'Chain mail'],
  ['Bow', 'Tunic & hood'],
  ['Staff', 'Robe & hood'],
];

export default function Rigging() {
  const root = useRef(null);
  const images = useBaseUrl('/img/');
  const [actor, selectActor] = useState(0);
  const [view, face] = useState(1);
  const [clip, selectClip] = useState(clips.find(c => c.name === 'Walk'));
  const [playing, play] = useState(false);
  const [visible, show] = useState(false);
  const [tick, seek] = useState(0);
  const next = (i) => (i + 1) % clip.frames.length;

  useEffect(() => {
    const motion = window.matchMedia('(prefers-reduced-motion: reduce)');
    const update = () => play(!motion.matches);
    update();
    motion.addEventListener('change', update);
    const observer = new IntersectionObserver(([entry]) => show(entry.isIntersecting));
    observer.observe(root.current);
    return () => {
      observer.disconnect();
      motion.removeEventListener('change', update);
    };
  }, []);

  useEffect(() => {
    if (!visible || !playing || clip.frames.length === 1) return;
    const timer = setInterval(() => seek(next), clip.ms);
    return () => clearInterval(timer);
  }, [visible, playing, clip]);

  return (
    <div className={css.demo} ref={root}>
      <div className={css.faces} role="group" aria-label="Character preset">
        {characters.map((name, i) => (
          <button key={name} type="button" aria-pressed={actor === i} title={name}
            aria-label={name} onClick={() => selectActor(i)}
            style={{backgroundImage: 'url(' + images + 'character-portraits.png)',
              backgroundPositionX: (100 * i / (characters.length - 1)) + '%'}} />
        ))}
      </div>
      <div className={css.turn}>
        <button type="button" aria-label="Turn left" onClick={() => face((view + views.length - 1) % views.length)}>←</button>
        <span aria-live="polite"><strong>{characters[actor]}</strong> · {views[view]}</span>
        <button type="button" aria-label="Turn right" onClick={() => face((view + 1) % views.length)}>→</button>
      </div>
      <div className={css.lineup} style={{'--sheet': 'url(' + images + 'rigging-' + actor + '.webp)',
        '--row': view, '--start': clip.frames[tick] * outfits.length}}>
        {outfits.map(([name, armor], i) => (
          <div key={name}>
            <span className={css.pose} style={{'--slot': i}} />
            <strong>{name}</strong>
            <span>{armor}</span>
          </div>
        ))}
      </div>
      <div className={css.controls}>
        <div className={css.clips} role="group" aria-label="Animation">
          {clips.map(c => (
            <button type="button" key={c.name} aria-pressed={clip === c}
              onClick={() => {selectClip(c); seek(0);}}>{c.name}</button>
          ))}
        </div>
        <div className={css.playback}>
          <button type="button" disabled={clip.frames.length === 1}
            onClick={() => play(!playing)}>{playing ? 'Pause' : 'Play'}</button>
          <button type="button" disabled={clip.frames.length === 1}
            onClick={() => {play(false); seek(next);}}>Next frame</button>
        </div>
      </div>
    </div>
  );
}
