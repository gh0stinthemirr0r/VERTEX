import { describe, expect, it } from 'vitest';
import { prettyXml, readings, toBase64, written } from './decode';

const names = async (s: string) => (await readings(s)).map((r) => r.name);
const utf8 = (s: string) => toBase64(new TextEncoder().encode(s));

describe('readings', () => {
  it('finds what is inside base64, addresses and hexadecimal text', async () => {
    expect((await readings(utf8('10.20.10.5 – web')))[0]).toMatchObject({
      name: 'Base64',
      text: '10.20.10.5 – web',
    });
    expect((await readings('type%3Dop%26cmd%3D%3Cshow%2F%3E'))[0]?.text).toBe('type=op&cmd=<show/>');
    expect((await readings('70 61 6e'))[0]).toMatchObject({ name: 'Hexadecimal', text: 'pan' });
    expect((await readings('a &lt; b &amp;&amp; c'))[0]?.text).toBe('a < b && c');
  });

  it('leaves ordinary text alone', async () => {
    expect(await names('')).toEqual([]);
    expect(await names('What is this?')).toEqual([]);
    expect(await names('show system info')).toEqual([]);
  });

  it('opens tokens and says when they end', async () => {
    const part = (o: object) => utf8(JSON.stringify(o)).replace(/=+$/, '');
    const all = await readings(
      `Bearer ${part({ alg: 'RS256' })}.${part({ sub: 'anna', exp: 1_700_000_000 })}.c2ln`,
    );
    expect(all.map((r) => r.name)).toEqual(['Token', 'Token header']);
    expect(all[0]?.text).toContain('"sub": "anna"');
    expect(all[0]?.note).toMatch(/^Ended on .*2023/);
  });

  it('opens SAML answers, also compressed ones', async () => {
    const xml =
      '<samlp:Response xmlns:samlp="p"><samlp:Status><samlp:StatusCode Value="urn:x:status:Success"/></samlp:Status>' +
      '<NameID>anna@example.com</NameID></samlp:Response>';
    const plain = (await readings(utf8(xml)))[0];
    expect(plain).toMatchObject({
      name: 'SAML',
      language: 'xml',
      note: 'Status Success, user anna@example.com.',
    });
    const packed = new Blob([xml]).stream().pipeThrough(new CompressionStream('deflate-raw'));
    const bytes = new Uint8Array(await new Response(packed).arrayBuffer());
    const sent = `SAMLRequest=${encodeURIComponent(toBase64(bytes))}&RelayState=1`;
    expect((await readings(sent))[0]?.text).toContain('  <NameID>anna@example.com</NameID>');
  });

  it('knows moments by their length', async () => {
    for (const n of ['1766491200', '1766491200000', '1766491200000000', '1766491200000000000'])
      expect((await readings(n))[0]?.text).toContain('2025-12-23T12:00:00');
  });
});

it('puts every element on a line of its own', () => {
  expect(prettyXml('<a><b x="1>2">text</b><c/><d><e></e></d></a>')).toBe(
    '<a>\n  <b x="1>2">text</b>\n  <c/>\n  <d>\n    <e></e>\n  </d>\n</a>',
  );
  expect(prettyXml('<a><b></a>')).toBeNull();
  expect(prettyXml('no xml')).toBeNull();
});

it('writes the forms others ask for', async () => {
  const all = Object.fromEntries(await written('a&b'));
  expect(all).toMatchObject({
    Base64: 'YSZi',
    'URL encoding': 'a%26b',
    'XML entities': 'a&amp;b',
    Hexadecimal: '612662',
  });
  expect(all['SHA-256']).toHaveLength(64);
});
