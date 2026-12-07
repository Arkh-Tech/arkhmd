import type { SearchView } from './search.js';

// Only presentation state, keyed by Rust's non-reused session IDs. No paths,
// HTML, resource permissions, IPC, storage or document identity decisions here.
const MAX_DETAILS = 4096;
export type ReadingView = {
  top: number;
  extent: number;
  width: number;
  zoom: string;
  details: boolean[];
  search: SearchView;
};

function extent(element: Element): number {
  return Math.max(0, element.scrollHeight - element.clientHeight);
}

export function captureReading(doc: Document, search: SearchView): ReadingView | undefined {
  const scrolling = doc.scrollingElement;
  if (!scrolling) return undefined;
  const details = doc.querySelectorAll<HTMLDetailsElement>('#markdown-content details');
  const states: boolean[] = [];
  for (let i = 0; i < Math.min(details.length, MAX_DETAILS); i++) states.push(details[i].open);
  return { top: Math.max(0, scrolling.scrollTop), extent: extent(scrolling), width: scrolling.clientWidth,
    zoom: doc.documentElement.getAttribute('data-reader-zoom') ?? '100', details: states, search };
}

export function restoreDetails(doc: Document, saved: ReadingView): void {
  const details = doc.querySelectorAll<HTMLDetailsElement>('#markdown-content details');
  for (let i = 0; i < Math.min(details.length, saved.details.length, MAX_DETAILS); i++) details[i].open = saved.details[i];
}

export function restorePosition(doc: Document, saved: ReadingView): void {
  const scrolling = doc.scrollingElement;
  if (!scrolling) return;
  const limit = extent(scrolling);
  const zoom = doc.documentElement.getAttribute('data-reader-zoom') ?? '100';
  const sameLayout = scrolling.clientWidth === saved.width && zoom === saved.zoom;
  const top = sameLayout ? saved.top : saved.extent > 0 ? saved.top / saved.extent * limit : 0;
  scrolling.scrollTop = Math.min(limit, Math.max(0, top));
}

export function createReadingViews() {
  const views = new Map<number, ReadingView>();
  return {
    remember(id: number | null, doc: Document | null | undefined, search: SearchView): void {
      if (id === null || !doc) return;
      const saved = captureReading(doc, search);
      if (saved) views.set(id, saved);
    },
    get(id: number | null): ReadingView | undefined { return id === null ? undefined : views.get(id); },
    retain(ids: readonly number[]): void {
      const live = new Set(ids);
      for (const id of views.keys()) if (!live.has(id)) views.delete(id);
    },
  };
}
