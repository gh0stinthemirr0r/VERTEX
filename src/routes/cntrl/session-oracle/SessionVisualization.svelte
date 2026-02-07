<script lang="ts">
  // =============================================================================
  // Session Oracle - Magnificent Visualization Component
  // =============================================================================
  // Features:
  // - Flow Constellation: Force-directed network graph
  // - Threat Radar: Polar coordinate threat visualization  
  // - Session River: Temporal flow visualization
  // - Zone Matrix: Interactive heatmap of zone traffic
  // =============================================================================

  import { onMount, onDestroy } from 'svelte';
  import type { 
    SessionAnalysis, 
    SessionAnalytics,
    ZoneFlow,
    FlowMatrix,
    RiskDistribution,
    ConstellationNode,
    ConstellationLink,
    ConstellationData,
    QueryMode
  } from '$lib/types/session_oracle';
  import { 
    computeConstellationData, 
    formatBytes, 
    getRiskColor, 
    getStateColor 
  } from '$lib/types/session_oracle';
  import {
    Activity,
    AlertTriangle,
    Compass,
    GitBranch,
    Grid3X3,
    Layers,
    Network,
    Radar,
    Sparkles,
    Target,
    Timer,
    Waves,
    Zap
  } from 'lucide-svelte';

  // =============================================================================
  // PROPS
  // =============================================================================
  
  export let sessions: SessionAnalysis[] = [];
  export let analytics: SessionAnalytics | null = null;
  export let queryMode: QueryMode = 'log';
  export let flowMatrix: FlowMatrix | null = null;
  export let onSessionSelect: ((session: SessionAnalysis) => void) | null = null;

  // =============================================================================
  // STATE
  // =============================================================================
  
  let activeView: 'constellation' | 'radar' | 'river' | 'matrix' = 'constellation';
  let canvasWidth = 800;
  let canvasHeight = 600;
  let constellationCanvas: HTMLCanvasElement;
  let radarCanvas: HTMLCanvasElement;
  let riverCanvas: HTMLCanvasElement;
  let animationFrame: number;
  let constellationData: ConstellationData = { nodes: [], links: [] };
  
  // Animation state
  let time = 0;
  let nodePositions: Map<string, { x: number; y: number; vx: number; vy: number }> = new Map();
  
  // Interaction state
  let hoveredNode: ConstellationNode | null = null;
  let selectedNode: ConstellationNode | null = null;
  let mousePos = { x: 0, y: 0 };

  // =============================================================================
  // COMPUTED VALUES
  // =============================================================================
  
  $: constellationData = computeConstellationData(sessions);
  
  $: riskStats = analytics?.risk_distribution || {
    critical: 0,
    high: 0,
    medium: 0,
    low: 0,
    none: 0
  };
  
  $: totalSessions = sessions.length;
  
  $: threatSessions = sessions.filter(s => 
    s.threat_assessment && s.threat_assessment.threat_score > 0
  );
  
  $: driftSessions = sessions.filter(s => 
    s.rule_comparison?.drift_detected || s.policy_drift
  );
  
  $: zoneFlows = flowMatrix?.flows || [];
  $: uniqueZones = flowMatrix?.zones || [];

  // =============================================================================
  // CONSTELLATION VISUALIZATION
  // =============================================================================
  
  function initializeNodePositions() {
    nodePositions.clear();
    const centerX = canvasWidth / 2;
    const centerY = canvasHeight / 2;
    
    constellationData.nodes.forEach((node, i) => {
      const angle = (i / constellationData.nodes.length) * Math.PI * 2;
      const radius = 150 + Math.random() * 100;
      nodePositions.set(node.id, {
        x: centerX + Math.cos(angle) * radius,
        y: centerY + Math.sin(angle) * radius,
        vx: 0,
        vy: 0
      });
    });
  }
  
  function simulateForces() {
    const nodes = constellationData.nodes;
    const links = constellationData.links;
    const centerX = canvasWidth / 2;
    const centerY = canvasHeight / 2;
    
    // Apply forces
    nodes.forEach(node => {
      const pos = nodePositions.get(node.id);
      if (!pos) return;
      
      // Center gravity
      const dx = centerX - pos.x;
      const dy = centerY - pos.y;
      const dist = Math.sqrt(dx * dx + dy * dy);
      pos.vx += dx * 0.001;
      pos.vy += dy * 0.001;
      
      // Node repulsion
      nodes.forEach(other => {
        if (node.id === other.id) return;
        const otherPos = nodePositions.get(other.id);
        if (!otherPos) return;
        
        const dx = pos.x - otherPos.x;
        const dy = pos.y - otherPos.y;
        const dist = Math.sqrt(dx * dx + dy * dy) || 1;
        const force = 500 / (dist * dist);
        pos.vx += (dx / dist) * force;
        pos.vy += (dy / dist) * force;
      });
    });
    
    // Apply link attraction
    links.forEach(link => {
      const sourcePos = nodePositions.get(link.source);
      const targetPos = nodePositions.get(link.target);
      if (!sourcePos || !targetPos) return;
      
      const dx = targetPos.x - sourcePos.x;
      const dy = targetPos.y - sourcePos.y;
      const dist = Math.sqrt(dx * dx + dy * dy) || 1;
      const force = (dist - 100) * 0.01;
      
      sourcePos.vx += (dx / dist) * force;
      sourcePos.vy += (dy / dist) * force;
      targetPos.vx -= (dx / dist) * force;
      targetPos.vy -= (dy / dist) * force;
    });
    
    // Apply velocity and damping
    nodes.forEach(node => {
      const pos = nodePositions.get(node.id);
      if (!pos) return;
      
      pos.vx *= 0.9;
      pos.vy *= 0.9;
      pos.x += pos.vx;
      pos.y += pos.vy;
      
      // Boundary constraints
      pos.x = Math.max(50, Math.min(canvasWidth - 50, pos.x));
      pos.y = Math.max(50, Math.min(canvasHeight - 50, pos.y));
    });
  }
  
  function drawConstellation() {
    if (!constellationCanvas) return;
    const ctx = constellationCanvas.getContext('2d');
    if (!ctx) return;
    
    // Clear canvas
    ctx.fillStyle = 'rgba(15, 23, 42, 1)';
    ctx.fillRect(0, 0, canvasWidth, canvasHeight);
    
    // Draw grid pattern
    ctx.strokeStyle = 'rgba(99, 102, 241, 0.05)';
    ctx.lineWidth = 1;
    for (let x = 0; x < canvasWidth; x += 40) {
      ctx.beginPath();
      ctx.moveTo(x, 0);
      ctx.lineTo(x, canvasHeight);
      ctx.stroke();
    }
    for (let y = 0; y < canvasHeight; y += 40) {
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(canvasWidth, y);
      ctx.stroke();
    }
    
    // Draw links
    constellationData.links.forEach(link => {
      const sourcePos = nodePositions.get(link.source);
      const targetPos = nodePositions.get(link.target);
      if (!sourcePos || !targetPos) return;
      
      const gradient = ctx.createLinearGradient(
        sourcePos.x, sourcePos.y,
        targetPos.x, targetPos.y
      );
      
      const alpha = Math.min(0.8, 0.2 + (link.sessions / 10));
      const color = getRiskColor(link.risk);
      
      gradient.addColorStop(0, `${color}40`);
      gradient.addColorStop(0.5, `${color}80`);
      gradient.addColorStop(1, `${color}40`);
      
      ctx.strokeStyle = gradient;
      ctx.lineWidth = Math.max(1, Math.log(link.sessions + 1));
      
      // Animated dashed line
      ctx.setLineDash([5, 5]);
      ctx.lineDashOffset = -time * 0.5;
      
      ctx.beginPath();
      ctx.moveTo(sourcePos.x, sourcePos.y);
      ctx.lineTo(targetPos.x, targetPos.y);
      ctx.stroke();
      
      ctx.setLineDash([]);
    });
    
    // Draw nodes
    constellationData.nodes.forEach(node => {
      const pos = nodePositions.get(node.id);
      if (!pos) return;
      
      const isHovered = hoveredNode?.id === node.id;
      const isSelected = selectedNode?.id === node.id;
      const baseRadius = 8 + Math.log(node.value / 1000 + 1) * 3;
      const radius = isHovered ? baseRadius * 1.3 : baseRadius;
      
      // Glow effect
      const gradient = ctx.createRadialGradient(
        pos.x, pos.y, 0,
        pos.x, pos.y, radius * 3
      );
      
      let color: string;
      switch (node.type) {
        case 'source': color = '#06b6d4'; break;      // cyan
        case 'destination': color = '#8b5cf6'; break; // violet
        case 'application': color = '#f59e0b'; break; // amber
        case 'rule': color = '#10b981'; break;        // emerald
        case 'zone': color = '#ec4899'; break;        // pink
        default: color = '#6b7280';
      }
      
      if (node.risk >= 70) color = '#ef4444';
      else if (node.risk >= 50) color = '#f97316';
      
      gradient.addColorStop(0, `${color}ff`);
      gradient.addColorStop(0.4, `${color}80`);
      gradient.addColorStop(1, `${color}00`);
      
      ctx.fillStyle = gradient;
      ctx.beginPath();
      ctx.arc(pos.x, pos.y, radius * 3, 0, Math.PI * 2);
      ctx.fill();
      
      // Main node
      ctx.fillStyle = color;
      ctx.beginPath();
      ctx.arc(pos.x, pos.y, radius, 0, Math.PI * 2);
      ctx.fill();
      
      // Border
      ctx.strokeStyle = isSelected ? '#ffffff' : `${color}80`;
      ctx.lineWidth = isSelected ? 3 : 2;
      ctx.stroke();
      
      // Pulse animation for high-risk nodes
      if (node.risk >= 70) {
        const pulseRadius = radius + Math.sin(time * 0.1) * 5 + 5;
        ctx.strokeStyle = `${color}40`;
        ctx.lineWidth = 2;
        ctx.beginPath();
        ctx.arc(pos.x, pos.y, pulseRadius, 0, Math.PI * 2);
        ctx.stroke();
      }
      
      // Label
      if (isHovered || isSelected || node.value > 100000) {
        ctx.fillStyle = '#ffffff';
        ctx.font = isHovered ? 'bold 12px Inter' : '10px Inter';
        ctx.textAlign = 'center';
        ctx.textBaseline = 'bottom';
        ctx.fillText(node.label, pos.x, pos.y - radius - 5);
        
        // Value label
        ctx.fillStyle = '#94a3b8';
        ctx.font = '9px Inter';
        ctx.textBaseline = 'top';
        ctx.fillText(formatBytes(node.value), pos.x, pos.y + radius + 5);
      }
    });
    
    // Draw legend
    drawConstellationLegend(ctx);
  }
  
  function drawConstellationLegend(ctx: CanvasRenderingContext2D) {
    const legendX = 20;
    let legendY = 20;
    const boxSize = 12;
    const spacing = 22;
    
    ctx.font = 'bold 11px Inter';
    ctx.fillStyle = '#ffffff';
    ctx.fillText('Node Types', legendX, legendY);
    legendY += 18;
    
    const types = [
      { label: 'Source', color: '#06b6d4' },
      { label: 'Destination', color: '#8b5cf6' },
      { label: 'Application', color: '#f59e0b' },
    ];
    
    types.forEach(type => {
      ctx.fillStyle = type.color;
      ctx.fillRect(legendX, legendY - boxSize/2, boxSize, boxSize);
      ctx.fillStyle = '#94a3b8';
      ctx.font = '10px Inter';
      ctx.textBaseline = 'middle';
      ctx.fillText(type.label, legendX + boxSize + 8, legendY);
      legendY += spacing;
    });
  }

  // =============================================================================
  // THREAT RADAR VISUALIZATION
  // =============================================================================
  
  function drawRadar() {
    if (!radarCanvas) return;
    const ctx = radarCanvas.getContext('2d');
    if (!ctx) return;
    
    const centerX = canvasWidth / 2;
    const centerY = canvasHeight / 2;
    const maxRadius = Math.min(canvasWidth, canvasHeight) * 0.4;
    
    // Clear
    ctx.fillStyle = 'rgba(15, 23, 42, 1)';
    ctx.fillRect(0, 0, canvasWidth, canvasHeight);
    
    // Draw radar circles
    for (let i = 1; i <= 4; i++) {
      const radius = (maxRadius / 4) * i;
      const alpha = 0.1 + (i * 0.05);
      
      ctx.strokeStyle = `rgba(99, 102, 241, ${alpha})`;
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.arc(centerX, centerY, radius, 0, Math.PI * 2);
      ctx.stroke();
      
      // Risk label
      ctx.fillStyle = '#64748b';
      ctx.font = '9px Inter';
      ctx.textAlign = 'right';
      const riskLabel = ['Low', 'Medium', 'High', 'Critical'][i - 1];
      ctx.fillText(riskLabel, centerX + radius - 5, centerY - 5);
    }
    
    // Draw radar lines (8 directions)
    for (let i = 0; i < 8; i++) {
      const angle = (i / 8) * Math.PI * 2;
      ctx.strokeStyle = 'rgba(99, 102, 241, 0.15)';
      ctx.beginPath();
      ctx.moveTo(centerX, centerY);
      ctx.lineTo(
        centerX + Math.cos(angle) * maxRadius,
        centerY + Math.sin(angle) * maxRadius
      );
      ctx.stroke();
    }
    
    // Sweep animation
    const sweepAngle = (time * 0.02) % (Math.PI * 2);
    const sweepGradient = ctx.createConicGradient(sweepAngle, centerX, centerY);
    sweepGradient.addColorStop(0, 'rgba(34, 197, 94, 0.3)');
    sweepGradient.addColorStop(0.1, 'rgba(34, 197, 94, 0)');
    sweepGradient.addColorStop(1, 'rgba(34, 197, 94, 0)');
    
    ctx.fillStyle = sweepGradient;
    ctx.beginPath();
    ctx.arc(centerX, centerY, maxRadius, 0, Math.PI * 2);
    ctx.fill();
    
    // Draw threats
    threatSessions.forEach((session, i) => {
      const threat = session.threat_assessment!;
      const angle = (i / threatSessions.length) * Math.PI * 2;
      const distance = (threat.threat_score / 100) * maxRadius;
      
      const x = centerX + Math.cos(angle) * distance;
      const y = centerY + Math.sin(angle) * distance;
      
      // Threat blip
      const color = getRiskColor(threat.threat_score);
      const blipRadius = 4 + Math.sin(time * 0.1 + i) * 2;
      
      // Glow
      const gradient = ctx.createRadialGradient(x, y, 0, x, y, blipRadius * 4);
      gradient.addColorStop(0, `${color}80`);
      gradient.addColorStop(1, `${color}00`);
      ctx.fillStyle = gradient;
      ctx.beginPath();
      ctx.arc(x, y, blipRadius * 4, 0, Math.PI * 2);
      ctx.fill();
      
      // Core
      ctx.fillStyle = color;
      ctx.beginPath();
      ctx.arc(x, y, blipRadius, 0, Math.PI * 2);
      ctx.fill();
      
      ctx.strokeStyle = '#ffffff';
      ctx.lineWidth = 1;
      ctx.stroke();
    });
    
    // Center marker
    ctx.fillStyle = '#22c55e';
    ctx.beginPath();
    ctx.arc(centerX, centerY, 6, 0, Math.PI * 2);
    ctx.fill();
    
    // Title
    ctx.fillStyle = '#ffffff';
    ctx.font = 'bold 14px Inter';
    ctx.textAlign = 'center';
    ctx.fillText('Threat Radar', centerX, 30);
    
    ctx.fillStyle = '#94a3b8';
    ctx.font = '11px Inter';
    ctx.fillText(`${threatSessions.length} Active Threats`, centerX, 48);
  }

  // =============================================================================
  // SESSION RIVER VISUALIZATION
  // =============================================================================
  
  function drawRiver() {
    if (!riverCanvas) return;
    const ctx = riverCanvas.getContext('2d');
    if (!ctx) return;
    
    ctx.fillStyle = 'rgba(15, 23, 42, 1)';
    ctx.fillRect(0, 0, canvasWidth, canvasHeight);
    
    // Time axis
    const now = Date.now();
    const timeRange = 3600000; // 1 hour
    const margin = { left: 60, right: 20, top: 60, bottom: 40 };
    const plotWidth = canvasWidth - margin.left - margin.right;
    const plotHeight = canvasHeight - margin.top - margin.bottom;
    
    // Draw time axis
    ctx.strokeStyle = 'rgba(99, 102, 241, 0.3)';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(margin.left, canvasHeight - margin.bottom);
    ctx.lineTo(canvasWidth - margin.right, canvasHeight - margin.bottom);
    ctx.stroke();
    
    // Time labels
    ctx.fillStyle = '#64748b';
    ctx.font = '10px Inter';
    ctx.textAlign = 'center';
    for (let i = 0; i <= 6; i++) {
      const x = margin.left + (plotWidth / 6) * i;
      const t = now - timeRange + (timeRange / 6) * i;
      const date = new Date(t);
      ctx.fillText(
        date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }),
        x,
        canvasHeight - margin.bottom + 20
      );
      
      // Grid line
      ctx.strokeStyle = 'rgba(99, 102, 241, 0.1)';
      ctx.beginPath();
      ctx.moveTo(x, margin.top);
      ctx.lineTo(x, canvasHeight - margin.bottom);
      ctx.stroke();
    }
    
    // Group sessions by application for river bands
    const appGroups = new Map<string, SessionAnalysis[]>();
    sessions.forEach(s => {
      const app = s.session.application;
      if (!appGroups.has(app)) appGroups.set(app, []);
      appGroups.get(app)!.push(s);
    });
    
    // Color palette for apps
    const appColors = [
      '#06b6d4', '#8b5cf6', '#f59e0b', '#10b981', '#ec4899',
      '#3b82f6', '#f97316', '#14b8a6', '#a855f7', '#f43f5e'
    ];
    
    // Draw river bands (stacked area)
    let appIndex = 0;
    const bandHeight = plotHeight / Math.max(appGroups.size, 1);
    
    appGroups.forEach((sessionGroup, appName) => {
      const color = appColors[appIndex % appColors.length];
      const baseY = margin.top + bandHeight * appIndex;
      
      // Draw flow band
      ctx.fillStyle = `${color}30`;
      ctx.strokeStyle = color;
      ctx.lineWidth = 2;
      
      ctx.beginPath();
      ctx.moveTo(margin.left, baseY + bandHeight);
      
      // Create wave pattern based on session activity
      const points: { x: number; y: number }[] = [];
      for (let x = 0; x <= plotWidth; x += 10) {
        const timeOffset = (x / plotWidth) * timeRange;
        const timePoint = now - timeRange + timeOffset;
        
        // Count sessions active at this time
        const activeSessions = sessionGroup.filter(s => {
          const startTime = s.session.start_time ? new Date(s.session.start_time).getTime() : now;
          return startTime <= timePoint;
        }).length;
        
        const waveHeight = (activeSessions / sessionGroup.length) * bandHeight * 0.6;
        const waveY = baseY + bandHeight - waveHeight - 10;
        
        // Add some wave motion
        const wave = Math.sin(x * 0.05 + time * 0.05) * 5;
        
        points.push({ x: margin.left + x, y: waveY + wave });
      }
      
      // Draw smooth curve
      points.forEach((p, i) => {
        if (i === 0) {
          ctx.lineTo(p.x, p.y);
        } else {
          const prev = points[i - 1];
          const cpX = (prev.x + p.x) / 2;
          ctx.quadraticCurveTo(prev.x, prev.y, cpX, (prev.y + p.y) / 2);
        }
      });
      
      ctx.lineTo(canvasWidth - margin.right, baseY + bandHeight);
      ctx.closePath();
      ctx.fill();
      ctx.stroke();
      
      // App label
      ctx.fillStyle = '#ffffff';
      ctx.font = 'bold 11px Inter';
      ctx.textAlign = 'left';
      ctx.fillText(appName, margin.left + 5, baseY + 15);
      
      ctx.fillStyle = '#94a3b8';
      ctx.font = '10px Inter';
      ctx.fillText(`${sessionGroup.length} sessions`, margin.left + 5, baseY + 28);
      
      appIndex++;
    });
    
    // Title
    ctx.fillStyle = '#ffffff';
    ctx.font = 'bold 14px Inter';
    ctx.textAlign = 'center';
    ctx.fillText('Session Flow River', canvasWidth / 2, 30);
    
    ctx.fillStyle = '#94a3b8';
    ctx.font = '11px Inter';
    ctx.fillText(`Traffic patterns over time`, canvasWidth / 2, 48);
  }

  // =============================================================================
  // ZONE MATRIX VISUALIZATION
  // =============================================================================
  
  function drawMatrix() {
    if (!constellationCanvas) return;
    const ctx = constellationCanvas.getContext('2d');
    if (!ctx) return;
    
    ctx.fillStyle = 'rgba(15, 23, 42, 1)';
    ctx.fillRect(0, 0, canvasWidth, canvasHeight);
    
    if (uniqueZones.length === 0) {
      ctx.fillStyle = '#64748b';
      ctx.font = '14px Inter';
      ctx.textAlign = 'center';
      ctx.fillText('No zone flow data available', canvasWidth / 2, canvasHeight / 2);
      return;
    }
    
    const margin = { left: 120, right: 40, top: 80, bottom: 60 };
    const cellSize = Math.min(
      (canvasWidth - margin.left - margin.right) / uniqueZones.length,
      (canvasHeight - margin.top - margin.bottom) / uniqueZones.length,
      60
    );
    
    // Find max value for scaling
    const maxFlow = Math.max(...zoneFlows.map(f => f.session_count), 1);
    
    // Draw column headers (destination zones)
    ctx.fillStyle = '#ffffff';
    ctx.font = 'bold 10px Inter';
    ctx.textAlign = 'center';
    uniqueZones.forEach((zone, i) => {
      const x = margin.left + i * cellSize + cellSize / 2;
      ctx.save();
      ctx.translate(x, margin.top - 10);
      ctx.rotate(-Math.PI / 4);
      ctx.fillText(zone, 0, 0);
      ctx.restore();
    });
    
    // Draw row headers (source zones)
    ctx.textAlign = 'right';
    uniqueZones.forEach((zone, i) => {
      const y = margin.top + i * cellSize + cellSize / 2;
      ctx.fillText(zone, margin.left - 10, y + 4);
    });
    
    // Draw matrix cells
    uniqueZones.forEach((srcZone, i) => {
      uniqueZones.forEach((dstZone, j) => {
        const x = margin.left + j * cellSize;
        const y = margin.top + i * cellSize;
        
        // Find flow data
        const flow = zoneFlows.find(
          f => f.source_zone === srcZone && f.destination_zone === dstZone
        );
        
        const value = flow?.session_count || 0;
        const intensity = value / maxFlow;
        
        // Cell background with intensity
        if (value > 0) {
          const hue = 260 - intensity * 200; // purple to cyan
          ctx.fillStyle = `hsla(${hue}, 80%, 50%, ${0.2 + intensity * 0.6})`;
        } else {
          ctx.fillStyle = 'rgba(99, 102, 241, 0.05)';
        }
        
        ctx.fillRect(x + 1, y + 1, cellSize - 2, cellSize - 2);
        
        // Cell border
        ctx.strokeStyle = 'rgba(99, 102, 241, 0.2)';
        ctx.lineWidth = 1;
        ctx.strokeRect(x + 1, y + 1, cellSize - 2, cellSize - 2);
        
        // Value label
        if (value > 0) {
          ctx.fillStyle = intensity > 0.5 ? '#ffffff' : '#94a3b8';
          ctx.font = intensity > 0.3 ? 'bold 11px Inter' : '10px Inter';
          ctx.textAlign = 'center';
          ctx.textBaseline = 'middle';
          ctx.fillText(
            value.toLocaleString(),
            x + cellSize / 2,
            y + cellSize / 2
          );
        }
      });
    });
    
    // Title and labels
    ctx.fillStyle = '#ffffff';
    ctx.font = 'bold 14px Inter';
    ctx.textAlign = 'center';
    ctx.fillText('Zone Traffic Matrix', canvasWidth / 2, 30);
    
    ctx.fillStyle = '#94a3b8';
    ctx.font = '11px Inter';
    ctx.fillText('Source → Destination', canvasWidth / 2, 48);
    
    // Legend
    const legendX = canvasWidth - margin.right - 150;
    const legendY = canvasHeight - 30;
    const legendWidth = 120;
    const legendHeight = 12;
    
    const legendGradient = ctx.createLinearGradient(legendX, 0, legendX + legendWidth, 0);
    legendGradient.addColorStop(0, 'rgba(99, 102, 241, 0.2)');
    legendGradient.addColorStop(0.5, 'rgba(139, 92, 246, 0.6)');
    legendGradient.addColorStop(1, 'rgba(6, 182, 212, 0.9)');
    
    ctx.fillStyle = legendGradient;
    ctx.fillRect(legendX, legendY, legendWidth, legendHeight);
    
    ctx.fillStyle = '#94a3b8';
    ctx.font = '9px Inter';
    ctx.textAlign = 'left';
    ctx.fillText('Low', legendX, legendY - 5);
    ctx.textAlign = 'right';
    ctx.fillText('High', legendX + legendWidth, legendY - 5);
  }

  // =============================================================================
  // ANIMATION LOOP
  // =============================================================================
  
  function animate() {
    time++;
    
    if (activeView === 'constellation') {
      simulateForces();
      drawConstellation();
    } else if (activeView === 'radar') {
      drawRadar();
    } else if (activeView === 'river') {
      drawRiver();
    } else if (activeView === 'matrix') {
      drawMatrix();
    }
    
    animationFrame = requestAnimationFrame(animate);
  }

  // =============================================================================
  // EVENT HANDLERS
  // =============================================================================
  
  function handleCanvasMouseMove(event: MouseEvent) {
    const rect = constellationCanvas?.getBoundingClientRect();
    if (!rect) return;
    
    mousePos = {
      x: event.clientX - rect.left,
      y: event.clientY - rect.top
    };
    
    // Find hovered node
    hoveredNode = null;
    constellationData.nodes.forEach(node => {
      const pos = nodePositions.get(node.id);
      if (!pos) return;
      
      const dx = mousePos.x - pos.x;
      const dy = mousePos.y - pos.y;
      const dist = Math.sqrt(dx * dx + dy * dy);
      
      if (dist < 20) {
        hoveredNode = node;
      }
    });
  }
  
  function handleCanvasClick() {
    if (hoveredNode) {
      selectedNode = hoveredNode;
      
      // Find associated sessions
      const nodeType = hoveredNode.type;
      const nodeLabel = hoveredNode.label;
      
      const matchingSessions = sessions.filter(s => {
        if (nodeType === 'source') return s.session.source_ip === nodeLabel;
        if (nodeType === 'destination') return s.session.destination_ip === nodeLabel;
        if (nodeType === 'application') return s.session.application === nodeLabel;
        return false;
      });
      
      if (matchingSessions.length > 0 && onSessionSelect) {
        onSessionSelect(matchingSessions[0]);
      }
    } else {
      selectedNode = null;
    }
  }

  // =============================================================================
  // LIFECYCLE
  // =============================================================================
  
  onMount(() => {
    initializeNodePositions();
    animationFrame = requestAnimationFrame(animate);
  });
  
  onDestroy(() => {
    if (animationFrame) {
      cancelAnimationFrame(animationFrame);
    }
  });
  
  // Re-initialize when sessions change
  $: if (sessions.length > 0) {
    initializeNodePositions();
  }
