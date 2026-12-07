import { createElement } from 'react';
import { createRoot } from 'react-dom/client';
import { Mascot } from 'page-mascot';

const host = document.getElementById('beaver');
createRoot(host).render(createElement(Mascot, {
  directions: './beaver-directions.webp',
  reactions: './beaver-reactions.webp',
  label: 'beaver',
  size: 60,
}));
