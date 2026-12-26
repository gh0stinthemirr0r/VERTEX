// Colours for configuration text. Every piece keeps its place, so that joining
// them gives the text back.

export type Piece = [text: string, look: '' | 'name' | 'key' | 'value' | 'quiet' | 'add' | 'remove'];
export type Language = 'xml' | 'set' | 'json' | 'text';

const rules: Record<Exclude<Language, 'text'>, [RegExp, Piece[1]][]> = {
  xml: [
    [/^<!--[\s\S]*?-->/, 'quiet'],
    [/^<\/?[\w:.-]+/, 'name'],
    [/^\s+[\w:.-]+(?==)/, 'key'],
    [/^="[^"]*"/, 'value'],
    [/^\/?>/, 'name'],
  ],
  set: [
    [/^(?:#|!).*/m, 'quiet'],
    [/^\b(?:delete|disable)\b/, 'remove'],
    [
      /^\b(?:set|edit|move|rename|copy|commit|show|request|debug|test|configure|exit|scp|tftp|clear|less|tail|grep)\b/,
      'name',
    ],
    [/^"[^"]*"/, 'value'],
    [/^\b\d+(?:\.\d+){3}(?:\/\d+)?\b/, 'value'],
    [/^\b(?:allow|deny|drop|yes|no|any|before|after|top|bottom)\b/, 'key'],
  ],
  json: [
    [/^"(?:[^"\\]|\\.)*"(?=\s*:)/, 'key'],
    [/^"(?:[^"\\]|\\.)*"/, 'value'],
    [/^-?\d+(?:\.\d+)?(?:[eE][+-]?\d+)?\b/, 'name'],
    [/^\b(?:true|false|null)\b/, 'name'],
  ],
};

export function paint(text: string, language: Language): Piece[] {
  if (language === 'text') return [[text, '']];
  const out: Piece[] = [];
  let plain = '';
  let rest = text;
  const flush = () => {
    if (plain) out.push([plain, '']);
    plain = '';
  };
  while (rest) {
    const last = plain.at(-1) ?? out.at(-1)?.[0].at(-1) ?? ' ';
    let found = false;
    for (const [pattern, look] of rules[language]) {
      const m = pattern.exec(rest);
      // Words only count where one begins.
      if (!m?.[0] || (/^\w/.test(m[0]) && /[\w.-]/.test(last))) continue;
      flush();
      out.push([m[0], look]);
      rest = rest.slice(m[0].length);
      found = true;
      break;
    }
    if (found) continue;
    const skip = /^\w+/.exec(rest)?.[0] ?? rest[0] ?? '';
    plain += skip;
    rest = rest.slice(skip.length);
  }
  flush();
  return out;
}

export const looks: Record<Piece[1], string> = {
  '': '',
  name: 'text-accent',
  key: 'text-soft',
  value: 'text-warn',
  quiet: 'text-faint',
  add: 'text-good',
  remove: 'text-bad',
};
