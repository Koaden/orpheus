/*
 * Drawings after Lucide (https://lucide.dev), ISC License.
 * Copyright (c) Lucide Contributors. Permission to use, copy, modify, and/or distribute
 * this software for any purpose with or without fee is hereby granted, provided that the
 * above copyright notice and this permission notice appear in all copies.
 */
const drawings = {
  "arrow-left": '<path d="M19 12L5 12M12 19L5 12L12 5"/>',
  "chevron-down": '<path d="M6 9L12 15L18 9"/>',
  "chevron-left": '<path d="M15 18L9 12L15 6"/>',
  "chevron-right": '<path d="M9 6L15 12L9 18"/>',
  circle: '<circle cx="12" cy="12" r="10"/>',
  "circle-check":
    '<circle cx="12" cy="12" r="10" fill="currentColor" stroke="none"/><path d="M8 12.5l2.8 2.8L16.5 9.5" stroke="var(--color-on-accent)"/>',
  "circle-plus": '<circle cx="12" cy="12" r="10"/><path d="M8 12h8M12 8v8"/>',
  download: '<path d="M12 15V3M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l5 5 5-5"/>',
  pencil:
    '<path d="M21.2 6.8a2.8 2.8 0 0 0-4-4L3.8 16.2a2 2 0 0 0-.5.8l-1.3 4.4a.5.5 0 0 0 .6.6l4.4-1.3a2 2 0 0 0 .8-.5zM15 5l4 4"/>',
  heart:
    '<path d="M19 14c1.5-1.5 3-3.2 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.8 0-3 .5-4.5 2-1.5-1.5-2.7-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4 3 5.5l7 7z"/>',
  computer: '<rect x="2" y="3" width="20" height="14" rx="2"/><path d="M8 21h8M12 17v4"/>',
  devices:
    '<path d="M18 8V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h8M10 19v-3.96 3.15M7 19h5"/><rect x="16" y="12" width="6" height="10" rx="2"/>',
  phone: '<rect x="5" y="2" width="14" height="20" rx="2"/><path d="M12 18h.01"/>',
  library: '<path d="m16 6 4 14M12 6v14M8 8v12M4 4v16"/>',
  plus: '<path d="M5 12h14M12 5v14"/>',
  home: '<path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"/><path d="M3 10a2 2 0 0 1 .7-1.5l7-6a2 2 0 0 1 2.6 0l7 6a2 2 0 0 1 .7 1.5v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
  "list-plus": '<path d="M11 12L3 12M16 6L3 6M16 18L3 18M18 9L18 15M21 12L15 12"/>',
  more: '<circle cx="12" cy="5" r="1.5" fill="currentColor" stroke="none"/><circle cx="12" cy="12" r="1.5" fill="currentColor" stroke="none"/><circle cx="12" cy="19" r="1.5" fill="currentColor" stroke="none"/>',
  next: '<path d="M4 6.4C4 5.2,5.3 4.5,6.3 5.1L14.8 10.7C15.8 11.3,15.8 12.7,14.8 13.3L6.3 18.9C5.3 19.5,4 18.8,4 17.6Z" fill="currentColor" stroke="none"/><rect x="17.2" y="5" width="2.8" height="14" rx="1.4" fill="currentColor" stroke="none"/>',
  pause:
    '<rect x="6" y="4" width="4" height="16" rx="1" fill="currentColor" stroke="none"/><rect x="14" y="4" width="4" height="16" rx="1" fill="currentColor" stroke="none"/>',
  play: '<path d="M7 5.5C7 3.9 8.6 3.1 9.9 3.9L19.2 10.3C20.4 11.1 20.4 12.9 19.2 13.7L9.9 20.1C8.6 20.9 7 20.1 7 18.5Z" fill="currentColor" stroke="none"/>',
  "panel-left-close":
    '<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M9 3v18M16 15l-3-3 3-3"/>',
  "panel-left-open":
    '<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M9 3v18M14 9l3 3-3 3"/>',
  previous:
    '<path d="M20 6.4C20 5.2,18.7 4.5,17.7 5.1L9.2 10.7C8.2 11.3,8.2 12.7,9.2 13.3L17.7 18.9C18.7 19.5,20 18.8,20 17.6Z" fill="currentColor" stroke="none"/><rect x="4" y="5" width="2.8" height="14" rx="1.4" fill="currentColor" stroke="none"/>',
  queue: '<path d="M4 6L20 6M4 12L20 12M4 18L14 18"/>',
  repeat:
    '<path d="M17 2L21 6L17 10M3 11L3 10C3 7.79 4.79 6 7 6L21 6M7 22L3 18L7 14M21 13L21 14C21 16.21 19.21 18 17 18L3 18"/>',
  "repeat-one":
    '<path d="M17 2L21 6L17 10M3 11L3 10C3 7.79,4.79 6,7 6L21 6M7 22L3 18L7 14M21 13L21 14C21 16.21,19.21 18,17 18L3 18"/><path d="M11 10.5L12.5 9.5L12.5 14.5"/>',
  search: '<circle cx="11" cy="11" r="8"/><path d="M21 21L16.7 16.7"/>',
  settings:
    '<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/>',
  shuffle:
    '<path d="M18 14L22 18L18 22M18 2L22 6L18 10M2 18L3.4 18C4.7 18,5.9 17.4,6.7 16.3L12.8 7.7C13.5 6.6,14.8 6,16.1 6L22 6M2 6L4 6C5.5 6,6.9 6.9,7.6 8.2M22 18L16 18C14.7 18,13.5 17.3,12.7 16.2L12.2 15.4"/>',
  volume: '<path d="M11 5L6 9H2v6h4l5 4zM15.5 8.5a5 5 0 0 1 0 7M19 5a10 10 0 0 1 0 14"/>',
  image:
    '<rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.1-3.1a2 2 0 0 0-2.8 0L6 21"/>',
  trash:
    '<path d="M3 6h18M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2M10 11v6M14 11v6"/>',
  x: '<path d="M18 6L6 18M6 6l12 12"/>',
  user: '<circle cx="12" cy="8" r="4"/><path d="M4 21a8 8 0 0 1 16 0"/>',
  lyrics:
    '<path d="M12 3a3 3 0 0 0-3 3v5a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3M5 11a7 7 0 0 0 14 0M12 18v3"/>',
  maximize: '<path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7"/>',
  disc: '<circle cx="12" cy="12" r="10"/><circle cx="12" cy="12" r="2"/>',
  grip: '<path d="M5 9h14M5 15h14"/>',
};

export function icon(name) {
  const svg = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${drawings[name]}</svg>`;
  const template = document.createElement("template");
  template.innerHTML = svg;
  return template.content.firstChild;
}

/** Puts the icons the page asks for in its `data-icon` attributes. */
export function drawIcons(root) {
  for (const node of root.querySelectorAll("[data-icon]")) {
    node.prepend(icon(node.dataset.icon));
  }
}
