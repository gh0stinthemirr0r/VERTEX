<script lang="ts">
  import { onMount } from 'svelte';
  import { api, type GhostPcapSessionInfo, type GhostPcapPacketSummary, type GhostPcapDecodedPacket, type GhostPcapFlow, type GhostPcapEndpoint, type GhostPcapProtocolStats, type GhostPcapIoGraphPoint, type GhostPcapColoringRule } from '$lib/api/ghostsuite';

  // Session state
  let currentSession: GhostPcapSessionInfo | null = null;
  let sessions: GhostPcapSessionInfo[] = [];

  // Packet list state
  let packets: GhostPcapPacketSummary[] = [];
  let totalPackets = 0;
  let filteredPackets = 0;
  let selectedPacket: GhostPcapDecodedPacket | null = null;
  let selectedPacketBytes: number[] = [];
  let filter = '';
  let filterError: string | null = null;
  let page = 0;
  let pageSize = 100;

  // Statistics state
  let flows: GhostPcapFlow[] = [];
  let endpoints: GhostPcapEndpoint[] = [];
  let protocolStats: GhostPcapProtocolStats[] = [];
  let ioGraph: GhostPcapIoGraphPoint[] = [];
  let coloringRules: GhostPcapColoringRule[] = [];

  // UI state
  let activeTab: 'packets' | 'flows' | 'endpoints' | 'protocols' | 'io-graph' = 'packets';
  let loading = false;
  let error: string | null = null;
  let fileInput: HTMLInputElement;

  const tabIcons: Record<string, string> = { packets: '📦', flows: '🔀', endpoints: '🎯', protocols: '📊', 'io-graph': '📈' };

  onMount(async () => { await loadSessions(); });

  async function loadSessions() { try { const r = await api.ghostpcap.listSessions(); sessions = r.sessions; } catch (e) { error = e instanceof Error ? e.message : String(e); } }

  async function openFile() {
    const file = fileInput?.files?.[0]; if (!file) return;
    loading = true; error = null;
    try { currentSession = await api.ghostpcap.openFile(file); await loadPackets(); await loadStatistics(); fileInput.value = ''; }
    catch (e) { error = e instanceof Error ? e.message : String(e); } finally { loading = false; }
  }

  async function selectSession(session: GhostPcapSessionInfo) {
    loading = true; error = null;
    try { currentSession = await api.ghostpcap.getSession(session.session_id); await loadPackets(); await loadStatistics(); }
    catch (e) { error = e instanceof Error ? e.message : String(e); } finally { loading = false; }
  }

  async function closeSession() {
    if (!currentSession) return;
    try { await api.ghostpcap.closeSession(currentSession.session_id); currentSession = null; packets = []; selectedPacket = null; await loadSessions(); }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
  }

  async function loadPackets() {
    if (!currentSession) return;
    try { const r = await api.ghostpcap.getPackets(currentSession.session_id, { offset: page * pageSize, limit: pageSize, filter: filter || undefined }); packets = r.packets; totalPackets = r.total; filteredPackets = r.filtered; filterError = null; }
    catch (e) { if (e instanceof Error && e.message.includes('filter')) filterError = e.message; else error = e instanceof Error ? e.message : String(e); }
  }

  async function loadStatistics() {
    if (!currentSession) return;
    try { [flows, endpoints, protocolStats, ioGraph, coloringRules] = await Promise.all([api.ghostpcap.getFlows(currentSession.session_id), api.ghostpcap.getEndpoints(currentSession.session_id), api.ghostpcap.getProtocolStats(currentSession.session_id), api.ghostpcap.getIoGraph(currentSession.session_id), api.ghostpcap.getColoringRules(currentSession.session_id)]); }
    catch (e) { console.error('Failed to load statistics:', e); }
  }

  async function selectPacketRow(packet: GhostPcapPacketSummary) {
    if (!currentSession) return;
    try { selectedPacket = await api.ghostpcap.getPacket(currentSession.session_id, packet.id); selectedPacketBytes = await api.ghostpcap.getPacketBytes(currentSession.session_id, packet.id); }
    catch (e) { error = e instanceof Error ? e.message : String(e); }
  }

  async function applyFilter() { page = 0; await loadPackets(); }
  function clearFilter() { filter = ''; page = 0; loadPackets(); }
  function nextPage() { if ((page + 1) * pageSize < filteredPackets) { page++; loadPackets(); } }
  function prevPage() { if (page > 0) { page--; loadPackets(); } }

  function formatBytes(bytes: number): string { if (bytes < 1024) return `${bytes} B`; if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`; return `${(bytes / (1024 * 1024)).toFixed(1)} MB`; }

  function getProtocolColor(protocol: string): string {
    const colors: Record<string, string> = { tcp: '#00ff88', udp: '#00aaff', icmp: '#ff00ff', arp: '#ffaa00', dns: '#aa66ff', http: '#00ffaa', https: '#66ffaa', tls: '#ff6600', ssl: '#ff6600', ipv4: '#888888', ipv6: '#888888', ethernet: '#666666' };
    return colors[protocol.toLowerCase()] || '#888888';
  }

  function formatHexDump(bytes: number[]): string {
    const lines: string[] = [];
    for (let i = 0; i < bytes.length; i += 16) {
      const hex = bytes.slice(i, i + 16).map(b => b.toString(16).padStart(2, '0')).join(' ');
      const ascii = bytes.slice(i, i + 16).map(b => (b >= 32 && b < 127) ? String.fromCharCode(b) : '.').join('');
      lines.push(`${i.toString(16).padStart(8, '0')}  ${hex.padEnd(48)}  ${ascii}`);
    }
    return lines.join('\n');
  }

  function getFieldDisplayValue(field: { value: any }): string {
    const v = field.value; if (!v) return '-';
    switch (v.type) {
      case 'Uint8': case 'Uint16': case 'Uint32': case 'Uint64': case 'Int32': return v.value.toString();
      case 'Bool': return v.value ? 'true' : 'false';
      case 'String': case 'Ipv4': case 'Ipv6': return v.value;
      case 'MacAddress': return v.value.map((b: number) => b.toString(16).padStart(2, '0')).join(':');
      case 'Bytes': return v.value.map((b: number) => b.toString(16).padStart(2, '0')).join(' ');
      case 'Flags': return `${v.value.value} (${v.value.names.join(', ')})`;
      default: return JSON.stringify(v.value);
    }
  }
</script>

<svelte:head><title>GhostPCAP | GHOSTSHELL</title></svelte:head>

<div class="page">
  <!-- Cyber Background -->
  <div class="cyber-bg">
    <div class="grid-lines"></div>
    <div class="hex-rain">
      {#each Array(20) as _, i}
        <div class="hex-drop" style="--drop-index: {i}">{['0x', 'FF', 'AC', 'DE', '00', '7F', 'CA', 'FE'][i % 8]}</div>
      {/each}
    </div>
    <div class="data-streams">
      {#each Array(5) as _, i}
        <div class="stream" style="--stream-index: {i}"></div>
      {/each}
    </div>
  </div>

  <!-- Header -->
  <header class="page-header">
    <div class="header-glow"></div>
    <div class="header-content">
      <a href="/ghostsuite" class="back-link"><span class="back-arrow">←</span><span class="back-text">BACK</span></a>
      <div class="title-group">
        <div class="pcap-icon">
          <svg viewBox="0 0 100 100" xmlns="http://www.w3.org/2000/svg">
            <defs>
              <linearGradient id="pcapGrad" x1="0%" y1="0%" x2="100%" y2="100%">
                <stop offset="0%" style="stop-color:#00ffff"><animate attributeName="stop-color" values="#00ffff;#00ff88;#00ffff" dur="3s" repeatCount="indefinite"/></stop>
                <stop offset="100%" style="stop-color:#00ff88"><animate attributeName="stop-color" values="#00ff88;#00ffff;#00ff88" dur="3s" repeatCount="indefinite"/></stop>
              </linearGradient>
            </defs>
            <rect x="15" y="20" width="70" height="60" rx="5" fill="none" stroke="url(#pcapGrad)" stroke-width="3"/>
            <line x1="25" y1="35" x2="75" y2="35" stroke="url(#pcapGrad)" stroke-width="2" opacity="0.6"/>
            <line x1="25" y1="50" x2="75" y2="50" stroke="url(#pcapGrad)" stroke-width="2" opacity="0.4"/>
            <line x1="25" y1="65" x2="75" y2="65" stroke="url(#pcapGrad)" stroke-width="2" opacity="0.2"/>
            <circle cx="30" cy="35" r="3" fill="url(#pcapGrad)"><animate attributeName="opacity" values="1;0.3;1" dur="1s" repeatCount="indefinite"/></circle>
            <circle cx="30" cy="50" r="3" fill="url(#pcapGrad)"><animate attributeName="opacity" values="0.3;1;0.3" dur="1s" repeatCount="indefinite"/></circle>
            <circle cx="30" cy="65" r="3" fill="url(#pcapGrad)"><animate attributeName="opacity" values="1;0.3;1" dur="1s" repeatCount="indefinite" begin="0.5s"/></circle>
          </svg>
        </div>
        <div class="title-text">
          <h1 class="page-title">GHOST PCAP</h1>
          <span class="page-subtitle">DEEP PACKET INSPECTION & ANALYSIS</span>
        </div>
      </div>
      <div class="file-controls">
        <input type="file" accept=".pcap,.pcapng,.cap" bind:this={fileInput} on:change={openFile} class="file-input" id="pcap-file" />
        <label for="pcap-file" class="upload-btn">📂 OPEN PCAP</label>
        {#if currentSession}
          <div class="session-badge">
            <span class="session-file">{currentSession.filename}</span>
            <span class="session-count">{currentSession.packet_count} pkts</span>
          </div>
          <button class="close-btn" on:click={closeSession}>✕ CLOSE</button>
        {/if}
      </div>
    </div>
    <div class="header-border"></div>
  </header>

  <!-- Error -->
  {#if error}
    <div class="error-banner">
      <div class="error-pulse"></div>
      <span class="error-icon">⚠️</span>
      <span class="error-text">{error}</span>
      <button class="error-close" on:click={() => error = null}>✕</button>
    </div>
  {/if}

  <!-- Loading -->
  {#if loading}
    <div class="loading-overlay">
      <div class="spinner"></div>
      <span>ANALYZING PACKETS...</span>
    </div>
  {/if}

  <div class="content">
    {#if !currentSession}
      <!-- Welcome Panel -->
      <div class="welcome-panel">
        <div class="welcome-icon">📦</div>
        <h2>WELCOME TO GHOSTPCAP</h2>
        <p>Upload a PCAP or PCAPNG file to begin deep packet analysis</p>

        {#if sessions.length > 0}
          <div class="sessions-section">
            <h3>RECENT SESSIONS</h3>
            <div class="sessions-list">
              {#each sessions as session, i}
                <button class="session-card" style="--card-index: {i}" on:click={() => selectSession(session)}>
                  <span class="session-name">{session.filename}</span>
                  <span class="session-meta">{session.packet_count} packets | {formatBytes(session.file_size)}</span>
                </button>
              {/each}
            </div>
          </div>
        {/if}
      </div>

    {:else}
      <!-- Analysis View -->
      <div class="analysis-view">
        <!-- Filter Bar -->
        <div class="filter-bar">
          <div class="filter-input-wrapper">
            <span class="filter-icon">🔍</span>
            <input type="text" class="filter-input" class:error={filterError} bind:value={filter} placeholder="Display filter (e.g., tcp.port == 80)" on:keydown={(e) => e.key === 'Enter' && applyFilter()} />
          </div>
          <button class="filter-btn apply" on:click={applyFilter}>APPLY</button>
          <button class="filter-btn clear" on:click={clearFilter}>CLEAR</button>
          {#if filterError}<span class="filter-error">{filterError}</span>{/if}
        </div>

        <!-- Tabs -->
        <nav class="tabs">
          {#each ['packets', 'flows', 'endpoints', 'protocols', 'io-graph'] as tab}
            <button class="tab" class:active={activeTab === tab} on:click={() => activeTab = tab}>
              <span class="tab-icon">{tabIcons[tab]}</span>
              <span class="tab-text">{tab === 'io-graph' ? 'I/O GRAPH' : tab.toUpperCase()}</span>
              {#if tab === 'packets'}<span class="tab-count">({filteredPackets})</span>{/if}
              {#if tab === 'flows'}<span class="tab-count">({flows.length})</span>{/if}
              {#if tab === 'endpoints'}<span class="tab-count">({endpoints.length})</span>{/if}
              <div class="tab-glow"></div>
            </button>
          {/each}
        </nav>

        <!-- Tab Content -->
        {#if activeTab === 'packets'}
          <div class="packets-view">
            <div class="packet-list">
              <table class="cyber-table">
                <thead><tr><th class="col-id">NO.</th><th class="col-src">SOURCE</th><th class="col-dst">DESTINATION</th><th class="col-proto">PROTOCOL</th><th class="col-len">LENGTH</th><th class="col-info">INFO</th></tr></thead>
                <tbody>
                  {#each packets as packet, i}
                    <tr class="packet-row" class:selected={selectedPacket?.id === packet.id} style="--row-index: {i}; background-color: {packet.color || 'transparent'}" on:click={() => selectPacketRow(packet)}>
                      <td class="col-id">{packet.id}</td>
                      <td class="col-src">{packet.src_addr || '-'}{packet.src_port ? `:${packet.src_port}` : ''}</td>
                      <td class="col-dst">{packet.dst_addr || '-'}{packet.dst_port ? `:${packet.dst_port}` : ''}</td>
                      <td class="col-proto"><span class="proto-badge" style="--proto-color: {getProtocolColor(packet.protocol)}">{packet.protocol.toUpperCase()}</span></td>
                      <td class="col-len">{packet.length}</td>
                      <td class="col-info">{packet.info}</td>
                    </tr>
                  {/each}
                </tbody>
              </table>
              <div class="pagination">
                <button class="page-btn" on:click={prevPage} disabled={page === 0}>◀ PREV</button>
                <span class="page-info">PAGE {page + 1} / {Math.ceil(filteredPackets / pageSize) || 1}</span>
                <button class="page-btn" on:click={nextPage} disabled={(page + 1) * pageSize >= filteredPackets}>NEXT ▶</button>
              </div>
            </div>

            {#if selectedPacket}
              <div class="packet-details">
                <div class="details-panel">
                  <div class="panel-header"><span class="panel-icon">📦</span><h3>PACKET #{selectedPacket.id}</h3></div>
                  <p class="packet-meta">Time: {selectedPacket.timestamp} | Length: {selectedPacket.raw_length} bytes</p>
                  <div class="layers">
                    {#each selectedPacket.layers as layer, i}
                      <details class="layer" open style="--layer-index: {i}">
                        <summary><span class="layer-name" style="color: {getProtocolColor(layer.protocol)}">{layer.protocol.toUpperCase()}</span></summary>
                        <div class="layer-fields">
                          {#each layer.fields as field}
                            <div class="field"><span class="field-name">{field.display_name}</span><span class="field-value">{getFieldDisplayValue(field)}</span></div>
                          {/each}
                        </div>
                      </details>
                    {/each}
                  </div>
                </div>
                <div class="hex-panel">
                  <div class="panel-header"><span class="panel-icon">🔢</span><h3>HEX DUMP</h3></div>
                  <pre class="hex-dump">{formatHexDump(selectedPacketBytes)}</pre>
                </div>
              </div>
            {/if}
          </div>

        {:else if activeTab === 'flows'}
          <div class="data-view">
            <table class="cyber-table">
              <thead><tr><th>ADDRESS A</th><th>PORT A</th><th>ADDRESS B</th><th>PORT B</th><th>PROTOCOL</th><th>PKTS A→B</th><th>PKTS B→A</th><th>BYTES A→B</th><th>BYTES B→A</th></tr></thead>
              <tbody>
                {#each flows as flow, i}
                  <tr style="--row-index: {i}">
                    <td class="addr">{flow.key.src_ip}</td>
                    <td class="port">{flow.key.src_port}</td>
                    <td class="addr">{flow.key.dst_ip}</td>
                    <td class="port">{flow.key.dst_port}</td>
                    <td><span class="proto-badge" style="--proto-color: {flow.key.protocol === 6 ? '#00ff88' : '#00aaff'}">{flow.key.protocol === 6 ? 'TCP' : flow.key.protocol === 17 ? 'UDP' : flow.key.protocol}</span></td>
                    <td class="count">{flow.packets_a_to_b}</td>
                    <td class="count">{flow.packets_b_to_a}</td>
                    <td class="bytes">{formatBytes(flow.bytes_a_to_b)}</td>
                    <td class="bytes">{formatBytes(flow.bytes_b_to_a)}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>

        {:else if activeTab === 'endpoints'}
          <div class="data-view">
            <table class="cyber-table">
              <thead><tr><th>ADDRESS</th><th>PKTS SENT</th><th>PKTS RECV</th><th>BYTES SENT</th><th>BYTES RECV</th><th>FIRST SEEN</th><th>LAST SEEN</th></tr></thead>
              <tbody>
                {#each endpoints as endpoint, i}
                  <tr style="--row-index: {i}">
                    <td class="addr">{endpoint.address}</td>
                    <td class="count sent">{endpoint.packets_sent}</td>
                    <td class="count recv">{endpoint.packets_received}</td>
                    <td class="bytes">{formatBytes(endpoint.bytes_sent)}</td>
                    <td class="bytes">{formatBytes(endpoint.bytes_received)}</td>
                    <td class="time">{new Date(endpoint.first_seen).toLocaleTimeString()}</td>
                    <td class="time">{new Date(endpoint.last_seen).toLocaleTimeString()}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>

        {:else if activeTab === 'protocols'}
          <div class="data-view">
            <table class="cyber-table">
              <thead><tr><th>PROTOCOL</th><th>PACKETS</th><th>BYTES</th><th>PERCENTAGE</th></tr></thead>
              <tbody>
                {#each protocolStats as stat, i}
                  <tr style="--row-index: {i}">
                    <td><span class="proto-badge" style="--proto-color: {getProtocolColor(stat.protocol)}">{stat.protocol}</span></td>
                    <td class="count">{stat.packets}</td>
                    <td class="bytes">{formatBytes(stat.bytes)}</td>
                    <td><div class="percentage-bar"><div class="bar-fill" style="width: {stat.percentage}%"></div><span class="bar-text">{stat.percentage.toFixed(1)}%</span></div></td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>

        {:else if activeTab === 'io-graph'}
          <div class="data-view">
            <table class="cyber-table">
              <thead><tr><th>TIME</th><th>PACKETS/S</th><th>BYTES/S</th></tr></thead>
              <tbody>
                {#each ioGraph.slice(0, 50) as point, i}
                  <tr style="--row-index: {i}">
                    <td class="time">{point.timestamp.toFixed(2)}s</td>
                    <td class="count">{point.packets}</td>
                    <td class="bytes">{formatBytes(point.bytes)}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/if}
      </div>
    {/if}
  </div>
</div>

<style>
  /* Base */
  .page { min-height: 100vh; display: flex; flex-direction: column; position: relative; font-family: 'Orbitron', 'Rajdhani', 'Share Tech Mono', monospace; background: #030308; color: #e0e0e0; }

  /* Cyber Background */
  .cyber-bg { position: fixed; inset: 0; pointer-events: none; z-index: 0; overflow: hidden; }
  .grid-lines { position: absolute; inset: 0; background: linear-gradient(90deg, transparent 98%, rgba(0, 255, 255, 0.02) 100%), linear-gradient(0deg, transparent 98%, rgba(0, 255, 136, 0.02) 100%); background-size: 40px 40px; }
  .hex-rain { position: absolute; inset: 0; }
  .hex-drop { position: absolute; left: calc(var(--drop-index) * 5% + 2%); font-family: 'Share Tech Mono', monospace; font-size: 0.7rem; color: rgba(0, 255, 136, 0.4); animation: hexFall 8s linear infinite; animation-delay: calc(var(--drop-index) * 0.3s); }
  @keyframes hexFall { 0% { top: -20px; opacity: 0; } 10% { opacity: 0.6; } 90% { opacity: 0.6; } 100% { top: 100%; opacity: 0; } }
  .data-streams { position: absolute; inset: 0; }
  .stream { position: absolute; left: calc(var(--stream-index) * 20% + 10%); top: 0; width: 1px; height: 100%; background: linear-gradient(180deg, transparent, rgba(0, 255, 255, 0.2), transparent); animation: streamPulse 3s ease-in-out infinite; animation-delay: calc(var(--stream-index) * 0.5s); }
  @keyframes streamPulse { 0%, 100% { opacity: 0.2; } 50% { opacity: 0.6; } }

  /* Header */
  .page-header { position: sticky; top: 0; z-index: 100; background: rgba(10, 10, 20, 0.95); backdrop-filter: blur(10px); }
  .header-glow { position: absolute; top: 0; left: 0; right: 0; height: 2px; background: linear-gradient(90deg, transparent, #00ff88, #00ffff, #00ff88, transparent); box-shadow: 0 0 20px #00ff88; }
  .header-content { display: flex; align-items: center; gap: 1.5rem; padding: 0.75rem 1.5rem; }
  .header-border { position: absolute; bottom: 0; left: 0; right: 0; height: 1px; background: linear-gradient(90deg, transparent, rgba(0, 255, 136, 0.3), transparent); }
  .back-link { display: flex; align-items: center; gap: 0.5rem; padding: 0.4rem 0.8rem; background: rgba(0, 255, 136, 0.05); border: 1px solid rgba(0, 255, 136, 0.2); border-radius: 6px; color: #00ff88; text-decoration: none; font-size: 0.7rem; letter-spacing: 1px; transition: all 0.3s ease; }
  .back-link:hover { background: rgba(0, 255, 136, 0.15); border-color: #00ff88; box-shadow: 0 0 15px rgba(0, 255, 136, 0.3); }
  .title-group { display: flex; align-items: center; gap: 0.75rem; }
  .pcap-icon { width: 40px; height: 40px; }
  .pcap-icon svg { width: 100%; height: 100%; filter: drop-shadow(0 0 8px rgba(0, 255, 136, 0.6)); }
  .page-title { font-size: 1.25rem; font-weight: 900; letter-spacing: 3px; margin: 0; background: linear-gradient(135deg, #00ff88, #00ffff); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
  .page-subtitle { font-size: 0.5rem; letter-spacing: 2px; color: #555; display: block; }

  .file-controls { display: flex; align-items: center; gap: 1rem; margin-left: auto; }
  .file-input { display: none; }
  .upload-btn { padding: 0.5rem 1rem; background: linear-gradient(135deg, rgba(0, 255, 136, 0.2), rgba(0, 255, 255, 0.2)); border: 1px solid #00ff88; border-radius: 6px; color: #00ff88; font-family: inherit; font-size: 0.7rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; }
  .upload-btn:hover { background: linear-gradient(135deg, rgba(0, 255, 136, 0.3), rgba(0, 255, 255, 0.3)); box-shadow: 0 0 20px rgba(0, 255, 136, 0.4); }
  .session-badge { display: flex; flex-direction: column; padding: 0.3rem 0.75rem; background: rgba(0, 255, 255, 0.1); border: 1px solid rgba(0, 255, 255, 0.3); border-radius: 6px; }
  .session-file { font-size: 0.75rem; color: #00ffff; font-weight: 500; }
  .session-count { font-size: 0.6rem; color: #666; }
  .close-btn { padding: 0.4rem 0.8rem; background: rgba(255, 68, 102, 0.1); border: 1px solid rgba(255, 68, 102, 0.3); border-radius: 6px; color: #ff4466; font-family: inherit; font-size: 0.65rem; cursor: pointer; transition: all 0.2s ease; }
  .close-btn:hover { background: rgba(255, 68, 102, 0.2); box-shadow: 0 0 10px rgba(255, 68, 102, 0.3); }

  /* Error */
  .error-banner { position: relative; display: flex; align-items: center; gap: 0.75rem; padding: 0.6rem 1.5rem; margin: 0.5rem 1.5rem; background: rgba(255, 50, 50, 0.1); border: 1px solid rgba(255, 50, 50, 0.3); border-radius: 8px; }
  .error-pulse { position: absolute; left: 0; top: 0; bottom: 0; width: 3px; background: #ff3232; border-radius: 8px 0 0 8px; animation: errorPulse 1s ease-in-out infinite; }
  @keyframes errorPulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.5; } }
  .error-text { flex: 1; color: #ff6b6b; font-size: 0.8rem; }
  .error-close { background: transparent; border: none; color: #ff6b6b; font-size: 1rem; cursor: pointer; }

  /* Loading */
  .loading-overlay { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.8); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 1rem; z-index: 200; }
  .spinner { width: 50px; height: 50px; border: 3px solid rgba(0, 255, 136, 0.2); border-top-color: #00ff88; border-radius: 50%; animation: spin 1s linear infinite; }
  @keyframes spin { to { transform: rotate(360deg); } }

  /* Content */
  .content { flex: 1; display: flex; flex-direction: column; position: relative; z-index: 10; }

  /* Welcome Panel */
  .welcome-panel { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 2rem; text-align: center; }
  .welcome-icon { font-size: 4rem; margin-bottom: 1rem; filter: drop-shadow(0 0 20px rgba(0, 255, 136, 0.5)); }
  .welcome-panel h2 { font-size: 1.5rem; letter-spacing: 3px; color: #00ff88; margin: 0 0 0.5rem; }
  .welcome-panel p { color: #666; margin: 0; }
  .sessions-section { margin-top: 2rem; width: 100%; max-width: 500px; }
  .sessions-section h3 { font-size: 0.7rem; letter-spacing: 2px; color: #666; margin-bottom: 0.75rem; text-align: left; }
  .sessions-list { display: flex; flex-direction: column; gap: 0.5rem; }
  .session-card { display: flex; flex-direction: column; padding: 0.75rem 1rem; background: rgba(0, 255, 136, 0.05); border: 1px solid rgba(0, 255, 136, 0.2); border-radius: 8px; cursor: pointer; text-align: left; transition: all 0.3s ease; animation: cardFade 0.3s ease-out forwards; animation-delay: calc(var(--card-index) * 0.05s); opacity: 0; }
  @keyframes cardFade { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }
  .session-card:hover { background: rgba(0, 255, 136, 0.1); border-color: rgba(0, 255, 136, 0.4); box-shadow: 0 0 15px rgba(0, 255, 136, 0.2); }
  .session-name { font-weight: 500; color: #fff; }
  .session-meta { font-size: 0.7rem; color: #555; margin-top: 0.25rem; }

  /* Analysis View */
  .analysis-view { flex: 1; display: flex; flex-direction: column; overflow: hidden; }

  /* Filter Bar */
  .filter-bar { display: flex; gap: 0.5rem; padding: 0.5rem 1rem; background: rgba(0, 0, 0, 0.4); align-items: center; }
  .filter-input-wrapper { flex: 1; position: relative; }
  .filter-icon { position: absolute; left: 0.75rem; top: 50%; transform: translateY(-50%); font-size: 0.9rem; }
  .filter-input { width: 100%; padding: 0.5rem 0.75rem 0.5rem 2.25rem; background: rgba(0, 0, 0, 0.5); border: 2px solid rgba(0, 255, 136, 0.2); border-radius: 6px; color: #e0e0e0; font-family: 'Share Tech Mono', monospace; font-size: 0.85rem; outline: none; transition: all 0.3s ease; }
  .filter-input:focus { border-color: #00ff88; box-shadow: 0 0 15px rgba(0, 255, 136, 0.2); }
  .filter-input.error { border-color: rgba(255, 68, 68, 0.5); }
  .filter-btn { padding: 0.5rem 1rem; border-radius: 6px; font-family: inherit; font-size: 0.7rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; transition: all 0.2s ease; }
  .filter-btn.apply { background: rgba(0, 255, 136, 0.15); border: 1px solid #00ff88; color: #00ff88; }
  .filter-btn.apply:hover { background: rgba(0, 255, 136, 0.25); }
  .filter-btn.clear { background: transparent; border: 1px solid rgba(255, 255, 255, 0.2); color: #888; }
  .filter-btn.clear:hover { border-color: rgba(255, 255, 255, 0.4); color: #fff; }
  .filter-error { color: #ff4466; font-size: 0.7rem; }

  /* Tabs */
  .tabs { display: flex; gap: 0; padding: 0 1rem; background: rgba(0, 0, 0, 0.3); border-bottom: 1px solid rgba(0, 255, 136, 0.1); }
  .tab { position: relative; display: flex; align-items: center; gap: 0.4rem; padding: 0.6rem 1rem; background: transparent; border: none; color: #555; font-family: inherit; font-size: 0.65rem; font-weight: 600; letter-spacing: 1px; cursor: pointer; transition: all 0.3s ease; }
  .tab:hover { color: #888; }
  .tab.active { color: #00ff88; text-shadow: 0 0 10px #00ff88; }
  .tab-icon { font-size: 0.85rem; }
  .tab-count { color: #666; font-size: 0.6rem; }
  .tab-glow { position: absolute; bottom: -1px; left: 0; right: 0; height: 2px; background: #00ff88; box-shadow: 0 0 10px #00ff88; opacity: 0; transition: opacity 0.3s ease; }
  .tab.active .tab-glow { opacity: 1; }

  /* Packets View */
  .packets-view { flex: 1; display: grid; grid-template-rows: 1fr 280px; overflow: hidden; }
  .packet-list { overflow: auto; background: rgba(0, 0, 0, 0.2); }

  /* Cyber Table */
  .cyber-table { width: 100%; border-collapse: collapse; font-size: 0.75rem; }
  .cyber-table th { position: sticky; top: 0; background: rgba(0, 0, 0, 0.9); padding: 0.6rem 0.75rem; text-align: left; font-size: 0.6rem; font-weight: 700; letter-spacing: 2px; color: #00ff88; border-bottom: 1px solid rgba(0, 255, 136, 0.2); }
  .cyber-table td { padding: 0.4rem 0.75rem; border-bottom: 1px solid rgba(255, 255, 255, 0.03); font-family: 'Share Tech Mono', monospace; }
  .cyber-table tbody tr { transition: background 0.1s ease; animation: rowFade 0.2s ease-out forwards; animation-delay: calc(var(--row-index) * 0.01s); opacity: 0; }
  @keyframes rowFade { from { opacity: 0; } to { opacity: 1; } }
  .cyber-table tbody tr:hover { background: rgba(0, 255, 136, 0.08) !important; }
  .packet-row.selected { background: rgba(0, 255, 136, 0.15) !important; outline: 1px solid rgba(0, 255, 136, 0.4); }
  .col-id { width: 50px; color: #666; }
  .col-src, .col-dst { width: 160px; color: #00ffff; }
  .col-proto { width: 80px; }
  .col-len { width: 60px; text-align: right; color: #888; }
  .col-info { color: #888; }

  .proto-badge { display: inline-flex; padding: 0.15rem 0.5rem; background: rgba(0, 0, 0, 0.3); border: 1px solid var(--proto-color); border-radius: 4px; font-size: 0.6rem; font-weight: 700; color: var(--proto-color); letter-spacing: 1px; }

  .pagination { display: flex; justify-content: center; align-items: center; gap: 1.5rem; padding: 0.5rem; background: rgba(0, 0, 0, 0.4); border-top: 1px solid rgba(0, 255, 136, 0.1); }
  .page-btn { padding: 0.3rem 0.75rem; background: rgba(0, 255, 136, 0.1); border: 1px solid rgba(0, 255, 136, 0.3); border-radius: 4px; color: #00ff88; font-family: inherit; font-size: 0.65rem; cursor: pointer; transition: all 0.2s ease; }
  .page-btn:hover:not(:disabled) { background: rgba(0, 255, 136, 0.2); }
  .page-btn:disabled { opacity: 0.4; cursor: not-allowed; }
  .page-info { font-size: 0.7rem; color: #666; letter-spacing: 1px; }

  /* Packet Details */
  .packet-details { display: grid; grid-template-columns: 1fr 1fr; overflow: hidden; border-top: 1px solid rgba(0, 255, 136, 0.2); background: rgba(0, 0, 0, 0.4); }
  .details-panel, .hex-panel { padding: 0.75rem; overflow: auto; }
  .hex-panel { border-left: 1px solid rgba(0, 255, 136, 0.1); }
  .panel-header { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.5rem; }
  .panel-header h3 { font-size: 0.75rem; letter-spacing: 2px; color: #00ff88; margin: 0; }
  .panel-icon { font-size: 0.9rem; }
  .packet-meta { font-size: 0.7rem; color: #555; margin-bottom: 0.75rem; }

  .layers { display: flex; flex-direction: column; gap: 0.4rem; }
  .layer { background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(0, 255, 136, 0.1); border-radius: 6px; overflow: hidden; animation: cardFade 0.2s ease-out forwards; animation-delay: calc(var(--layer-index) * 0.05s); opacity: 0; }
  .layer summary { padding: 0.4rem 0.6rem; cursor: pointer; background: rgba(0, 0, 0, 0.2); font-size: 0.75rem; }
  .layer-name { font-weight: 600; }
  .layer-fields { padding: 0.4rem 0.6rem; font-size: 0.7rem; }
  .field { display: flex; gap: 0.75rem; padding: 0.2rem 0; border-bottom: 1px solid rgba(255, 255, 255, 0.03); }
  .field-name { color: #666; min-width: 100px; }
  .field-value { color: #00ffff; font-family: 'Share Tech Mono', monospace; }

  .hex-dump { font-family: 'Share Tech Mono', monospace; font-size: 0.65rem; color: #00ff88; line-height: 1.6; white-space: pre; margin: 0; }

  /* Data View */
  .data-view { flex: 1; overflow: auto; padding: 0; }
  .addr { color: #00ffff; }
  .port { color: #ff00ff; font-weight: 500; }
  .count { color: #00ff88; }
  .count.sent { color: #ffaa00; }
  .count.recv { color: #00aaff; }
  .bytes { color: #888; }
  .time { color: #666; font-size: 0.7rem; }

  .percentage-bar { display: flex; align-items: center; gap: 0.5rem; }
  .bar-fill { height: 6px; background: linear-gradient(90deg, #00ff88, #00ffaa); border-radius: 3px; min-width: 4px; transition: width 0.3s ease; }
  .bar-text { font-size: 0.7rem; color: #888; min-width: 45px; }

  /* Responsive */
  @media (max-width: 900px) { .packet-details { grid-template-columns: 1fr; grid-template-rows: 1fr 1fr; } .hex-panel { border-left: none; border-top: 1px solid rgba(0, 255, 136, 0.1); } }
  @media (max-width: 768px) {
    .header-content { flex-wrap: wrap; gap: 0.75rem; }
    .file-controls { width: 100%; justify-content: flex-end; }
    .tabs { overflow-x: auto; }
    .tab { padding: 0.5rem 0.75rem; }
    .tab-text { display: none; }
    .packets-view { grid-template-rows: 1fr 200px; }
  }
</style>
