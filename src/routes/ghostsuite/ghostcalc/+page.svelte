<script lang="ts">
	import { api, type SubnetInfo } from '$lib/api/ghostsuite';
	import { onMount } from 'svelte';

	let ipAddress = '192.168.1.0';
	let cidr = 24;
	let result: SubnetInfo | null = null;
	let error: string | null = null;
	let isCalculating = false;

	async function calculateSubnet() {
		if (isCalculating) return;

		isCalculating = true;
		error = null;

		try {
			result = await api.ghostcalc.calculateSubnet(ipAddress, cidr);
		} catch (e) {
			error = e instanceof Error ? e.message : 'Calculation failed';
			result = null;
		} finally {
			isCalculating = false;
		}
	}

	// Calculate on input change (debounced)
	let timeout: number;
	function handleInputChange() {
		clearTimeout(timeout);
		timeout = setTimeout(calculateSubnet, 300);
	}

	// Calculate on mount
	onMount(() => {
		calculateSubnet();
	});

	// Format binary with groups
	function formatBinary(binary: string): string[] {
		return binary.split('.');
	}
</script>

<div class="page">
	<!-- Cyber Background -->
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="binary-rain">
			{#each Array(15) as _, i}
				<div class="binary-column" style="--col-index: {i}">
					{#each Array(20) as _, j}
						<span class="binary-char" style="--char-index: {j}">{Math.random() > 0.5 ? '1' : '0'}</span>
					{/each}
				</div>
			{/each}
		</div>
	</div>

	<!-- Header -->
	<header class="page-header">
		<div class="header-glow"></div>
		<div class="header-content">
			<a href="/ghostsuite" class="back-link">
				<span class="back-arrow">←</span>
				<span class="back-text">BACK</span>
			</a>
			<div class="title-group">
				<div class="ghost-icon">
					<svg viewBox="0 0 200 240" xmlns="http://www.w3.org/2000/svg">
						<defs>
							<linearGradient id="calcGhost" x1="0%" y1="0%" x2="100%" y2="100%">
								<stop offset="0%" style="stop-color:#00ffff">
									<animate attributeName="stop-color" values="#00ffff;#ff00ff;#00ffff" dur="3s" repeatCount="indefinite"/>
								</stop>
								<stop offset="100%" style="stop-color:#ff00ff">
									<animate attributeName="stop-color" values="#ff00ff;#00ffff;#ff00ff" dur="3s" repeatCount="indefinite"/>
								</stop>
							</linearGradient>
						</defs>
						<path d="M100 20 C140 20 170 50 170 90 L170 160 C170 165 172 175 160 175 C148 175 150 160 140 160 C130 160 132 175 120 175 C108 175 110 160 100 160 C90 160 92 175 80 175 C68 175 70 160 60 160 C50 160 52 175 40 175 C28 175 30 165 30 160 L30 90 C30 50 60 20 100 20 Z" fill="url(#calcGhost)"/>
						<ellipse cx="75" cy="85" rx="12" ry="15" fill="#0a0a0f"/>
						<ellipse cx="125" cy="85" rx="12" ry="15" fill="#0a0a0f"/>
						<ellipse cx="72" cy="82" rx="5" ry="6" fill="#00ffff">
							<animate attributeName="fill" values="#00ffff;#ff00ff;#00ffff" dur="2s" repeatCount="indefinite"/>
						</ellipse>
						<ellipse cx="122" cy="82" rx="5" ry="6" fill="#ff00ff">
							<animate attributeName="fill" values="#ff00ff;#00ffff;#ff00ff" dur="2s" repeatCount="indefinite"/>
						</ellipse>
					</svg>
				</div>
				<div class="title-text">
					<h1 class="page-title">GHOST CALC</h1>
					<span class="page-subtitle">NETWORK CALCULATOR & TOOLS</span>
				</div>
			</div>
		</div>
		<div class="header-border"></div>
	</header>

	<!-- Main Content -->
	<div class="content">
		<!-- Calculator Section -->
		<section class="calculator">
			<div class="calc-glow"></div>
			<div class="calc-border"></div>
			
			<div class="calc-header">
				<span class="calc-icon">🔢</span>
				<h2 class="calc-title">SUBNET CALCULATOR</h2>
				<div class="calc-status">
					<span class="status-dot" class:active={isCalculating}></span>
					<span class="status-text">{isCalculating ? 'PROCESSING' : 'READY'}</span>
				</div>
			</div>

			<!-- Input Section -->
			<div class="input-section">
				<div class="input-row">
					<div class="input-group">
						<label class="input-label">IP ADDRESS</label>
						<div class="ip-input-wrapper">
							<input
								type="text"
								class="cyber-input ip-input"
								bind:value={ipAddress}
								on:input={handleInputChange}
								placeholder="192.168.1.0"
							/>
							<div class="input-glow"></div>
						</div>
					</div>
					<div class="input-group cidr-group">
						<label class="input-label">CIDR</label>
						<div class="cidr-wrapper">
							<span class="cidr-slash">/</span>
							<input
								type="number"
								class="cyber-input cidr-input"
								bind:value={cidr}
								on:input={handleInputChange}
								min="0"
								max="32"
							/>
							<div class="cidr-glow"></div>
						</div>
					</div>
					<button class="calc-btn" on:click={calculateSubnet} disabled={isCalculating}>
						{#if isCalculating}
							<span class="btn-spinner"></span>
							<span>CALCULATING...</span>
						{:else}
							<span class="btn-icon">⚡</span>
							<span>CALCULATE</span>
						{/if}
						<div class="btn-shine"></div>
					</button>
				</div>

				<!-- Visual IP Display -->
				<div class="ip-display">
					<div class="ip-visual">
						{#each ipAddress.split('.') as octet, i}
							<div class="octet-box">
								<span class="octet-value">{octet || '0'}</span>
								<span class="octet-label">OCTET {i + 1}</span>
							</div>
							{#if i < 3}
								<span class="octet-dot">.</span>
							{/if}
						{/each}
						<span class="cidr-display">/{cidr}</span>
					</div>
				</div>
			</div>

			{#if error}
				<div class="error-message">
					<span class="error-icon">⚠️</span>
					<span class="error-text">{error}</span>
					<div class="error-pulse"></div>
				</div>
			{/if}

			{#if result}
				<div class="results">
					<!-- Network Information -->
					<div class="result-section">
						<div class="section-header">
							<span class="section-icon">🌐</span>
							<h3 class="section-title">NETWORK INFORMATION</h3>
						</div>
						<div class="result-grid">
							<div class="result-item" style="--item-index: 0">
								<span class="item-label">NETWORK ADDRESS</span>
								<span class="item-value">{result.network_address}</span>
								<div class="item-glow"></div>
							</div>
							<div class="result-item" style="--item-index: 1">
								<span class="item-label">BROADCAST ADDRESS</span>
								<span class="item-value">{result.broadcast_address}</span>
								<div class="item-glow"></div>
							</div>
							<div class="result-item" style="--item-index: 2">
								<span class="item-label">SUBNET MASK</span>
								<span class="item-value">{result.subnet_mask}</span>
								<div class="item-glow"></div>
							</div>
							<div class="result-item" style="--item-index: 3">
								<span class="item-label">WILDCARD MASK</span>
								<span class="item-value">{result.wildcard_mask}</span>
								<div class="item-glow"></div>
							</div>
						</div>
					</div>

					<!-- Host Range -->
					<div class="result-section">
						<div class="section-header">
							<span class="section-icon">💻</span>
							<h3 class="section-title">HOST RANGE</h3>
						</div>
						<div class="result-grid">
							<div class="result-item" style="--item-index: 0">
								<span class="item-label">FIRST HOST</span>
								<span class="item-value">{result.first_host}</span>
								<div class="item-glow"></div>
							</div>
							<div class="result-item" style="--item-index: 1">
								<span class="item-label">LAST HOST</span>
								<span class="item-value">{result.last_host}</span>
								<div class="item-glow"></div>
							</div>
							<div class="result-item" style="--item-index: 2">
								<span class="item-label">TOTAL HOSTS</span>
								<span class="item-value">{result.total_hosts.toLocaleString()}</span>
								<div class="item-glow"></div>
							</div>
							<div class="result-item highlight" style="--item-index: 3">
								<span class="item-label">USABLE HOSTS</span>
								<span class="item-value big">{result.usable_hosts.toLocaleString()}</span>
								<div class="item-glow highlight"></div>
							</div>
						</div>
					</div>

					<!-- Additional Info -->
					<div class="result-section">
						<div class="section-header">
							<span class="section-icon">📊</span>
							<h3 class="section-title">ADDITIONAL INFO</h3>
						</div>
						<div class="result-grid">
							<div class="result-item" style="--item-index: 0">
								<span class="item-label">IP CLASS</span>
								<span class="item-value class-badge">CLASS {result.ip_class}</span>
								<div class="item-glow"></div>
							</div>
							<div class="result-item" style="--item-index: 1">
								<span class="item-label">ADDRESS TYPE</span>
								<span class="item-value type-badge" class:private={result.is_private}>
									{result.is_private ? '🔒 PRIVATE' : '🌍 PUBLIC'}
								</span>
								<div class="item-glow"></div>
							</div>
						</div>
						
						<!-- Binary Mask Display -->
						<div class="binary-section">
							<span class="binary-label">BINARY MASK</span>
							<div class="binary-display">
								{#each formatBinary(result.binary_mask) as group, i}
									<div class="binary-group">
										{#each group.split('') as bit, j}
											<span class="binary-bit" class:one={bit === '1'} style="--bit-index: {j}">{bit}</span>
										{/each}
									</div>
									{#if i < 3}
										<span class="binary-dot">.</span>
									{/if}
								{/each}
							</div>
						</div>
					</div>
				</div>
			{/if}
		</section>

		<!-- Quick Reference Section -->
		<section class="quick-tools">
			<div class="tools-glow"></div>
			<div class="tools-border"></div>
			
			<div class="tools-header">
				<span class="tools-icon">📋</span>
				<h2 class="tools-title">QUICK REFERENCE</h2>
			</div>

			<div class="cidr-table">
				<div class="table-header">
					<span>CIDR</span>
					<span>MASK</span>
					<span>HOSTS</span>
				</div>
				{#each [8, 16, 20, 22, 24, 25, 26, 27, 28, 29, 30, 31, 32] as c, i}
					<button
						class="table-row"
						class:active={cidr === c}
						on:click={() => {
							cidr = c;
							calculateSubnet();
						}}
						style="--row-index: {i}"
					>
						<span class="cidr-col">/{c}</span>
						<span class="mask-col">
							{c === 8 ? '255.0.0.0' : 
							 c === 16 ? '255.255.0.0' : 
							 c === 24 ? '255.255.255.0' : 
							 c === 32 ? '255.255.255.255' : 
							 c === 25 ? '255.255.255.128' :
							 c === 26 ? '255.255.255.192' :
							 c === 27 ? '255.255.255.224' :
							 c === 28 ? '255.255.255.240' :
							 c === 29 ? '255.255.255.248' :
							 c === 30 ? '255.255.255.252' :
							 c === 31 ? '255.255.255.254' :
							 c === 20 ? '255.255.240.0' :
							 c === 22 ? '255.255.252.0' : '...'}
						</span>
						<span class="hosts-col">{Math.pow(2, 32 - c).toLocaleString()}</span>
						<div class="row-glow"></div>
					</button>
				{/each}
			</div>

			<!-- Common Subnets -->
			<div class="common-subnets">
				<h3 class="common-title">COMMON SUBNETS</h3>
				<div class="subnet-chips">
					<button class="subnet-chip" on:click={() => { ipAddress = '10.0.0.0'; cidr = 8; calculateSubnet(); }}>
						10.0.0.0/8
					</button>
					<button class="subnet-chip" on:click={() => { ipAddress = '172.16.0.0'; cidr = 12; calculateSubnet(); }}>
						172.16.0.0/12
					</button>
					<button class="subnet-chip" on:click={() => { ipAddress = '192.168.0.0'; cidr = 16; calculateSubnet(); }}>
						192.168.0.0/16
					</button>
					<button class="subnet-chip" on:click={() => { ipAddress = '192.168.1.0'; cidr = 24; calculateSubnet(); }}>
						192.168.1.0/24
					</button>
				</div>
			</div>
		</section>
	</div>
</div>

<style>
	/* Base Page */
	.page {
		min-height: 100vh;
		padding: 0;
		position: relative;
		overflow-x: hidden;
		font-family: 'Orbitron', 'Rajdhani', 'Share Tech Mono', monospace;
		background: #030308;
	}

	/* Cyber Background */
	.cyber-bg {
		position: fixed;
		inset: 0;
		pointer-events: none;
		z-index: 0;
	}

	.grid-lines {
		position: absolute;
		inset: 0;
		background: 
			linear-gradient(90deg, transparent 98%, rgba(0, 255, 255, 0.03) 100%),
			linear-gradient(0deg, transparent 98%, rgba(0, 255, 255, 0.03) 100%);
		background-size: 40px 40px;
	}

	.binary-rain {
		position: absolute;
		inset: 0;
		display: flex;
		justify-content: space-around;
		overflow: hidden;
		opacity: 0.15;
	}

	.binary-column {
		display: flex;
		flex-direction: column;
		animation: rainFall 10s linear infinite;
		animation-delay: calc(var(--col-index) * 0.5s);
	}

	.binary-char {
		font-family: 'Share Tech Mono', monospace;
		font-size: 14px;
		color: #00ffff;
		line-height: 1.5;
		animation: charGlow 2s ease-in-out infinite;
		animation-delay: calc(var(--char-index) * 0.1s);
	}

	@keyframes rainFall {
		0% { transform: translateY(-100%); }
		100% { transform: translateY(100vh); }
	}

	@keyframes charGlow {
		0%, 100% { opacity: 0.3; }
		50% { opacity: 1; }
	}

	/* Header */
	.page-header {
		position: sticky;
		top: 0;
		z-index: 100;
		background: rgba(10, 10, 20, 0.95);
		backdrop-filter: blur(10px);
	}

	.header-glow {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg, transparent, #00ffff, #ff00ff, #00ffff, transparent);
		box-shadow: 0 0 20px #00ffff;
	}

	.header-content {
		display: flex;
		align-items: center;
		gap: 1.5rem;
		padding: 1rem 2rem;
	}

	.header-border {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.3), rgba(255, 0, 255, 0.3), transparent);
	}

	.back-link {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(0, 255, 255, 0.05);
		border: 1px solid rgba(0, 255, 255, 0.2);
		border-radius: 6px;
		color: #00ffff;
		text-decoration: none;
		font-size: 0.75rem;
		letter-spacing: 1px;
		transition: all 0.3s ease;
	}

	.back-link:hover {
		background: rgba(0, 255, 255, 0.15);
		border-color: #00ffff;
		box-shadow: 0 0 15px rgba(0, 255, 255, 0.3);
	}

	.title-group {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.ghost-icon {
		width: 40px;
		height: 48px;
		animation: ghostFloat 3s ease-in-out infinite;
	}

	.ghost-icon svg {
		width: 100%;
		height: 100%;
		filter: drop-shadow(0 0 10px rgba(0, 255, 255, 0.6));
	}

	@keyframes ghostFloat {
		0%, 100% { transform: translateY(0); }
		50% { transform: translateY(-5px); }
	}

	.title-text {
		display: flex;
		flex-direction: column;
	}

	.page-title {
		font-size: 1.5rem;
		font-weight: 900;
		letter-spacing: 4px;
		margin: 0;
		background: linear-gradient(135deg, #00ffff, #ff00ff);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
	}

	.page-subtitle {
		font-size: 0.6rem;
		letter-spacing: 3px;
		color: #666;
		margin-top: 2px;
	}

	/* Content Layout */
	.content {
		display: grid;
		grid-template-columns: 1fr 320px;
		gap: 1.5rem;
		padding: 1.5rem 2rem;
		position: relative;
		z-index: 10;
	}

	@media (max-width: 1000px) {
		.content {
			grid-template-columns: 1fr;
		}
	}

	/* Calculator Section */
	.calculator {
		position: relative;
		background: rgba(10, 10, 20, 0.9);
		border: 1px solid rgba(0, 255, 255, 0.15);
		border-radius: 16px;
		padding: 1.5rem;
	}

	.calc-glow {
		position: absolute;
		inset: -1px;
		border-radius: 16px;
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.1), rgba(255, 0, 255, 0.1));
		filter: blur(20px);
		z-index: -1;
	}

	.calc-border {
		position: absolute;
		inset: 0;
		border-radius: 16px;
		padding: 1px;
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.4), rgba(255, 0, 255, 0.4));
		-webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
		-webkit-mask-composite: xor;
		mask-composite: exclude;
		pointer-events: none;
	}

	.calc-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-bottom: 1.5rem;
		padding-bottom: 1rem;
		border-bottom: 1px solid rgba(0, 255, 255, 0.1);
	}

	.calc-icon { font-size: 1.5rem; }

	.calc-title {
		flex: 1;
		font-size: 1rem;
		font-weight: 700;
		letter-spacing: 3px;
		color: #00ffff;
		text-shadow: 0 0 10px rgba(0, 255, 255, 0.5);
		margin: 0;
	}

	.calc-status {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.4rem 0.8rem;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 20px;
	}

	.status-dot {
		width: 8px;
		height: 8px;
		background: #00ff88;
		border-radius: 50%;
		box-shadow: 0 0 10px #00ff88;
	}

	.status-dot.active {
		background: #ffaa00;
		box-shadow: 0 0 10px #ffaa00;
		animation: pulse 0.5s ease-in-out infinite;
	}

	@keyframes pulse {
		0%, 100% { transform: scale(1); opacity: 1; }
		50% { transform: scale(1.3); opacity: 0.7; }
	}

	.status-text {
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #00ff88;
	}

	/* Input Section */
	.input-section {
		margin-bottom: 1.5rem;
	}

	.input-row {
		display: flex;
		gap: 1rem;
		align-items: flex-end;
		flex-wrap: wrap;
		margin-bottom: 1.5rem;
	}

	.input-group {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.input-label {
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #666;
	}

	.ip-input-wrapper {
		position: relative;
	}

	.cyber-input {
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.5);
		border: 2px solid rgba(0, 255, 255, 0.3);
		border-radius: 8px;
		color: #00ffff;
		font-family: 'Share Tech Mono', monospace;
		font-size: 1.1rem;
		letter-spacing: 2px;
		outline: none;
		transition: all 0.3s ease;
	}

	.cyber-input:focus {
		border-color: #00ffff;
		box-shadow: 0 0 20px rgba(0, 255, 255, 0.3), inset 0 0 20px rgba(0, 255, 255, 0.05);
	}

	.cyber-input::placeholder {
		color: #444;
	}

	.ip-input {
		width: 200px;
	}

	.input-glow {
		position: absolute;
		inset: 0;
		border-radius: 8px;
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.1), transparent);
		pointer-events: none;
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	.ip-input-wrapper:focus-within .input-glow {
		opacity: 1;
	}

	.cidr-wrapper {
		position: relative;
		display: flex;
		align-items: center;
	}

	.cidr-slash {
		position: absolute;
		left: 12px;
		color: #ff00ff;
		font-size: 1.2rem;
		font-weight: bold;
		text-shadow: 0 0 10px #ff00ff;
		z-index: 1;
	}

	.cidr-input {
		width: 80px;
		text-align: center;
		padding-left: 28px !important;
		border-color: rgba(255, 0, 255, 0.3) !important;
		color: #ff00ff !important;
	}

	.cidr-input:focus {
		border-color: #ff00ff !important;
		box-shadow: 0 0 20px rgba(255, 0, 255, 0.3), inset 0 0 20px rgba(255, 0, 255, 0.05) !important;
	}

	.calc-btn {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1.5rem;
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.2), rgba(255, 0, 255, 0.2));
		border: 2px solid #00ffff;
		border-radius: 8px;
		color: #00ffff;
		font-family: inherit;
		font-size: 0.85rem;
		font-weight: 700;
		letter-spacing: 2px;
		cursor: pointer;
		transition: all 0.3s ease;
		overflow: hidden;
	}

	.calc-btn:hover:not(:disabled) {
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.3), rgba(255, 0, 255, 0.3));
		box-shadow: 0 0 30px rgba(0, 255, 255, 0.5);
		transform: translateY(-2px);
	}

	.calc-btn:disabled {
		opacity: 0.6;
		cursor: not-allowed;
	}

	.btn-icon { font-size: 1rem; }

	.btn-spinner {
		width: 16px;
		height: 16px;
		border: 2px solid rgba(0, 255, 255, 0.3);
		border-top-color: #00ffff;
		border-radius: 50%;
		animation: spin 0.8s linear infinite;
	}

	@keyframes spin {
		to { transform: rotate(360deg); }
	}

	.btn-shine {
		position: absolute;
		top: 0;
		left: -100%;
		width: 100%;
		height: 100%;
		background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.3), transparent);
		transition: left 0.5s ease;
	}

	.calc-btn:hover:not(:disabled) .btn-shine {
		left: 100%;
	}

	/* Visual IP Display */
	.ip-display {
		padding: 1rem;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(0, 255, 255, 0.1);
		border-radius: 12px;
	}

	.ip-visual {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
	}

	.octet-box {
		display: flex;
		flex-direction: column;
		align-items: center;
		padding: 0.75rem 1rem;
		background: rgba(0, 255, 255, 0.05);
		border: 1px solid rgba(0, 255, 255, 0.2);
		border-radius: 8px;
		min-width: 60px;
	}

	.octet-value {
		font-size: 1.5rem;
		font-weight: 700;
		color: #00ffff;
		text-shadow: 0 0 10px #00ffff;
		font-family: 'Share Tech Mono', monospace;
	}

	.octet-label {
		font-size: 0.5rem;
		letter-spacing: 1px;
		color: #555;
		margin-top: 0.25rem;
	}

	.octet-dot {
		font-size: 2rem;
		color: #444;
		font-weight: bold;
	}

	.cidr-display {
		padding: 0.75rem 1rem;
		background: rgba(255, 0, 255, 0.1);
		border: 1px solid rgba(255, 0, 255, 0.3);
		border-radius: 8px;
		font-size: 1.5rem;
		font-weight: 700;
		color: #ff00ff;
		text-shadow: 0 0 10px #ff00ff;
		margin-left: 0.5rem;
	}

	/* Error Message */
	.error-message {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 1rem;
		background: rgba(255, 50, 50, 0.1);
		border: 1px solid rgba(255, 50, 50, 0.3);
		border-radius: 8px;
		margin-bottom: 1.5rem;
	}

	.error-icon { font-size: 1.2rem; }
	.error-text { color: #ff6b6b; font-size: 0.9rem; }

	.error-pulse {
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 3px;
		background: #ff3232;
		border-radius: 8px 0 0 8px;
		animation: errorPulse 1s ease-in-out infinite;
	}

	@keyframes errorPulse {
		0%, 100% { opacity: 1; }
		50% { opacity: 0.5; }
	}

	/* Results */
	.results {
		display: flex;
		flex-direction: column;
		gap: 1.5rem;
	}

	.result-section {
		padding: 1rem;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 12px;
	}

	.section-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 1rem;
		padding-bottom: 0.75rem;
		border-bottom: 1px solid rgba(0, 255, 255, 0.1);
	}

	.section-icon { font-size: 1rem; }

	.section-title {
		font-size: 0.75rem;
		font-weight: 600;
		letter-spacing: 2px;
		color: #888;
		margin: 0;
	}

	.result-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
		gap: 1rem;
	}

	.result-item {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: 0.4rem;
		padding: 0.75rem;
		background: rgba(0, 255, 255, 0.03);
		border: 1px solid rgba(0, 255, 255, 0.1);
		border-radius: 8px;
		animation: itemFadeIn 0.4s ease-out forwards;
		animation-delay: calc(var(--item-index) * 0.1s);
		opacity: 0;
		overflow: hidden;
	}

	@keyframes itemFadeIn {
		from { opacity: 0; transform: translateY(10px); }
		to { opacity: 1; transform: translateY(0); }
	}

	.result-item.highlight {
		border-color: rgba(0, 255, 255, 0.3);
		background: rgba(0, 255, 255, 0.08);
	}

	.item-label {
		font-size: 0.6rem;
		letter-spacing: 2px;
		color: #666;
	}

	.item-value {
		font-size: 1rem;
		font-weight: 600;
		color: #e0e0e0;
		font-family: 'Share Tech Mono', monospace;
	}

	.item-value.big {
		font-size: 1.5rem;
		color: #00ffff;
		text-shadow: 0 0 15px #00ffff;
	}

	.item-value.class-badge {
		color: #ff00ff;
	}

	.item-value.type-badge {
		color: #ffaa00;
	}

	.item-value.type-badge.private {
		color: #00ff88;
	}

	.item-glow {
		position: absolute;
		top: 0;
		left: 0;
		width: 3px;
		height: 100%;
		background: linear-gradient(180deg, #00ffff, #ff00ff);
		opacity: 0.5;
	}

	.item-glow.highlight {
		width: 100%;
		height: 3px;
		top: auto;
		bottom: 0;
		background: linear-gradient(90deg, #00ffff, #ff00ff);
	}

	/* Binary Section */
	.binary-section {
		margin-top: 1rem;
		padding: 1rem;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(0, 255, 255, 0.1);
		border-radius: 8px;
	}

	.binary-label {
		display: block;
		font-size: 0.6rem;
		letter-spacing: 2px;
		color: #666;
		margin-bottom: 0.75rem;
	}

	.binary-display {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
		flex-wrap: wrap;
	}

	.binary-group {
		display: flex;
		gap: 1px;
	}

	.binary-bit {
		width: 18px;
		height: 24px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: rgba(100, 100, 100, 0.2);
		border-radius: 2px;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.75rem;
		color: #444;
		animation: bitFadeIn 0.3s ease-out forwards;
		animation-delay: calc(var(--bit-index) * 0.02s);
	}

	.binary-bit.one {
		background: rgba(0, 255, 255, 0.3);
		color: #00ffff;
		text-shadow: 0 0 5px #00ffff;
	}

	@keyframes bitFadeIn {
		from { opacity: 0; transform: scale(0.8); }
		to { opacity: 1; transform: scale(1); }
	}

	.binary-dot {
		font-size: 1.5rem;
		color: #444;
		font-weight: bold;
	}

	/* Quick Tools Section */
	.quick-tools {
		position: relative;
		background: rgba(10, 10, 20, 0.9);
		border: 1px solid rgba(255, 0, 255, 0.15);
		border-radius: 16px;
		padding: 1.25rem;
		height: fit-content;
	}

	.tools-glow {
		position: absolute;
		inset: -1px;
		border-radius: 16px;
		background: linear-gradient(135deg, rgba(255, 0, 255, 0.1), rgba(0, 255, 255, 0.1));
		filter: blur(15px);
		z-index: -1;
	}

	.tools-border {
		position: absolute;
		inset: 0;
		border-radius: 16px;
		padding: 1px;
		background: linear-gradient(135deg, rgba(255, 0, 255, 0.4), rgba(0, 255, 255, 0.4));
		-webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
		-webkit-mask-composite: xor;
		mask-composite: exclude;
		pointer-events: none;
	}

	.tools-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 1rem;
		padding-bottom: 0.75rem;
		border-bottom: 1px solid rgba(255, 0, 255, 0.1);
	}

	.tools-icon { font-size: 1rem; }

	.tools-title {
		font-size: 0.85rem;
		font-weight: 700;
		letter-spacing: 2px;
		color: #ff00ff;
		text-shadow: 0 0 10px rgba(255, 0, 255, 0.5);
		margin: 0;
	}

	/* CIDR Table */
	.cidr-table {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.table-header {
		display: grid;
		grid-template-columns: 50px 1fr 70px;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		font-size: 0.6rem;
		letter-spacing: 2px;
		color: #666;
		border-bottom: 1px solid rgba(255, 0, 255, 0.1);
	}

	.table-row {
		position: relative;
		display: grid;
		grid-template-columns: 50px 1fr 70px;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: transparent;
		border: 1px solid transparent;
		border-radius: 6px;
		cursor: pointer;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.8rem;
		color: #888;
		text-align: left;
		transition: all 0.2s ease;
		overflow: hidden;
	}

	.table-row:hover {
		background: rgba(255, 0, 255, 0.05);
		border-color: rgba(255, 0, 255, 0.2);
	}

	.table-row:hover .row-glow {
		opacity: 1;
	}

	.table-row.active {
		background: rgba(0, 255, 255, 0.1);
		border-color: rgba(0, 255, 255, 0.3);
		color: #00ffff;
	}

	.row-glow {
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 2px;
		background: #ff00ff;
		opacity: 0;
		transition: opacity 0.2s ease;
	}

	.table-row.active .row-glow {
		opacity: 1;
		background: #00ffff;
		box-shadow: 0 0 10px #00ffff;
	}

	.cidr-col {
		color: #ff00ff;
		font-weight: 600;
	}

	.table-row.active .cidr-col {
		color: #00ffff;
	}

	.hosts-col {
		text-align: right;
	}

	/* Common Subnets */
	.common-subnets {
		margin-top: 1.5rem;
		padding-top: 1rem;
		border-top: 1px solid rgba(255, 0, 255, 0.1);
	}

	.common-title {
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #666;
		margin: 0 0 0.75rem;
	}

	.subnet-chips {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
	}

	.subnet-chip {
		padding: 0.4rem 0.75rem;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 20px;
		color: #00ff88;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.7rem;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.subnet-chip:hover {
		background: rgba(0, 255, 136, 0.2);
		border-color: #00ff88;
		box-shadow: 0 0 10px rgba(0, 255, 136, 0.3);
	}

	/* Responsive */
	@media (max-width: 768px) {
		.header-content {
			padding: 1rem;
		}

		.content {
			padding: 1rem;
		}

		.input-row {
			flex-direction: column;
			align-items: stretch;
		}

		.ip-input {
			width: 100%;
		}

		.calc-btn {
			width: 100%;
			justify-content: center;
		}

		.ip-visual {
			flex-wrap: wrap;
		}

		.result-grid {
			grid-template-columns: 1fr;
		}

		.binary-display {
			font-size: 0.7rem;
		}

		.binary-bit {
			width: 14px;
			height: 20px;
			font-size: 0.65rem;
		}
	}
</style>
