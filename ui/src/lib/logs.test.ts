import { expect, it } from 'vitest';
import { both, condition, inShort } from './logs';

it('says in one line what a log entry is about', () => {
  expect(
    inShort('traffic', [
      ['src', '10.1.1.7'],
      ['dst', '8.8.8.8'],
      ['dport', '443'],
      ['app', 'ssl'],
      ['action', 'allow'],
      ['rule', 'Guests'],
      ['session_end_reason', 'tcp-fin'],
    ]),
  ).toBe('10.1.1.7 → 8.8.8.8:443 ssl, allow by Guests, ended by tcp-fin');
  expect(inShort('system', [['opaque', 'User admin logged in']])).toBe('User admin logged in');
  expect(inShort('something', [['a', 'b']])).toBe('');
});

it('writes conditions the way a firewall reads them', () => {
  expect(condition('src', '10.1.1.7')).toBe('( addr.src in 10.1.1.7 )');
  expect(condition('rule', "Guests' web", true)).toBe("( rule neq 'Guests web' )");
  expect(both('', condition('dport', '443'))).toBe('( port.dst eq 443 )');
});
