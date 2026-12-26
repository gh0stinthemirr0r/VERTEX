// Several values written in one line. Names of objects, zones and rules may
// contain spaces, so a space only separates what is complete on its own.

const complete =
  /^(\d{1,3}(\.\d{1,3}){3}(\/\d{1,3}(\.\d{1,3}){0,3})?(-\d{1,3}(\.\d{1,3}){3})?|[\da-f]*:[\da-f:.]*(\/\d{1,3})?|(tcp|udp)\/[\d-]+)$/i;

/** Whether a space after this text ends it. */
export const isComplete = (text: string) => complete.test(text.trim());

/** Takes a pasted list apart. */
export function several(text: string): string[] {
  const parts = text
    .split(/[\r\n\t,;]+/)
    .map((p) => p.trim())
    .filter(Boolean);
  return parts.flatMap((p) => {
    const words = p.split(/\s+/);
    return words.length > 1 && words.every(isComplete) ? words : [p];
  });
}
