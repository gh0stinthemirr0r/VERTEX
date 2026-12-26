import { describe, expect, it } from 'vitest';
import { isComplete, several } from './several';

describe('several values in one line', () => {
  it('separates addresses and ports at spaces', () => {
    expect(several('10.0.0.1 10.0.0.2/24\n2001:db8::1')).toEqual(['10.0.0.1', '10.0.0.2/24', '2001:db8::1']);
    expect(several('tcp/443 udp/53-54; tcp/80')).toEqual(['tcp/443', 'udp/53-54', 'tcp/80']);
  });

  it('keeps names with spaces together', () => {
    expect(several('Web Server, Mail Relay')).toEqual(['Web Server', 'Mail Relay']);
    expect(several('Server 10.0.0.1')).toEqual(['Server 10.0.0.1']);
  });

  it('knows what is complete', () => {
    for (const t of ['10.1.1.1', '10.0.0.0/8', '10.0.0.1-10.0.0.9', '::/0', 'fe80::1', 'tcp/8443'])
      expect(isComplete(t), t).toBe(true);
    for (const t of ['Web', '10.1', 'tcp/', 'a', 'example\\anna']) expect(isComplete(t), t).toBe(false);
  });
});
