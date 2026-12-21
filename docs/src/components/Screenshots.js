import React, {useRef, useState} from 'react';
import Link from '@docusaurus/Link';
import useBaseUrl from '@docusaurus/useBaseUrl';
import gallery from '../screenshots.json';
import styles from './Screenshots.module.css';

export default function Screenshots({shots = gallery, comparison = false}) {
  const titleId = React.useId();
  const path = useBaseUrl('/img/');
  const viewer = useRef(null);
  const touch = useRef(null);
  const [index, setIndex] = useState(null);
  const [zoom, setZoom] = useState(false);
  const shot = shots[index];

  function show(next) {
    setZoom(false);
    setIndex((next + shots.length) % shots.length);
  }

  function open(event, i) {
    if (!viewer.current?.showModal || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    show(i);
    viewer.current.showModal();
  }

  function centerZoom(event) {
    if (!zoom) return;
    const pane = event.currentTarget.parentElement;
    pane.scrollLeft = (pane.scrollWidth - pane.clientWidth) / 2;
    pane.scrollTop = (pane.scrollHeight - pane.clientHeight) / 2;
  }

  function swipe(event) {
    const start = touch.current;
    touch.current = null;
    if (!start || zoom || event.touches.length) return;
    const end = event.changedTouches[0];
    const dx = end.clientX - start.clientX;
    if (Math.abs(dx) > 50 && Math.abs(dx) > Math.abs(end.clientY - start.clientY)) {
      show(index + (dx < 0 ? 1 : -1));
    }
  }

  return (
    <>
      <div className={comparison ? styles.comparison : styles.galleryGrid}>
        {shots.map(({file, title, alt, guide}, i) => (
          <figure className={styles.screenshot} key={file}>
            <a href={path + file + '.png'} aria-label={`${title}, view full-size screenshot`} onClick={(event) => open(event, i)}>
              <img src={path + 'thumbnails/' + file + '.webp'}
                alt={alt} width="720" height="450" loading="lazy" />
            </a>
            <figcaption>
              {guide ? <Link to={guide}>{title}<span aria-hidden="true"> →</span></Link> : title}
            </figcaption>
          </figure>
        ))}
      </div>
      <dialog ref={viewer} className={styles.screenshotViewer}
        aria-labelledby={titleId} onClose={() => setIndex(null)}
        onClick={(event) => {
          if (event.target === event.currentTarget) event.currentTarget.close();
        }}
        onKeyDown={(event) => {
          if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') {
            event.preventDefault();
            show(index + (event.key === 'ArrowRight' ? 1 : -1));
          }
        }}>
        <form method="dialog" className={styles.viewerToolbar}>
          <h3 id={titleId} aria-live="polite">{shot?.title}</h3>
          <button>Close</button>
        </form>
        {shot && (
          <div className={styles.imagePane} key={shot.file + zoom}
            onTouchStart={(event) => {touch.current = event.touches.length === 1 ? event.touches[0] : null;}}
            onTouchCancel={() => {touch.current = null;}} onTouchEnd={swipe}>
            <img src={path + shot.file + '.png'} alt={shot.alt} className={zoom ? styles.zoomed : undefined}
              onLoad={centerZoom} onClick={() => setZoom(!zoom)} />
          </div>
        )}
        <div className={styles.viewerToolbar}>
          <button aria-label="Previous screenshot" onClick={() => show(index - 1)}>←</button>
          <span>{index + 1} / {shots.length}</span>
          <button onClick={() => setZoom(!zoom)}>{zoom ? 'Fit' : 'Zoom in'}</button>
          <button aria-label="Next screenshot" onClick={() => show(index + 1)}>→</button>
        </div>
      </dialog>
    </>
  );
}