</script>

<!-- =============================================================================
     TEMPLATE
     ============================================================================= -->

<div class="visualization-container">
  <!-- Header with view selector -->
  <div class="viz-header">
    <div class="viz-title">
      <Sparkles class="w-5 h-5 text-purple-400" />
      <span>Session Visualization</span>
    </div>
    
    <div class="view-tabs">
      <button
        class="tab-btn"
        class:active={activeView === 'constellation'}
        on:click={() => activeView = 'constellation'}
      >
        <Network class="w-4 h-4" />
        <span>Constellation</span>
      </button>
      
      <button
        class="tab-btn"
        class:active={activeView === 'radar'}
        on:click={() => activeView = 'radar'}
      >
        <Radar class="w-4 h-4" />
        <span>Threat Radar</span>
      </button>
      
      <button
        class="tab-btn"
        class:active={activeView === 'river'}
        on:click={() => activeView = 'river'}
      >
        <Waves class="w-4 h-4" />
        <span>Flow River</span>
      </button>
      
      <button
        class="tab-btn"
        class:active={activeView === 'matrix'}
        on:click={() => activeView = 'matrix'}
      >
        <Grid3X3 class="w-4 h-4" />
        <span>Zone Matrix</span>
      </button>
    </div>
    
    <!-- Quick stats -->
    <div class="quick-stats">
      <div class="stat">
        <Activity class="w-4 h-4 text-cyan-400" />
        <span class="value">{totalSessions}</span>
        <span class="label">Sessions</span>
      </div>
      <div class="stat threat">
        <AlertTriangle class="w-4 h-4 text-red-400" />
        <span class="value">{threatSessions.length}</span>
        <span class="label">Threats</span>
      </div>
      <div class="stat drift">
        <GitBranch class="w-4 h-4 text-amber-400" />
        <span class="value">{driftSessions.length}</span>
        <span class="label">Drifts</span>
      </div>
    </div>
  </div>
  
  <!-- Canvas container -->
  <div class="canvas-container">
    {#if activeView === 'constellation' || activeView === 'matrix'}
      <canvas
        bind:this={constellationCanvas}
        width={canvasWidth}
        height={canvasHeight}
        on:mousemove={handleCanvasMouseMove}
        on:click={handleCanvasClick}
        class="viz-canvas"
      />
    {:else if activeView === 'radar'}
      <canvas
        bind:this={radarCanvas}
        width={canvasWidth}
        height={canvasHeight}
        class="viz-canvas"
      />
    {:else if activeView === 'river'}
      <canvas
        bind:this={riverCanvas}
        width={canvasWidth}
        height={canvasHeight}
        class="viz-canvas"
      />
    {/if}
    
    <!-- Tooltip -->
    {#if hoveredNode}
      <div 
        class="node-tooltip"
        style="left: {mousePos.x + 15}px; top: {mousePos.y - 10}px"
      >
        <div class="tooltip-header">
          <span class="tooltip-type">{hoveredNode.type}</span>
          <span class="tooltip-label">{hoveredNode.label}</span>
        </div>
        <div class="tooltip-stats">
          <span>Traffic: {formatBytes(hoveredNode.value)}</span>
          <span class="risk" style="color: {getRiskColor(hoveredNode.risk)}">
            Risk: {hoveredNode.risk}
          </span>
        </div>
      </div>
    {/if}
  </div>
  
  <!-- Risk distribution bar -->
  <div class="risk-bar">
    <span class="risk-label">Risk Distribution:</span>
    <div class="risk-segments">
      {#if riskStats.critical > 0}
        <div 
          class="segment critical" 
          style="flex: {riskStats.critical}"
          title="Critical: {riskStats.critical}"
        />
      {/if}
      {#if riskStats.high > 0}
        <div 
          class="segment high" 
          style="flex: {riskStats.high}"
          title="High: {riskStats.high}"
        />
      {/if}
      {#if riskStats.medium > 0}
        <div 
          class="segment medium" 
          style="flex: {riskStats.medium}"
          title="Medium: {riskStats.medium}"
        />
      {/if}
      {#if riskStats.low > 0}
        <div 
          class="segment low" 
          style="flex: {riskStats.low}"
          title="Low: {riskStats.low}"
        />
      {/if}
      {#if riskStats.none > 0}
        <div 
          class="segment none" 
          style="flex: {riskStats.none}"
          title="None: {riskStats.none}"
        />
      {/if}
    </div>
    <div class="risk-legend">
      <span class="legend-item critical">Critical</span>
      <span class="legend-item high">High</span>
      <span class="legend-item medium">Medium</span>
      <span class="legend-item low">Low</span>
      <span class="legend-item none">None</span>
    </div>
  </div>
</div>

<!-- =============================================================================
     STYLES
     ============================================================================= -->

<style>
  .visualization-container {
    @apply bg-slate-900/50 backdrop-blur-sm rounded-xl border border-indigo-500/20 overflow-hidden;
    background: linear-gradient(145deg, rgba(30, 41, 59, 0.8), rgba(15, 23, 42, 0.95));
  }
  
  .viz-header {
    @apply flex items-center justify-between px-4 py-3 border-b border-indigo-500/20;
    background: linear-gradient(90deg, rgba(99, 102, 241, 0.1), transparent);
  }
  
  .viz-title {
    @apply flex items-center gap-2 text-white font-semibold;
  }
  
  .view-tabs {
    @apply flex gap-1;
  }
  
  .tab-btn {
    @apply flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-sm font-medium 
           text-slate-400 hover:text-white hover:bg-white/5 transition-all;
  }
  
  .tab-btn.active {
    @apply text-white bg-indigo-500/20;
    box-shadow: 0 0 15px rgba(99, 102, 241, 0.3);
  }
  
  .quick-stats {
    @apply flex gap-4;
  }
  
  .stat {
    @apply flex items-center gap-1.5 text-sm;
  }
  
  .stat .value {
    @apply font-bold text-white;
  }
  
  .stat .label {
    @apply text-slate-500;
  }
  
  .canvas-container {
    @apply relative;
    height: 500px;
  }
  
  .viz-canvas {
    @apply w-full h-full cursor-crosshair;
  }
  
  .node-tooltip {
    @apply absolute z-50 px-3 py-2 bg-slate-800/95 backdrop-blur-sm 
           rounded-lg border border-indigo-500/30 shadow-xl pointer-events-none;
  }
  
  .tooltip-header {
    @apply flex items-center gap-2 mb-1;
  }
  
  .tooltip-type {
    @apply text-xs px-1.5 py-0.5 rounded bg-indigo-500/30 text-indigo-300 uppercase;
  }
  
  .tooltip-label {
    @apply font-medium text-white;
  }
  
  .tooltip-stats {
    @apply flex flex-col gap-0.5 text-xs text-slate-400;
  }
  
  .tooltip-stats .risk {
    @apply font-semibold;
  }
  
  .risk-bar {
    @apply flex items-center gap-3 px-4 py-3 border-t border-indigo-500/20;
    background: rgba(15, 23, 42, 0.5);
  }
  
  .risk-label {
    @apply text-xs text-slate-500 whitespace-nowrap;
  }
  
  .risk-segments {
    @apply flex flex-1 h-2 rounded-full overflow-hidden;
    background: rgba(99, 102, 241, 0.1);
  }
  
  .segment {
    @apply min-w-[2px] transition-all;
  }
  
  .segment.critical { background: #ef4444; }
  .segment.high { background: #f97316; }
  .segment.medium { background: #eab308; }
  .segment.low { background: #22c55e; }
  .segment.none { background: #06b6d4; }
  
  .risk-legend {
    @apply flex gap-3 text-xs;
  }
  
  .legend-item {
    @apply flex items-center gap-1;
  }
  
  .legend-item::before {
    content: '';
    @apply w-2 h-2 rounded-full;
  }
  
  .legend-item.critical::before { background: #ef4444; }
  .legend-item.high::before { background: #f97316; }
  .legend-item.medium::before { background: #eab308; }
  .legend-item.low::before { background: #22c55e; }
  .legend-item.none::before { background: #06b6d4; }
  
  .legend-item { @apply text-slate-500; }
  .legend-item.critical { @apply text-red-400; }
  .legend-item.high { @apply text-orange-400; }
  .legend-item.medium { @apply text-yellow-400; }
  .legend-item.low { @apply text-green-400; }
  .legend-item.none { @apply text-cyan-400; }
</style>

