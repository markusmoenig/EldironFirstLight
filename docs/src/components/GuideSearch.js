import React, {useState} from 'react';
import Link from '@docusaurus/Link';
import {useDocsSidebar, useDocsVersion} from '@docusaurus/plugin-content-docs/client';

function chapters(items) {
  return items.flatMap(item => item.items
    ? chapters(item.items)
    : item.docId && item.docId !== 'index' ? [item] : []);
}

export default function GuideSearch() {
  const [query, setQuery] = useState('');
  const {docs} = useDocsVersion();
  const sidebar = useDocsSidebar();
  const terms = query.trim().toLowerCase().split(/\s+/);
  const matches = chapters(sidebar.items).filter(({label, docId}) => {
    const {title, description} = docs[docId];
    const text = [label, title, description].join(' ').toLowerCase();
    return terms.every(term => text.includes(term));
  });

  return (
    <div className="chapters">
      <label htmlFor="find-chapter">Find a chapter</label>
      <input type="search" id="find-chapter" placeholder="Try terrain, stairs or palettes…"
        value={query} onChange={event => setQuery(event.target.value)} />
      <div role="status">
        {query.trim() && (matches.length
          ? matches.length + ' matching chapter' + (matches.length === 1 ? '' : 's')
          : 'No matching chapters. Try a shorter search.')}
      </div>
      {matches.map(({docId, href}) => (
        <Link key={docId} to={href}>
          <strong>{docs[docId].title}</strong>
          <span>{docs[docId].description}</span>
        </Link>
      ))}
    </div>
  );
}
