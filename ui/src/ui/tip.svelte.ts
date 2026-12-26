// One tooltip for the whole window.

import type { Attachment } from 'svelte/attachments';

class Tip {
  text = $state('');
  box = $state.raw<DOMRect>();
  #timer: ReturnType<typeof setTimeout> | undefined;

  show(text: string, node: Element, soon = false) {
    clearTimeout(this.#timer);
    this.#timer = setTimeout(
      () => {
        this.text = text;
        this.box = node.getBoundingClientRect();
      },
      soon ? 120 : 380,
    );
  }

  hide = () => {
    clearTimeout(this.#timer);
    // This may come while the window is being drawn, as something with the focus is taken away.
    if (this.box) queueMicrotask(() => (this.box = undefined));
  };
}

export const shownTip = new Tip();

/** Explains something when the pointer rests on it or it has the focus. */
export function tip(text: string | null | undefined | false): Attachment<HTMLElement | SVGElement> {
  return (node) => {
    if (!text) return;
    const show = () => shownTip.show(text, node);
    const focus = () => node.matches(':focus-visible') && shownTip.show(text, node, true);
    node.addEventListener('pointerenter', show);
    node.addEventListener('focus', focus);
    for (const e of ['pointerleave', 'pointerdown', 'blur']) node.addEventListener(e, shownTip.hide);
    return () => {
      shownTip.hide();
      node.removeEventListener('pointerenter', show);
      node.removeEventListener('focus', focus);
      for (const e of ['pointerleave', 'pointerdown', 'blur']) node.removeEventListener(e, shownTip.hide);
    };
  };
}

/** Shows the whole text of whatever is cut off in here. */
export const tipCut: Attachment<HTMLElement> = (node) => {
  const over = (e: Event) => {
    const cell = (e.target as Element).closest<HTMLElement>('[data-cut]');
    if (!cell || cell.scrollWidth <= cell.clientWidth + 1) return shownTip.hide();
    shownTip.show(cell.dataset.cut || cell.innerText, cell);
  };
  node.addEventListener('pointerover', over);
  node.addEventListener('pointerleave', shownTip.hide);
  return () => {
    node.removeEventListener('pointerover', over);
    node.removeEventListener('pointerleave', shownTip.hide);
  };
};
