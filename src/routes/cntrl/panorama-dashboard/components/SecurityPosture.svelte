<!--
  ═══════════════════════════════════════════════════════════════════════════════════
  SECURITY POSTURE v5.0 - Fleet Security Overview
  ═══════════════════════════════════════════════════════════════════════════════════
  
  Comprehensive security posture visualization for the firewall fleet.
  
  FEATURES:
  • Security score with grade visualization
  • Content version analysis
  • Certificate expiry monitoring
  • HA status overview
  • Vulnerability indicators
  • Compliance summary
  
  @version 5.0.0
-->

<script lang="ts">
  import { fade, fly, scale } from 'svelte/transition';
  import { quintOut, cubicOut, backOut } from 'svelte/easing';
  import { 
    Shield, ShieldCheck, ShieldAlert, ShieldX, Lock, Unlock,
    Key, Clock, AlertTriangle, CheckCircle, XCircle, Server,
    Globe, FileText, RefreshCw, TrendingUp, TrendingDown,
    Activity, Zap, Eye, Database, Cpu, Calendar
  } from 'lucide-svelte';

  // ═══════════════════════════════════════════════════════════════════════════════
  // PROPS
  // ═══════════════════════════════════════════════════════════════════════════════

  export let firewalls: any[] = [];
  export let systemInfo: any = null;
  export let thresholds = {
    cpuWarning: 70,
    cpuCritical: 90,
    memoryWarning: 75,
    memoryCritical: 90,
  };

  // ═══════════════════════════════════════════════════════════════════════════════
  // COMPUTED
  // ═══════════════════════════════════════════════════════════════════════════════

  // Security Score Calculation
  $: securityScore = calculateSecurityScore();
  $: securityGrade = getSecurityGrade(securityScore);

  function calculateSecurityScore(): number {
    if (firewalls.length === 0) return 100;

    let score = 100;
    let factors = {
      connectivity: 0,
      contentVersions: 0,
      haCompliance: 0,
      resourceHealth: 0,
      certExpiry: 0
    };

    // Connectivity (25 points)
    const connectedCount = firewalls.filter(fw => fw.device?.connected).length;
    factors.connectivity = (connectedCount / firewalls.length) * 25;

    // Content Versions (25 points) - check for outdated content
    const threatVersions = firewalls.map(fw => fw.device?.threat_version).filter(Boolean);
    if (threatVersions.length > 0) {
      const uniqueVersions = new Set(threatVersions);
      // More uniform = better security posture
      factors.contentVersions = uniqueVersions.size === 1 ? 25 : Math.max(0, 25 - (uniqueVersions.size * 3));
    } else {
      factors.contentVersions = 15; // Partial credit if no data
    }

    // HA Compliance (20 points)
    const haDevices = firewalls.filter(fw => fw.device?.ha_state).length;
    const standaloneDevices = firewalls.length - haDevices;
    // More HA pairs = better
    factors.haCompliance = haDevices > 0 ? Math.min(20, (haDevices / firewalls.length) * 20 + 5) : 10;

    // Resource Health (20 points)
    const healthyDevices = firewalls.filter(fw => fw.status === 'healthy').length;
    factors.resourceHealth = (healthyDevices / firewalls.length) * 20;

    // Certificate Expiry (10 points)
    const certsExpiringSoon = firewalls.filter(fw => {
      if (!fw.device?.cert_expiry) return false;
      try {
        const expiry = new Date(fw.device.cert_expiry);
        const daysUntil = Math.floor((expiry.getTime() - Date.now()) / (1000 * 60 * 60 * 24));
        return daysUntil < 30;
      } catch {
        return false;
      }
    }).length;
    factors.certExpiry = Math.max(0, 10 - (certsExpiringSoon * 2));

    score = Object.values(factors).reduce((a, b) => a + b, 0);
    return Math.round(Math.min(100, Math.max(0, score)));
  }

  function getSecurityGrade(score: number): { grade: string; color: string; label: string } {
    if (score >= 90) return { grade: 'A', color: '#10b981', label: 'Excellent' };
    if (score >= 80) return { grade: 'B', color: '#22c55e', label: 'Good' };
    if (score >= 70) return { grade: 'C', color: '#f59e0b', label: 'Fair' };
    if (score >= 60) return { grade: 'D', color: '#f97316', label: 'Poor' };
    return { grade: 'F', color: '#ef4444', label: 'Critical' };
  }

  // Content Version Analysis
  $: versionAnalysis = analyzeVersions();

  function analyzeVersions() {
    const threatVersions: Record<string, number> = {};
    const appVersions: Record<string, number> = {};
    const urlVersions: Record<string, number> = {};

    firewalls.forEach(fw => {
      if (fw.device?.threat_version) {
        threatVersions[fw.device.threat_version] = (threatVersions[fw.device.threat_version] || 0) + 1;
      }
      if (fw.device?.app_version) {
        appVersions[fw.device.app_version] = (appVersions[fw.device.app_version] || 0) + 1;
      }
      if (fw.device?.url_filtering_version) {
        urlVersions[fw.device.url_filtering_version] = (urlVersions[fw.device.url_filtering_version] || 0) + 1;
      }
    });

    return {
      threat: Object.entries(threatVersions).sort((a, b) => b[1] - a[1]),
      app: Object.entries(appVersions).sort((a, b) => b[1] - a[1]),
      url: Object.entries(urlVersions).sort((a, b) => b[1] - a[1])
    };
  }

  // Certificate Expiry Analysis
  $: certAnalysis = analyzeCertificates();

  function analyzeCertificates() {
    const categories = {
      expired: 0,
      expiringSoon: 0,  // < 30 days
      expiringLater: 0, // 30-90 days
      healthy: 0,       // > 90 days
      unknown: 0
    };

    firewalls.forEach(fw => {
      if (!fw.device?.cert_expiry) {
        categories.unknown++;
        return;
      }

      try {
        const expiry = new Date(fw.device.cert_expiry);
        const daysUntil = Math.floor((expiry.getTime() - Date.now()) / (1000 * 60 * 60 * 24));

        if (daysUntil < 0) categories.expired++;
        else if (daysUntil < 30) categories.expiringSoon++;
        else if (daysUntil < 90) categories.expiringLater++;
        else categories.healthy++;
      } catch {
        categories.unknown++;
      }
    });

    return categories;
  }

  // HA Analysis
  $: haAnalysis = {
    active: firewalls.filter(fw => fw.device?.ha_state?.toLowerCase() === 'active').length,
    passive: firewalls.filter(fw => fw.device?.ha_state?.toLowerCase() === 'passive').length,
    standalone: firewalls.filter(fw => !fw.device?.ha_state).length,
    total: firewalls.length
  };

  // Compliance Checks
  $: complianceChecks = [
    {
      name: 'All Devices Connected',
      status: firewalls.every(fw => fw.device?.connected),
      count: firewalls.filter(fw => fw.device?.connected).length,
      total: firewalls.length
    },
    {
      name: 'Threat DB Updated',
      status: versionAnalysis.threat.length <= 2,
      count: versionAnalysis.threat.length,
      total: firewalls.length
    },
    {
      name: 'HA Configured',
      status: haAnalysis.standalone < haAnalysis.total * 0.5,
      count: haAnalysis.active + haAnalysis.passive,
      total: firewalls.length
    },
    {
      name: 'Healthy Resources',
      status: firewalls.filter(fw => fw.status === 'healthy').length > firewalls.length * 0.8,
      count: firewalls.filter(fw => fw.status === 'healthy').length,
      total: firewalls.length
    },
    {
      name: 'Valid Certificates',
      status: certAnalysis.expired === 0 && certAnalysis.expiringSoon === 0,
      count: certAnalysis.healthy + certAnalysis.expiringLater,
      total: firewalls.length - certAnalysis.unknown
    }
  ];

  $: passedChecks = complianceChecks.filter(c => c.status).length;
