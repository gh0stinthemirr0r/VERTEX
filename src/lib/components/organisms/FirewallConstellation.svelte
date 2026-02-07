<!--
  FirewallConstellation.svelte - v6.0 SIGNAL MESH

  Geometric tactical visualization:
  - Idle: Rotating wireframe icosahedron in a perspective void with geometric rings
  - Connected: Data-driven hexagonal firewall nodes in a radial signal mesh
-->
<script lang="ts">
  import { panoramaState, type ManagedFirewall } from '$lib/state/panorama.svelte';
  import { onDestroy, onMount } from 'svelte';

  let canvas: HTMLCanvasElement;
  let ctx: CanvasRenderingContext2D;
  let animationFrame: number;
  let width = 0;
  let height = 0;
  let time = 0;
  let dpr = 1;

  const firewalls = $derived(panoramaState.firewalls);
  const isConnected = $derived(panoramaState.isConfigured && firewalls.length > 0);

  // ═══════════════════════════════════════════════════════════════════════════
  // 3D MATH
  // ═══════════════════════════════════════════════════════════════════════════

  type Vec3 = [number, number, number];
  type Edge = [number, number];

  function rotateY(v: Vec3, a: number): Vec3 {
    const c = Math.cos(a),
      s = Math.sin(a);
    return [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c];
  }

  function rotateX(v: Vec3, a: number): Vec3 {
    const c = Math.cos(a),
      s = Math.sin(a);
    return [v[0], v[1] * c - v[2] * s, v[1] * s + v[2] * c];
  }

  function rotateZ(v: Vec3, a: number): Vec3 {
    const c = Math.cos(a),
      s = Math.sin(a);
    return [v[0] * c - v[1] * s, v[0] * s + v[1] * c, v[2]];
  }

  function project(v: Vec3, cx: number, cy: number, fov: number): [number, number, number] {
    const z = v[2] + 4;
    const scale = fov / z;
    return [cx + v[0] * scale, cy + v[1] * scale, z];
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // POLYHEDRON GEOMETRY
  // ═══════════════════════════════════════════════════════════════════════════

  const PHI = (1 + Math.sqrt(5)) / 2;

  function makeIcosahedron(scale: number): { verts: Vec3[]; edges: Edge[] } {
    const raw: Vec3[] = [
      [-1, PHI, 0],
      [1, PHI, 0],
      [-1, -PHI, 0],
      [1, -PHI, 0],
      [0, -1, PHI],
      [0, 1, PHI],
      [0, -1, -PHI],
      [0, 1, -PHI],
      [PHI, 0, -1],
      [PHI, 0, 1],
      [-PHI, 0, -1],
      [-PHI, 0, 1],
    ];
    const len = Math.sqrt(1 + PHI * PHI);
    const verts: Vec3[] = raw.map(v => [
      (v[0] / len) * scale,
      (v[1] / len) * scale,
      (v[2] / len) * scale,
    ]);
    const faces = [
      [0, 11, 5],
      [0, 5, 1],
      [0, 1, 7],
      [0, 7, 10],
      [0, 10, 11],
      [1, 5, 9],
      [5, 11, 4],
      [11, 10, 2],
      [10, 7, 6],
      [7, 1, 8],
      [3, 9, 4],
      [3, 4, 2],
      [3, 2, 6],
      [3, 6, 8],
      [3, 8, 9],
      [4, 9, 5],
      [2, 4, 11],
      [6, 2, 10],
      [8, 6, 7],
      [9, 8, 1],
    ];
    const edgeSet = new Set<string>();
    const edges: Edge[] = [];
    for (const f of faces) {
      for (let i = 0; i < 3; i++) {
        const a = f[i],
          b = f[(i + 1) % 3];
        const key = `${Math.min(a, b)}-${Math.max(a, b)}`;
        if (!edgeSet.has(key)) {
          edgeSet.add(key);
          edges.push([a, b]);
        }
      }
    }
    return { verts, edges };
  }

  function makeOctahedron(scale: number): { verts: Vec3[]; edges: Edge[] } {
    const verts: Vec3[] = [
      [0, scale, 0],
      [0, -scale, 0],
      [scale, 0, 0],
      [-scale, 0, 0],
      [0, 0, scale],
      [0, 0, -scale],
    ];
    const edges: Edge[] = [
      [0, 2],
      [0, 3],
      [0, 4],
      [0, 5],
      [1, 2],
      [1, 3],
      [1, 4],
      [1, 5],
      [2, 4],
      [4, 3],
      [3, 5],
      [5, 2],
    ];
    return { verts, edges };
  }

  const ico = makeIcosahedron(1.0);
  const octa = makeOctahedron(0.35);

  // ═══════════════════════════════════════════════════════════════════════════
  // IDLE ENTITIES
  // ═══════════════════════════════════════════════════════════════════════════

  interface Shard {
    x: number;
    y: number;
    vx: number;
    vy: number;
    size: number;
    rotation: number;
    rotSpeed: number;
    type: 'tri' | 'line' | 'dot';
    alpha: number;
  }

  interface Ring {
    radius: number;
    speed: number;
    segments: number;
    gapRatio: number;
    phase: number;
    color: string;
  }

  interface Pulse {
    radius: number;
    maxRadius: number;
    alpha: number;
    speed: number;
  }

  let shards: Shard[] = [];
  let rings: Ring[] = [];
  let pulses: Pulse[] = [];
  let pulseTimer = 0;

  // ═══════════════════════════════════════════════════════════════════════════
  // CONNECTED ENTITIES
  // ═══════════════════════════════════════════════════════════════════════════

  interface HexNode {
    x: number;
    y: number;
    targetX: number;
    targetY: number;
    size: number;
    label: string;
    hostname: string;
    serial: string;
    connected: boolean;
    angle: number;
    pulsePhase: number;
    glowIntensity: number;
  }

  interface DataParticle {
    x: number;
    y: number;
    fromIdx: number;
    toIdx: number;
    progress: number;
    speed: number;
    hue: number;
  }

  interface ScanRing {
    radius: number;
    maxRadius: number;
    alpha: number;
  }

  let hexNodes: HexNode[] = [];
  let dataParticles: DataParticle[] = [];
  let scanRings: ScanRing[] = [];
  let scanTimer = 0;

  // ═══════════════════════════════════════════════════════════════════════════
  // INITIALIZATION
  // ═══════════════════════════════════════════════════════════════════════════

  function initIdleState() {
    shards = [];
    for (let i = 0; i < 40; i++) {
      shards.push({
        x: Math.random() * width,
        y: Math.random() * height,
        vx: (Math.random() - 0.5) * 0.15,
        vy: (Math.random() - 0.5) * 0.15,
        size: 2 + Math.random() * 6,
        rotation: Math.random() * Math.PI * 2,
        rotSpeed: (Math.random() - 0.5) * 0.004,
        type: (['tri', 'line', 'dot'] as const)[Math.floor(Math.random() * 3)],
        alpha: 0.08 + Math.random() * 0.15,
      });
    }

    rings = [];
    const rc = [
      'rgba(0,229,255,',
      'rgba(124,77,255,',
      'rgba(0,229,255,',
      'rgba(100,120,180,',
      'rgba(124,77,255,',
    ];
    for (let i = 0; i < 5; i++) {
      rings.push({
        radius: 80 + i * 45,
        speed: 0.0003 + i * 0.0001,
        segments: 6 + i * 2,
        gapRatio: 0.25 + i * 0.03,
        phase: i * 0.5,
        color: rc[i],
      });
    }
    pulses = [];
  }

  function initConnectedState() {
    const fw = firewalls;
    hexNodes = [];
    dataParticles = [];
    scanRings = [];

    const cx = width / 2;
    const cy = height / 2;
    if (fw.length === 0) return;

    const nodeSize = Math.min(38, Math.max(22, 280 / Math.sqrt(fw.length)));

    if (fw.length === 1) {
      const f = fw[0];
      hexNodes.push({
        x: cx,
        y: cy,
        targetX: cx,
        targetY: cy,
        size: nodeSize + 8,
        label: getLabel(f),
        hostname: f.hostname || '',
        serial: f.serial,
        connected: f.connected,
        angle: 0,
        pulsePhase: 0,
        glowIntensity: f.connected ? 1 : 0.2,
      });
    } else {
      let placed = 0,
        ring = 0;
      const spacing = nodeSize * 2.8;
      while (placed < fw.length) {
        const ringRadius = ring === 0 ? 0 : ring * spacing;
        const capacity =
          ring === 0
            ? 1
            : Math.min(Math.floor((2 * Math.PI * ringRadius) / spacing), fw.length - placed);
        const count = Math.min(capacity, fw.length - placed);
        for (let i = 0; i < count; i++) {
          const angle = ring === 0 ? 0 : (i / count) * Math.PI * 2 - Math.PI / 2;
          const f = fw[placed];
          const nx = cx + Math.cos(angle) * ringRadius;
          const ny = cy + Math.sin(angle) * ringRadius;
          hexNodes.push({
            x: nx,
            y: ny,
            targetX: nx,
            targetY: ny,
            size: ring === 0 ? nodeSize + 6 : nodeSize,
            label: getLabel(f),
            hostname: f.hostname || '',
            serial: f.serial,
            connected: f.connected,
            angle,
            pulsePhase: Math.random() * Math.PI * 2,
            glowIntensity: f.connected ? 0.8 + Math.random() * 0.2 : 0.15,
          });
          placed++;
        }
        ring++;
      }
    }
    spawnDataParticles();
  }

  function spawnDataParticles() {
    if (hexNodes.length < 2) return;
    const connected = hexNodes.map((n, i) => i).filter(i => hexNodes[i].connected && i > 0);
    for (const idx of connected) {
      if (Math.random() < 0.5) {
        dataParticles.push({
          x: hexNodes[idx].x,
          y: hexNodes[idx].y,
          fromIdx: idx,
          toIdx: 0,
          progress: 0,
          speed: 0.003 + Math.random() * 0.004,
          hue: hexNodes[idx].connected ? 175 : 0,
        });
      }
    }
  }

  function getLabel(fw: ManagedFirewall): string {
    if (fw.hostname) {
      const parts = fw.hostname.split('-');
      return parts.slice(0, 2).join('-').substring(0, 12);
    }
    return fw.serial.slice(-6);
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // SHARED DRAWING
  // ═══════════════════════════════════════════════════════════════════════════

  function drawBackground() {
    const grad = ctx.createRadialGradient(
      width * 0.5,
      height * 0.45,
      0,
      width * 0.5,
      height * 0.5,
      Math.max(width, height) * 0.7
    );
    grad.addColorStop(0, '#080c14');
    grad.addColorStop(0.4, '#050810');
    grad.addColorStop(1, '#020306');
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, width, height);
  }

  function drawPerspectiveGrid() {
    const cx = width / 2;
    const horizon = height * 0.45;
    const bottom = height + 40;

    // Horizontal
    for (let i = 0; i <= 18; i++) {
      const t = i / 18;
      const y = horizon + Math.pow(t, 1.8) * (bottom - horizon);
      const spread = 0.3 + t * 2.2;
      ctx.beginPath();
      ctx.moveTo(cx - width * spread * 0.5, y);
      ctx.lineTo(cx + width * spread * 0.5, y);
      ctx.strokeStyle = `rgba(0,180,220,${0.015 + t * 0.04})`;
      ctx.lineWidth = 0.5;
      ctx.stroke();
    }

    // Vertical converging
    for (let i = 0; i <= 24; i++) {
      const t = i / 24;
      const baseX = (t - 0.5) * width * 2.5;
      ctx.beginPath();
      ctx.moveTo(cx + baseX * 0.02, horizon);
      ctx.lineTo(cx + baseX, bottom);
      ctx.strokeStyle = `rgba(0,180,220,${0.02 + Math.abs(t - 0.5) * 0.02})`;
      ctx.lineWidth = 0.5;
      ctx.stroke();
    }
  }

  function hexPath(x: number, y: number, r: number) {
    ctx.beginPath();
    for (let i = 0; i < 6; i++) {
      const a = (i / 6) * Math.PI * 2 - Math.PI / 6;
      const px = x + Math.cos(a) * r;
      const py = y + Math.sin(a) * r;
      if (i === 0) ctx.moveTo(px, py);
      else ctx.lineTo(px, py);
    }
    ctx.closePath();
  }

  function drawScanLine() {
    const y = ((time * 0.4) % (height + 40)) - 20;
    const grad = ctx.createLinearGradient(0, y - 15, 0, y + 15);
    grad.addColorStop(0, 'transparent');
    grad.addColorStop(0.45, 'rgba(0,229,255,0.03)');
    grad.addColorStop(0.5, 'rgba(0,229,255,0.06)');
    grad.addColorStop(0.55, 'rgba(0,229,255,0.03)');
    grad.addColorStop(1, 'transparent');
    ctx.fillStyle = grad;
    ctx.fillRect(0, y - 15, width, 30);
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // IDLE STATE
  // ═══════════════════════════════════════════════════════════════════════════

  function updateIdleState() {
    for (const s of shards) {
      s.x += s.vx;
      s.y += s.vy;
      s.rotation += s.rotSpeed;
      if (s.x < -20) s.x = width + 20;
      if (s.x > width + 20) s.x = -20;
      if (s.y < -20) s.y = height + 20;
      if (s.y > height + 20) s.y = -20;
    }
    pulseTimer++;
    if (pulseTimer > 180) {
      pulseTimer = 0;
      pulses.push({
        radius: 0,
        maxRadius: Math.min(width, height) * 0.45,
        alpha: 0.25,
        speed: 0.8,
      });
    }
    for (let i = pulses.length - 1; i >= 0; i--) {
      pulses[i].radius += pulses[i].speed;
      pulses[i].alpha *= 0.993;
      if (pulses[i].radius > pulses[i].maxRadius || pulses[i].alpha < 0.005) pulses.splice(i, 1);
    }
  }

  function drawIdleState() {
    drawBackground();
    drawPerspectiveGrid();
    drawShards();
    drawConcentricRings();
    drawPulses();
    drawWireframeIco();
    drawOuterOrbits();
    drawScanLine();
    drawIdleStatus();
  }

  function drawWireframeIco() {
    const cx = width / 2;
    const cy = height * 0.42;
    const fov = Math.min(width, height) * 0.28;
    const rY = time * 0.0006;
    const rX = Math.sin(time * 0.0003) * 0.3 + 0.4;
    const rZ = time * 0.0002;

    const projected: [number, number, number][] = ico.verts.map(v => {
      let r = rotateY(v, rY);
      r = rotateX(r, rX);
      r = rotateZ(r, rZ);
      return project(r, cx, cy, fov);
    });

    ctx.lineCap = 'round';
    for (const [a, b] of ico.edges) {
      const pa = projected[a],
        pb = projected[b];
      const df = Math.max(0.15, Math.min(1, 1.2 - (pa[2] + pb[2]) * 0.075));
      ctx.beginPath();
      ctx.moveTo(pa[0], pa[1]);
      ctx.lineTo(pb[0], pb[1]);
      ctx.strokeStyle = `rgba(0,229,255,${0.35 * df})`;
      ctx.lineWidth = 1.2 * df;
      ctx.stroke();
    }

    for (const p of projected) {
      const df = Math.max(0.2, Math.min(1, 1.2 - p[2] * 0.15));
      ctx.beginPath();
      ctx.arc(p[0], p[1], 2 * df, 0, Math.PI * 2);
      ctx.fillStyle = `rgba(0,229,255,${0.7 * df})`;
      ctx.fill();
      if (df > 0.6) {
        const g = ctx.createRadialGradient(p[0], p[1], 0, p[0], p[1], 8 * df);
        g.addColorStop(0, `rgba(0,229,255,${0.15 * df})`);
        g.addColorStop(1, 'transparent');
        ctx.fillStyle = g;
        ctx.beginPath();
        ctx.arc(p[0], p[1], 8 * df, 0, Math.PI * 2);
        ctx.fill();
      }
    }

    const cg = ctx.createRadialGradient(cx, cy, 0, cx, cy, fov * 0.5);
    cg.addColorStop(0, 'rgba(0,229,255,0.04)');
    cg.addColorStop(0.5, 'rgba(124,77,255,0.02)');
    cg.addColorStop(1, 'transparent');
    ctx.fillStyle = cg;
    ctx.beginPath();
    ctx.arc(cx, cy, fov * 0.5, 0, Math.PI * 2);
    ctx.fill();
  }

  function drawOuterOrbits() {
    const cx = width / 2;
    const cy = height * 0.42;
    const fov = Math.min(width, height) * 0.28;
    const colors = ['rgba(124,77,255,', 'rgba(0,229,255,', 'rgba(100,200,180,'];

    for (let o = 0; o < 3; o++) {
      const oR = 1.8 + o * 0.5;
      const oA = time * (0.0004 - o * 0.00008) + (o * Math.PI * 2) / 3;
      const oT = 0.3 + o * 0.4;
      const ox = Math.cos(oA) * oR;
      const oy = Math.sin(oA) * oR * Math.cos(oT);
      const oz = Math.sin(oA) * oR * Math.sin(oT);
      const lr = time * 0.003 + o;

      const proj: [number, number, number][] = octa.verts.map(v => {
        let r = rotateY(v, lr);
        r = rotateX(r, lr * 0.7);
        return project([r[0] + ox, r[1] + oy, r[2] + oz], cx, cy, fov);
      });

      for (const [a, b] of octa.edges) {
        const df = Math.max(0.15, Math.min(1, 1.2 - (proj[a][2] + proj[b][2]) * 0.06));
        ctx.beginPath();
        ctx.moveTo(proj[a][0], proj[a][1]);
        ctx.lineTo(proj[b][0], proj[b][1]);
        ctx.strokeStyle = `${colors[o]}${(0.4 * df).toFixed(2)})`;
        ctx.lineWidth = 0.8 * df;
        ctx.stroke();
      }
      for (const p of proj) {
        const df = Math.max(0.2, Math.min(1, 1.2 - p[2] * 0.12));
        ctx.beginPath();
        ctx.arc(p[0], p[1], 1.5 * df, 0, Math.PI * 2);
        ctx.fillStyle = `${colors[o]}${(0.6 * df).toFixed(2)})`;
        ctx.fill();
      }
    }
  }

  function drawConcentricRings() {
    const cx = width / 2,
      cy = height * 0.42;
    for (const ring of rings) {
      const phase = time * ring.speed + ring.phase;
      const segAngle = (Math.PI * 2) / ring.segments;
      const drawAngle = segAngle * (1 - ring.gapRatio);

      ctx.lineWidth = 0.8;
      for (let i = 0; i < ring.segments; i++) {
        const start = i * segAngle + phase;
        ctx.beginPath();
        ctx.arc(cx, cy, ring.radius, start, start + drawAngle);
        ctx.strokeStyle = `${ring.color}0.12)`;
        ctx.stroke();

        const tipA = start + drawAngle;
        ctx.beginPath();
        ctx.arc(
          cx + Math.cos(tipA) * ring.radius,
          cy + Math.sin(tipA) * ring.radius,
          1.5,
          0,
          Math.PI * 2
        );
        ctx.fillStyle = `${ring.color}0.4)`;
        ctx.fill();
      }
    }
  }

  function drawPulses() {
    const cx = width / 2,
      cy = height * 0.42;
    for (const p of pulses) {
      ctx.beginPath();
      ctx.arc(cx, cy, p.radius, 0, Math.PI * 2);
      ctx.strokeStyle = `rgba(0,229,255,${p.alpha})`;
      ctx.lineWidth = 1.5;
      ctx.stroke();
    }
  }

  function drawShards() {
    for (const s of shards) {
      ctx.save();
      ctx.translate(s.x, s.y);
      ctx.rotate(s.rotation);
      ctx.strokeStyle = `rgba(0,229,255,${s.alpha})`;
      ctx.fillStyle = `rgba(0,229,255,${s.alpha * 0.3})`;
      ctx.lineWidth = 0.5;

      if (s.type === 'tri') {
        ctx.beginPath();
        ctx.moveTo(0, -s.size);
        ctx.lineTo(-s.size * 0.866, s.size * 0.5);
        ctx.lineTo(s.size * 0.866, s.size * 0.5);
        ctx.closePath();
        ctx.stroke();
        ctx.fill();
      } else if (s.type === 'line') {
        ctx.beginPath();
        ctx.moveTo(-s.size, 0);
        ctx.lineTo(s.size, 0);
        ctx.stroke();
      } else {
        ctx.beginPath();
        ctx.arc(0, 0, s.size * 0.3, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.restore();
    }
  }

  function drawIdleStatus() {
    const x = width / 2,
      y = height - 48;

    ctx.save();
    ctx.beginPath();
    ctx.roundRect(x - 110, y - 18, 220, 44, 22);
    ctx.fillStyle = 'rgba(0,10,20,0.5)';
    ctx.fill();
    ctx.strokeStyle = 'rgba(0,229,255,0.12)';
    ctx.lineWidth = 1;
    ctx.stroke();

    const sw = (time * 0.5) % 220;
    const sg = ctx.createLinearGradient(x - 110 + sw - 30, 0, x - 110 + sw + 30, 0);
    sg.addColorStop(0, 'transparent');
    sg.addColorStop(0.5, 'rgba(0,229,255,0.06)');
    sg.addColorStop(1, 'transparent');
    ctx.save();
    ctx.beginPath();
    ctx.roundRect(x - 110, y - 18, 220, 44, 22);
    ctx.clip();
    ctx.fillStyle = sg;
    ctx.fillRect(x - 110, y - 18, 220, 44);
    ctx.restore();

    const da = 0.4 + Math.sin(time * 0.03) * 0.3;
    ctx.beginPath();
    ctx.arc(x - 82, y + 3, 3, 0, Math.PI * 2);
    ctx.fillStyle = `rgba(0,229,255,${da})`;
    ctx.fill();

    ctx.font = '500 12px "SF Mono","Fira Code","Cascadia Code",monospace';
    ctx.textAlign = 'left';
    ctx.fillStyle = 'rgba(255,255,255,0.7)';
    ctx.fillText('AWAITING SIGNAL', x - 72, y + 7);

    ctx.font = '9px "SF Mono","Fira Code","Cascadia Code",monospace';
    ctx.fillStyle = 'rgba(255,255,255,0.25)';
    ctx.textAlign = 'center';
    ctx.fillText('CONFIGURE PANORAMA API TO INITIALIZE', x, y + 22);
    ctx.restore();
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // CONNECTED STATE
  // ═══════════════════════════════════════════════════════════════════════════

  function updateConnectedState() {
    for (const n of hexNodes) {
      n.x += (n.targetX - n.x) * 0.05;
      n.y += (n.targetY - n.y) * 0.05;
      n.pulsePhase += 0.02;
    }

    for (let i = dataParticles.length - 1; i >= 0; i--) {
      const p = dataParticles[i];
      p.progress += p.speed;
      if (p.progress >= 1) {
        dataParticles.splice(i, 1);
        continue;
      }
      const from = hexNodes[p.fromIdx],
        to = hexNodes[p.toIdx];
      if (!from || !to) {
        dataParticles.splice(i, 1);
        continue;
      }
      p.x = from.x + (to.x - from.x) * p.progress;
      p.y = from.y + (to.y - from.y) * p.progress;
    }

    if (time % 60 === 0) spawnDataParticles();

    scanTimer++;
    if (scanTimer > 120) {
      scanTimer = 0;
      scanRings.push({ radius: 0, maxRadius: Math.max(width, height) * 0.6, alpha: 0.15 });
    }
    for (let i = scanRings.length - 1; i >= 0; i--) {
      scanRings[i].radius += 1.5;
      scanRings[i].alpha *= 0.992;
      if (scanRings[i].radius > scanRings[i].maxRadius) scanRings.splice(i, 1);
    }
  }

  function drawConnectedState() {
    drawBackground();
    drawPerspectiveGrid();
    drawScanLine();
    drawScanRings();
    drawConnectionLines();
    drawDataParticles();
    drawHexNodes();
    drawConnectedStats();
    drawTopCornerInfo();
  }

  function drawScanRings() {
    const cx = width / 2,
      cy = height / 2;
    for (const r of scanRings) {
      ctx.beginPath();
      ctx.arc(cx, cy, r.radius, 0, Math.PI * 2);
      ctx.strokeStyle = `rgba(0,229,255,${r.alpha})`;
      ctx.lineWidth = 1;
      ctx.stroke();
    }
  }

  function drawConnectionLines() {
    if (hexNodes.length < 2) return;
    const center = hexNodes[0];

    for (let i = 1; i < hexNodes.length; i++) {
      const node = hexNodes[i];
      const dx = node.x - center.x,
        dy = node.y - center.y;
      const dist = Math.sqrt(dx * dx + dy * dy);

      ctx.beginPath();
      ctx.moveTo(center.x, center.y);
      ctx.lineTo(node.x, node.y);

      if (node.connected) {
        const lg = ctx.createLinearGradient(center.x, center.y, node.x, node.y);
        lg.addColorStop(0, 'rgba(0,229,255,0.15)');
        lg.addColorStop(0.5, 'rgba(0,229,255,0.08)');
        lg.addColorStop(1, 'rgba(0,229,255,0.15)');
        ctx.strokeStyle = lg;
        ctx.lineWidth = 1;
      } else {
        ctx.strokeStyle = 'rgba(255,60,60,0.06)';
        ctx.lineWidth = 0.5;
        ctx.setLineDash([4, 8]);
      }
      ctx.stroke();
      ctx.setLineDash([]);

      if (node.connected && dist > 100) {
        const ticks = Math.floor(dist / 40);
        for (let t = 1; t < ticks; t++) {
          const p = t / ticks;
          const tx = center.x + dx * p,
            ty = center.y + dy * p;
          const px = (-dy / dist) * 3,
            py = (dx / dist) * 3;
          ctx.beginPath();
          ctx.moveTo(tx + px, ty + py);
          ctx.lineTo(tx - px, ty - py);
          ctx.strokeStyle = 'rgba(0,229,255,0.08)';
          ctx.lineWidth = 0.5;
          ctx.stroke();
        }
      }
    }

    for (let i = 1; i < hexNodes.length; i++) {
      for (let j = i + 1; j < hexNodes.length; j++) {
        const a = hexNodes[i],
          b = hexNodes[j];
        const dx = a.x - b.x,
          dy = a.y - b.y;
        if (Math.sqrt(dx * dx + dy * dy) < hexNodes[0].size * 6 && a.connected && b.connected) {
          ctx.beginPath();
          ctx.moveTo(a.x, a.y);
          ctx.lineTo(b.x, b.y);
          ctx.strokeStyle = 'rgba(124,77,255,0.05)';
          ctx.lineWidth = 0.5;
          ctx.stroke();
        }
      }
    }
  }

  function drawDataParticles() {
    for (const p of dataParticles) {
      const a = Math.sin(p.progress * Math.PI) * 0.8;
      const sz = 2 + Math.sin(p.progress * Math.PI) * 1.5;
      const g = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, sz * 3);
      g.addColorStop(0, `hsla(${p.hue},100%,70%,${a * 0.4})`);
      g.addColorStop(1, 'transparent');
      ctx.fillStyle = g;
      ctx.beginPath();
      ctx.arc(p.x, p.y, sz * 3, 0, Math.PI * 2);
      ctx.fill();

      ctx.beginPath();
      ctx.arc(p.x, p.y, sz, 0, Math.PI * 2);
      ctx.fillStyle = `hsla(${p.hue},100%,85%,${a})`;
      ctx.fill();
    }
  }

  function drawHexNodes() {
    for (let i = 0; i < hexNodes.length; i++) {
      drawHexNode(hexNodes[i], i === 0 && hexNodes.length > 1);
    }
  }

  function drawHexNode(node: HexNode, isCenter: boolean) {
    const { x, y, size, label, serial, connected, pulsePhase, glowIntensity } = node;
    const pulse = 0.9 + Math.sin(pulsePhase) * 0.1;

    ctx.save();

    if (connected) {
      const gc = isCenter ? 'rgba(0,229,255,' : 'rgba(0,255,136,';
      const gs = size * 2;
      const g = ctx.createRadialGradient(x, y, size * 0.5, x, y, gs);
      g.addColorStop(0, `${gc}${(0.08 * glowIntensity * pulse).toFixed(3)})`);
      g.addColorStop(0.5, `${gc}${(0.03 * glowIntensity).toFixed(3)})`);
      g.addColorStop(1, 'transparent');
      ctx.fillStyle = g;
      ctx.beginPath();
      ctx.arc(x, y, gs, 0, Math.PI * 2);
      ctx.fill();
    }

    hexPath(x, y, size * pulse);
    ctx.fillStyle = connected ? 'rgba(0,15,25,0.7)' : 'rgba(15,5,5,0.5)';
    ctx.fill();

    hexPath(x, y, size * pulse);
    if (connected) {
      ctx.strokeStyle = isCenter
        ? `rgba(0,229,255,${0.5 * glowIntensity * pulse})`
        : `rgba(0,255,136,${0.35 * glowIntensity})`;
      ctx.lineWidth = isCenter ? 1.5 : 1;
    } else {
      ctx.strokeStyle = 'rgba(255,60,60,0.2)';
      ctx.lineWidth = 0.8;
    }
    ctx.stroke();

    hexPath(x, y, size * 0.75 * pulse);
    ctx.strokeStyle = connected ? 'rgba(0,229,255,0.06)' : 'rgba(255,60,60,0.04)';
    ctx.lineWidth = 0.5;
    ctx.stroke();

    for (let v = 0; v < 6; v++) {
      const a = (v / 6) * Math.PI * 2 - Math.PI / 6;
      ctx.beginPath();
      ctx.arc(x + Math.cos(a) * size * pulse, y + Math.sin(a) * size * pulse, 1.2, 0, Math.PI * 2);
      ctx.fillStyle = connected ? `rgba(0,229,255,${0.4 * glowIntensity})` : 'rgba(255,60,60,0.15)';
      ctx.fill();
    }

    ctx.beginPath();
    ctx.arc(x, y - size * 0.32, 2.5, 0, Math.PI * 2);
    ctx.fillStyle = connected ? '#00ff88' : '#ff3d3d';
    ctx.fill();

    ctx.font = `bold ${isCenter ? 10 : 8}px "SF Mono","Fira Code","Cascadia Code",monospace`;
    ctx.textAlign = 'center';
    ctx.fillStyle = connected ? 'rgba(255,255,255,0.85)' : 'rgba(255,255,255,0.3)';
    ctx.fillText(label.toUpperCase(), x, y + 2);

    if (size > 25) {
      ctx.font = '7px "SF Mono","Fira Code","Cascadia Code",monospace';
      ctx.fillStyle = connected ? 'rgba(0,229,255,0.35)' : 'rgba(255,255,255,0.12)';
      ctx.fillText(serial.slice(-8), x, y + size * 0.45);
    }

    if (isCenter && connected) {
      const as = -Math.PI / 2;
      const ap = (Math.sin(time * 0.01) + 1) / 2;
      ctx.beginPath();
      ctx.arc(x, y, size * 0.85, as, as + ap * Math.PI * 2);
      ctx.strokeStyle = 'rgba(0,229,255,0.12)';
      ctx.lineWidth = 2;
      ctx.stroke();
    }

    ctx.restore();
  }

  function drawConnectedStats() {
    const x = width / 2,
      y = height - 42;
    const total = firewalls.length;
    const online = firewalls.filter(f => f.connected).length;
    const offline = total - online;

    ctx.save();
    ctx.beginPath();
    ctx.roundRect(x - 140, y - 16, 280, 42, 21);
    ctx.fillStyle = 'rgba(0,10,20,0.55)';
    ctx.fill();
    ctx.strokeStyle = 'rgba(0,229,255,0.1)';
    ctx.lineWidth = 1;
    ctx.stroke();

    ctx.beginPath();
    ctx.roundRect(x - 139, y - 15, 278, 21, [21, 21, 0, 0]);
    ctx.fillStyle = 'rgba(255,255,255,0.03)';
    ctx.fill();

    ctx.font = 'bold 18px "SF Mono","Fira Code","Cascadia Code",monospace';
    ctx.textAlign = 'center';
    ctx.fillStyle = 'rgba(255,255,255,0.9)';
    ctx.fillText(`${total}`, x - 60, y + 7);

    ctx.font = '8px "SF Mono","Fira Code","Cascadia Code",monospace';
    ctx.fillStyle = 'rgba(255,255,255,0.35)';
    ctx.fillText('TOTAL', x - 60, y + 19);

    ctx.beginPath();
    ctx.moveTo(x - 25, y - 6);
    ctx.lineTo(x - 25, y + 20);
    ctx.strokeStyle = 'rgba(255,255,255,0.08)';
    ctx.lineWidth = 1;
    ctx.stroke();

    ctx.beginPath();
    ctx.arc(x + 10, y + 4, 3, 0, Math.PI * 2);
    ctx.fillStyle = '#00ff88';
    ctx.fill();

    ctx.font = 'bold 14px "SF Mono","Fira Code","Cascadia Code",monospace';
    ctx.textAlign = 'left';
    ctx.fillStyle = '#00ff88';
    ctx.fillText(`${online}`, x + 18, y + 8);

    ctx.font = '8px "SF Mono","Fira Code","Cascadia Code",monospace';
    ctx.fillStyle = 'rgba(0,255,136,0.4)';
    ctx.fillText('UP', x + 18, y + 19);

    ctx.beginPath();
    ctx.moveTo(x + 55, y - 6);
    ctx.lineTo(x + 55, y + 20);
    ctx.strokeStyle = 'rgba(255,255,255,0.08)';
    ctx.lineWidth = 1;
    ctx.stroke();

    if (offline > 0) {
      ctx.beginPath();
      ctx.arc(x + 72, y + 4, 3, 0, Math.PI * 2);
      ctx.fillStyle = '#ff3d3d';
      ctx.fill();
      ctx.font = 'bold 14px "SF Mono","Fira Code","Cascadia Code",monospace';
      ctx.textAlign = 'left';
      ctx.fillStyle = '#ff3d3d';
      ctx.fillText(`${offline}`, x + 80, y + 8);
      ctx.font = '8px "SF Mono","Fira Code","Cascadia Code",monospace';
      ctx.fillStyle = 'rgba(255,60,60,0.4)';
      ctx.fillText('DOWN', x + 80, y + 19);
    } else {
      ctx.font = '10px "SF Mono","Fira Code","Cascadia Code",monospace';
      ctx.fillStyle = 'rgba(0,255,136,0.5)';
      ctx.textAlign = 'left';
      ctx.fillText('ALL CLEAR', x + 65, y + 10);
    }
    ctx.restore();
  }

  function drawTopCornerInfo() {
    ctx.save();
    ctx.font = '8px "SF Mono","Fira Code","Cascadia Code",monospace';
    ctx.textAlign = 'left';
    ctx.fillStyle = 'rgba(0,229,255,0.2)';
    const ts = new Date().toISOString().replace('T', ' ').substring(0, 19);
    ctx.fillText(`SYS ${ts}`, 16, 22);
    ctx.fillStyle = 'rgba(0,229,255,0.12)';
    ctx.fillText(
      `MESH ${hexNodes.filter(n => n.connected).length}/${hexNodes.length} ACTIVE`,
      16,
      34
    );
    ctx.textAlign = 'right';
    ctx.fillStyle = 'rgba(0,229,255,0.1)';
    ctx.fillText(`FRM ${time}`, width - 16, 22);
    ctx.restore();
  }

  // ═══════════════════════════════════════════════════════════════════════════
  // MAIN LOOP
  // ═══════════════════════════════════════════════════════════════════════════

  function resize() {
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    dpr = window.devicePixelRatio || 1;
    width = rect.width;
    height = rect.height;
    canvas.width = width * dpr;
    canvas.height = height * dpr;
    ctx?.scale(dpr, dpr);
    if (isConnected) initConnectedState();
    else initIdleState();
  }

  let wasConnected = false;

  function animate() {
    if (!ctx) return;
    time++;
    if (isConnected !== wasConnected) {
      wasConnected = isConnected;
      if (isConnected) initConnectedState();
      else initIdleState();
    }
    ctx.clearRect(0, 0, width, height);
    if (isConnected) {
      updateConnectedState();
      drawConnectedState();
    } else {
      updateIdleState();
      drawIdleState();
    }
    animationFrame = requestAnimationFrame(animate);
  }

  onMount(() => {
    ctx = canvas.getContext('2d')!;
    resize();
    window.addEventListener('resize', resize);
    if (isConnected) initConnectedState();
    else initIdleState();
    animate();
  });

  onDestroy(() => {
    if (animationFrame) cancelAnimationFrame(animationFrame);
    if (typeof window !== 'undefined') {
      window.removeEventListener('resize', resize);
    }
  });
</script>

<div class="constellation-container">
  <canvas bind:this={canvas}></canvas>
</div>

<style>
  .constellation-container {
    position: relative;
    width: 100%;
    height: 100%;
    min-height: 550px;
    overflow: hidden;
    background: #020306;
    border-radius: 8px;
  }

  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
</style>
