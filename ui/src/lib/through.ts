// Firewalls a place of a configuration runs on.

import type { Outline, TargetRef } from './contract';

export interface Through {
  id: string;
  serial: string;
  vsys: string;
  name: string;
  group: string;
}

/** Whether a device group is another one, or lies below it. */
function under(outline: Outline, scope: string, above: string): boolean {
  let at: string | null = scope;
  for (let i = 0; at && i < 16; i++) {
    if (at === above) return true;
    at = outline.scopes.find((s) => s.name === at)?.parent ?? null;
  }
  return false;
}

export function firewallsOf(outline: Outline | undefined, target: TargetRef | null): Through[] {
  if (!outline || !target) return [];
  return outline.devices.flatMap((d) =>
    d.systems
      .filter(([vsys, scope]) =>
        target.type === 'scope'
          ? under(outline, scope, target.name)
          : d.serial === target.serial && vsys === target.vsys,
      )
      .map(([vsys, group]) => ({
        id: `${d.serial}/${vsys}`,
        serial: d.serial,
        vsys,
        name: `${d.name || d.serial}${d.systems.length > 1 ? ` ${vsys}` : ''}`,
        group,
      })),
  );
}
