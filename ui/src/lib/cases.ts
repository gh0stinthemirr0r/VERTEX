// Cases that are edited in one place and added to from another.

import type { Case, CaseItem } from './contract';

/** A case with nothing in it yet. */
export const freshCase = (title: string): Case => ({
  id: '',
  title,
  reference: '',
  contact: '',
  state: 'open',
  summary: '',
  createdAt: 0,
  changedAt: 0,
  items: [],
});

const name = (i: CaseItem) => JSON.stringify([i.at, i.kind, i.title, i.link]);

/** The steps of another version of a case that this one does not have. */
export function lacking(mine: Case, other: Case): CaseItem[] {
  const known = new Set(mine.items.map(name));
  return other.items.filter((i) => !known.has(name(i)));
}
