// Asks before something that cannot be taken back, or that others will notice.

export interface Question {
  title: string;
  text: string;
  /** The thing it will be done to, one per line. */
  details?: string[];
  yes: string;
  danger?: boolean;
  /** Has to be typed first, for what matters most. */
  type?: string;
}

class Confirm {
  question = $state.raw<Question>();
  #answer: ((yes: boolean) => void) | undefined;

  ask = (q: Question): Promise<boolean> => {
    this.#answer?.(false);
    this.question = q;
    return new Promise((resolve) => (this.#answer = resolve));
  };

  reply = (yes: boolean) => {
    this.question = undefined;
    this.#answer?.(yes);
    this.#answer = undefined;
  };
}

export const confirm = new Confirm();
