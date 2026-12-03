export interface HeadingPosition {
  top: number;
  visible: boolean;
}

// Ignore headings inside closed details. At the end of a scrollable document,
// the final visible section may never cross the usual activation threshold.
export function activeHeading(positions: readonly HeadingPosition[], atEnd: boolean): number {
  let first = -1;
  let current = -1;
  for (const [index, position] of positions.entries()) {
    if (!position.visible) continue;
    if (first === -1) first = index;
    if (atEnd || position.top <= 48) current = index;
  }
  return current === -1 ? first : current;
}

export function sectionCount(count: number): string {
  if (count === 0) return 'Nenhum título neste documento';
  return count === 1 ? '1 seção no documento' : `${count} seções no documento`;
}
