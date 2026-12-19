import React from 'react';
import MDXComponents from '@theme-original/MDXComponents';
import useBaseUrl from '@docusaurus/useBaseUrl';

function Screenshot({file, alt}) {
  const src = useBaseUrl('/img/' + file);
  return (
    <p>
      <a href={src} aria-label={'View full size. ' + alt}>
        <img src={src} alt={alt} />
      </a>
    </p>
  );
}

export default {...MDXComponents, Screenshot};