</script>

<div class="security-posture" in:fade={{ duration: 300 }}>
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- SECURITY SCORE CARD -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <section class="panel score-panel" in:fly={{ y: 20, duration: 400, easing: quintOut }}>
    <div class="panel-header">
      <div class="panel-title">
        <Shield class="w-4 h-4" />
        <span>Security Posture Score</span>
      </div>
    </div>
    
    <div class="score-content">
      <div class="score-visual">
        <svg class="score-ring" viewBox="0 0 200 200">
          <circle 
            cx="100" cy="100" r="85" 
            fill="none" 
            stroke="rgba(71, 85, 105, 0.2)" 
            stroke-width="12"
          />
          <circle 
            cx="100" cy="100" r="85" 
            fill="none" 
            stroke={securityGrade.color}
            stroke-width="12"
            stroke-linecap="round"
            stroke-dasharray="{securityScore * 5.34} 534"
            transform="rotate(-90 100 100)"
            style="transition: stroke-dasharray 0.8s ease"
          />
        </svg>
        <div class="score-center">
          <span class="grade" style="color: {securityGrade.color}">{securityGrade.grade}</span>
          <span class="score-value">{securityScore}</span>
          <span class="score-label">{securityGrade.label}</span>
        </div>
      </div>

      <div class="score-breakdown">
        <h4>Score Factors</h4>
        <div class="factor-list">
          <div class="factor">
            <span class="factor-label">Connectivity</span>
            <div class="factor-bar">
              <div class="factor-fill" style="width: {(firewalls.filter(fw => fw.device?.connected).length / Math.max(firewalls.length, 1)) * 100}%; background: #10b981"></div>
            </div>
            <span class="factor-value">{firewalls.filter(fw => fw.device?.connected).length}/{firewalls.length}</span>
          </div>
          <div class="factor">
            <span class="factor-label">Resource Health</span>
            <div class="factor-bar">
              <div class="factor-fill" style="width: {(firewalls.filter(fw => fw.status === 'healthy').length / Math.max(firewalls.length, 1)) * 100}%; background: #22c55e"></div>
            </div>
            <span class="factor-value">{firewalls.filter(fw => fw.status === 'healthy').length}/{firewalls.length}</span>
          </div>
          <div class="factor">
            <span class="factor-label">HA Coverage</span>
            <div class="factor-bar">
              <div class="factor-fill" style="width: {((haAnalysis.active + haAnalysis.passive) / Math.max(firewalls.length, 1)) * 100}%; background: #06b6d4"></div>
            </div>
            <span class="factor-value">{haAnalysis.active + haAnalysis.passive}/{firewalls.length}</span>
          </div>
          <div class="factor">
            <span class="factor-label">Content Uniformity</span>
            <div class="factor-bar">
              <div class="factor-fill" style="width: {versionAnalysis.threat.length > 0 ? Math.max(0, 100 - (versionAnalysis.threat.length - 1) * 20) : 100}%; background: #8b5cf6"></div>
            </div>
            <span class="factor-value">{versionAnalysis.threat.length} ver{versionAnalysis.threat.length !== 1 ? 's' : ''}</span>
          </div>
        </div>
      </div>
    </div>
  </section>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- COMPLIANCE CHECKS -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <section class="panel compliance-panel" in:fly={{ y: 20, duration: 400, delay: 100, easing: quintOut }}>
    <div class="panel-header">
      <div class="panel-title">
        <ShieldCheck class="w-4 h-4" />
        <span>Compliance Checks</span>
      </div>
      <span class="compliance-badge" class:success={passedChecks === complianceChecks.length} class:warning={passedChecks < complianceChecks.length && passedChecks >= complianceChecks.length / 2}>
        {passedChecks}/{complianceChecks.length} Passed
      </span>
    </div>
    
    <div class="compliance-list">
      {#each complianceChecks as check, i}
        <div 
          class="compliance-item" 
          class:passed={check.status}
          in:fly={{ x: -10, duration: 300, delay: 150 + i * 50, easing: cubicOut }}
        >
          <div class="check-icon" class:success={check.status}>
            {#if check.status}
              <CheckCircle class="w-4 h-4" />
            {:else}
              <XCircle class="w-4 h-4" />
            {/if}
          </div>
          <span class="check-name">{check.name}</span>
          <span class="check-count">{check.count}/{check.total}</span>
        </div>
      {/each}
    </div>
  </section>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- CONTENT VERSIONS -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <div class="versions-row">
    <!-- Threat Content -->
    <section class="panel version-panel" in:fly={{ y: 20, duration: 400, delay: 200, easing: quintOut }}>
      <div class="panel-header">
        <div class="panel-title">
          <ShieldAlert class="w-4 h-4" />
          <span>Threat Content</span>
        </div>
        {#if versionAnalysis.threat.length > 1}
          <span class="version-warning">
            <AlertTriangle class="w-3.5 h-3.5" />
            Multiple versions
          </span>
        {/if}
      </div>
      <div class="version-list">
        {#each versionAnalysis.threat.slice(0, 4) as [version, count], i}
          <div class="version-item" in:fly={{ x: -10, duration: 300, delay: 250 + i * 40, easing: cubicOut }}>
            <code class="version-code">{version}</code>
            <div class="version-bar">
              <div class="version-fill" style="width: {(count / firewalls.length) * 100}%"></div>
            </div>
            <span class="version-count">{count}</span>
          </div>
        {/each}
        {#if versionAnalysis.threat.length === 0}
          <div class="no-data">No threat version data available</div>
        {/if}
      </div>
    </section>

    <!-- App-ID Content -->
    <section class="panel version-panel" in:fly={{ y: 20, duration: 400, delay: 250, easing: quintOut }}>
      <div class="panel-header">
        <div class="panel-title">
          <Database class="w-4 h-4" />
          <span>App-ID Content</span>
        </div>
      </div>
      <div class="version-list">
        {#each versionAnalysis.app.slice(0, 4) as [version, count], i}
          <div class="version-item" in:fly={{ x: -10, duration: 300, delay: 300 + i * 40, easing: cubicOut }}>
            <code class="version-code">{version}</code>
            <div class="version-bar">
              <div class="version-fill app" style="width: {(count / firewalls.length) * 100}%"></div>
            </div>
            <span class="version-count">{count}</span>
          </div>
        {/each}
        {#if versionAnalysis.app.length === 0}
          <div class="no-data">No App-ID version data available</div>
        {/if}
      </div>
    </section>
  </div>

  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <!-- CERTIFICATE STATUS & HA OVERVIEW -->
  <!-- ═══════════════════════════════════════════════════════════════════════════ -->
  <div class="status-row">
    <!-- Certificate Status -->
    <section class="panel cert-panel" in:fly={{ y: 20, duration: 400, delay: 300, easing: quintOut }}>
      <div class="panel-header">
        <div class="panel-title">
          <Key class="w-4 h-4" />
          <span>Certificate Status</span>
        </div>
      </div>
      <div class="cert-grid">
        <div class="cert-card" class:alert={certAnalysis.expired > 0}>
          <div class="cert-icon expired">
            <XCircle class="w-5 h-5" />
          </div>
          <span class="cert-value">{certAnalysis.expired}</span>
          <span class="cert-label">Expired</span>
        </div>
        <div class="cert-card" class:alert={certAnalysis.expiringSoon > 0}>
          <div class="cert-icon warning">
            <AlertTriangle class="w-5 h-5" />
          </div>
          <span class="cert-value">{certAnalysis.expiringSoon}</span>
          <span class="cert-label">&lt;30 Days</span>
        </div>
        <div class="cert-card">
          <div class="cert-icon later">
            <Clock class="w-5 h-5" />
          </div>
          <span class="cert-value">{certAnalysis.expiringLater}</span>
          <span class="cert-label">30-90 Days</span>
        </div>
        <div class="cert-card">
          <div class="cert-icon healthy">
            <CheckCircle class="w-5 h-5" />
          </div>
          <span class="cert-value">{certAnalysis.healthy}</span>
          <span class="cert-label">&gt;90 Days</span>
        </div>
      </div>
    </section>

    <!-- HA Overview -->
    <section class="panel ha-panel" in:fly={{ y: 20, duration: 400, delay: 350, easing: quintOut }}>
      <div class="panel-header">
        <div class="panel-title">
          <Server class="w-4 h-4" />
          <span>HA Overview</span>
        </div>
      </div>
      <div class="ha-content">
        <div class="ha-visual">
          <div class="ha-ring">
            <svg viewBox="0 0 100 100">
              <circle cx="50" cy="50" r="40" fill="none" stroke="rgba(71, 85, 105, 0.2)" stroke-width="8" />
              {#if haAnalysis.total > 0}
                <!-- Active segment -->
                <circle 
                  cx="50" cy="50" r="40" 
                  fill="none" 
                  stroke="#10b981" 
                  stroke-width="8"
                  stroke-dasharray="{(haAnalysis.active / haAnalysis.total) * 251.2} 251.2"
                  transform="rotate(-90 50 50)"
                />
                <!-- Passive segment -->
                <circle 
                  cx="50" cy="50" r="40" 
                  fill="none" 
                  stroke="#94a3b8" 
                  stroke-width="8"
                  stroke-dasharray="{(haAnalysis.passive / haAnalysis.total) * 251.2} 251.2"
                  stroke-dashoffset="-{(haAnalysis.active / haAnalysis.total) * 251.2}"
                  transform="rotate(-90 50 50)"
                />
                <!-- Standalone segment -->
                <circle 
                  cx="50" cy="50" r="40" 
                  fill="none" 
                  stroke="#3b82f6" 
                  stroke-width="8"
                  stroke-dasharray="{(haAnalysis.standalone / haAnalysis.total) * 251.2} 251.2"
                  stroke-dashoffset="-{((haAnalysis.active + haAnalysis.passive) / haAnalysis.total) * 251.2}"
                  transform="rotate(-90 50 50)"
                />
              {/if}
            </svg>
            <div class="ha-center">
              <span class="ha-total">{haAnalysis.total}</span>
              <span class="ha-label">Devices</span>
            </div>
          </div>
        </div>
        <div class="ha-legend">
          <div class="legend-row">
            <span class="legend-dot active"></span>
            <span class="legend-name">Active</span>
            <span class="legend-value">{haAnalysis.active}</span>
          </div>
          <div class="legend-row">
            <span class="legend-dot passive"></span>
            <span class="legend-name">Passive</span>
            <span class="legend-value">{haAnalysis.passive}</span>
          </div>
          <div class="legend-row">
            <span class="legend-dot standalone"></span>
            <span class="legend-name">Standalone</span>
            <span class="legend-value">{haAnalysis.standalone}</span>
          </div>
        </div>
      </div>
    </section>
  </div>
</div>

<style>
  .security-posture {
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
  }

  /* Panel Base */
  .panel {
    background: rgba(15, 17, 23, 0.7);
    backdrop-filter: blur(20px);
    -webkit-backdrop-filter: blur(20px);
    border: 1px solid rgba(71, 85, 105, 0.3);
    border-radius: 1rem;
    overflow: hidden;
  }

  .panel-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 1rem 1.25rem;
    border-bottom: 1px solid rgba(71, 85, 105, 0.2);
  }

  .panel-title {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.8125rem;
    font-weight: 600;
    color: #f1f5f9;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .panel-title :global(svg) {
    color: #64748b;
  }

  /* Score Panel */
  .score-content {
    display: grid;
    grid-template-columns: 1fr 1.5fr;
    gap: 2rem;
    padding: 1.5rem;
  }

  .score-visual {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .score-ring {
    width: 180px;
    height: 180px;
  }

  .score-center {
    position: absolute;
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .grade {
    font-size: 3rem;
    font-weight: 800;
    line-height: 1;
  }

  .score-value {
    font-size: 1.25rem;
    font-weight: 600;
    color: #f1f5f9;
  }

  .score-label {
    font-size: 0.6875rem;
    color: #64748b;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .score-breakdown h4 {
    font-size: 0.8125rem;
    font-weight: 600;
    color: #94a3b8;
    margin: 0 0 1rem 0;
  }

  .factor-list {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .factor {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .factor-label {
    width: 8rem;
    font-size: 0.75rem;
    color: #94a3b8;
  }

  .factor-bar {
    flex: 1;
    height: 0.375rem;
    background: rgba(71, 85, 105, 0.2);
    border-radius: 9999px;
    overflow: hidden;
  }

  .factor-fill {
    height: 100%;
    border-radius: 9999px;
    transition: width 0.5s ease;
  }

  .factor-value {
    font-size: 0.75rem;
    font-weight: 600;
    color: #e2e8f0;
    width: 3rem;
    text-align: right;
  }

  /* Compliance Panel */
  .compliance-badge {
    padding: 0.25rem 0.625rem;
    font-size: 0.625rem;
    font-weight: 600;
    color: #ef4444;
    background: rgba(239, 68, 68, 0.15);
    border: 1px solid rgba(239, 68, 68, 0.3);
    border-radius: 9999px;
  }

  .compliance-badge.success {
    color: #10b981;
    background: rgba(16, 185, 129, 0.15);
    border-color: rgba(16, 185, 129, 0.3);
  }

  .compliance-badge.warning {
    color: #f59e0b;
    background: rgba(245, 158, 11, 0.15);
    border-color: rgba(245, 158, 11, 0.3);
  }

  .compliance-list {
    padding: 1rem 1.25rem;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 0.75rem;
  }

  .compliance-item {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.75rem 1rem;
    background: rgba(239, 68, 68, 0.05);
    border: 1px solid rgba(239, 68, 68, 0.2);
    border-radius: 0.5rem;
  }

  .compliance-item.passed {
    background: rgba(16, 185, 129, 0.05);
    border-color: rgba(16, 185, 129, 0.2);
  }

  .check-icon {
    color: #ef4444;
  }

  .check-icon.success {
    color: #10b981;
  }

  .check-name {
    flex: 1;
    font-size: 0.8125rem;
    color: #e2e8f0;
  }

  .check-count {
    font-size: 0.75rem;
    font-weight: 600;
    color: #94a3b8;
  }

  /* Version Panels */
  .versions-row {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 1.5rem;
  }

  .version-warning {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    font-size: 0.6875rem;
    color: #f59e0b;
  }

  .version-list {
    padding: 1rem 1.25rem;
  }

  .version-item {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.5rem 0;
  }

  .version-code {
    width: 6rem;
    font-family: 'JetBrains Mono', monospace;
    font-size: 0.6875rem;
    color: #06b6d4;
    background: rgba(6, 182, 212, 0.1);
    padding: 0.25rem 0.5rem;
    border-radius: 0.25rem;
  }

  .version-bar {
    flex: 1;
    height: 0.375rem;
    background: rgba(71, 85, 105, 0.2);
    border-radius: 9999px;
    overflow: hidden;
  }

  .version-fill {
    height: 100%;
    background: linear-gradient(90deg, #06b6d4, #22d3ee);
    border-radius: 9999px;
    transition: width 0.5s ease;
  }

  .version-fill.app {
    background: linear-gradient(90deg, #8b5cf6, #a78bfa);
  }

  .version-count {
    font-size: 0.8125rem;
    font-weight: 600;
    color: #f1f5f9;
    width: 2rem;
    text-align: right;
  }

  .no-data {
    padding: 1rem;
    text-align: center;
    font-size: 0.8125rem;
    color: #64748b;
  }

  /* Status Row */
  .status-row {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 1.5rem;
  }

  /* Certificate Panel */
  .cert-grid {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 1rem;
    padding: 1.25rem;
  }

  .cert-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 1rem;
    background: rgba(30, 41, 59, 0.5);
    border-radius: 0.75rem;
    transition: all 0.2s ease;
  }

  .cert-card.alert {
    background: rgba(239, 68, 68, 0.1);
    border: 1px solid rgba(239, 68, 68, 0.3);
  }

  .cert-icon {
    width: 2.5rem;
    height: 2.5rem;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 0.625rem;
    margin-bottom: 0.5rem;
  }

  .cert-icon.expired { background: rgba(239, 68, 68, 0.15); color: #ef4444; }
  .cert-icon.warning { background: rgba(245, 158, 11, 0.15); color: #f59e0b; }
  .cert-icon.later { background: rgba(6, 182, 212, 0.15); color: #06b6d4; }
  .cert-icon.healthy { background: rgba(16, 185, 129, 0.15); color: #10b981; }

  .cert-value {
    font-size: 1.5rem;
    font-weight: 700;
    color: #f1f5f9;
    line-height: 1;
  }

  .cert-label {
    font-size: 0.5625rem;
    color: #64748b;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    margin-top: 0.25rem;
  }

  /* HA Panel */
  .ha-content {
    display: flex;
    align-items: center;
    gap: 2rem;
    padding: 1.25rem;
  }

  .ha-visual {
    flex-shrink: 0;
  }

  .ha-ring {
    position: relative;
    width: 120px;
    height: 120px;
  }

  .ha-ring svg {
    width: 100%;
    height: 100%;
  }

  .ha-center {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
  }

  .ha-total {
    font-size: 1.5rem;
    font-weight: 700;
    color: #f1f5f9;
    line-height: 1;
  }

  .ha-label {
    font-size: 0.5625rem;
    color: #64748b;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .ha-legend {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 0.625rem;
  }

  .legend-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .legend-dot {
    width: 0.625rem;
    height: 0.625rem;
    border-radius: 0.125rem;
  }

  .legend-dot.active { background: #10b981; }
  .legend-dot.passive { background: #94a3b8; }
  .legend-dot.standalone { background: #3b82f6; }

  .legend-name {
    flex: 1;
    font-size: 0.8125rem;
    color: #94a3b8;
  }

  .legend-value {
    font-size: 0.875rem;
    font-weight: 600;
    color: #f1f5f9;
  }

  /* Responsive */
  @media (max-width: 1024px) {
    .score-content {
      grid-template-columns: 1fr;
    }

    .versions-row,
    .status-row {
      grid-template-columns: 1fr;
    }

    .cert-grid {
      grid-template-columns: repeat(2, 1fr);
    }
  }

  @media (max-width: 768px) {
    .compliance-list {
      grid-template-columns: 1fr;
    }
  }
</style>
