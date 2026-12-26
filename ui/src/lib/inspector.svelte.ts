// The panel on the right: one thing in detail, with everything it is
// connected to. Following a connection shows the next thing.

import type { Alert, ObjectLink, On, RuleLink } from './contract';

export type Subject =
  | { kind: 'rule'; on: On; rule: RuleLink }
  | { kind: 'object'; on: On; object: ObjectLink }
  | { kind: 'address'; on: On; address: string }
  | { kind: 'alert'; source: string; name: string; alert: Alert; cleared?: number | null }
  | { kind: 'record'; title: string; subtitle: string; fields: [string, string][]; source?: string }
  | { kind: 'device'; source: string };

class Inspector {
  #stack = $state.raw<Subject[]>([]);
  #at = $state(0);

  subject = $derived(this.#stack[this.#at]);
  canGoBack = $derived(this.#at > 0);
  canGoOn = $derived(this.#at < this.#stack.length - 1);

  /** Shows something. `fresh` starts over instead of adding to the way so far. */
  show = (s: Subject, fresh = false) => {
    if (JSON.stringify(s) === JSON.stringify(this.subject)) return;
    this.#stack = fresh ? [s] : [...this.#stack.slice(0, this.#at + 1).slice(-40), s];
    this.#at = this.#stack.length - 1;
  };

  back = () => {
    if (this.canGoBack) this.#at--;
  };

  forward = () => {
    if (this.canGoOn) this.#at++;
  };

  close = () => {
    this.#stack = [];
    this.#at = 0;
  };

  /** Shows a rule of any kind. */
  rule = (on: On, rule: RuleLink, fresh = false) => this.show({ kind: 'rule', on, rule }, fresh);
  object = (on: On, object: ObjectLink, fresh = false) => this.show({ kind: 'object', on, object }, fresh);
  address = (on: On, address: string, fresh = false) => this.show({ kind: 'address', on, address }, fresh);
}

export const inspector = new Inspector();
