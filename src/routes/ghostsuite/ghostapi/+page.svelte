<script lang="ts">
	import { onMount } from 'svelte';
	import { api, type GhostApiRequest, type GhostApiResponse, type GhostApiTestResult, type GhostApiEnvironment, type GhostApiHistoryEntry, type GhostApiHttpMethod, type GhostApiCodeLanguage } from '$lib/api/ghostsuite';

	// State
	let currentRequest: GhostApiRequest | null = null;
	let response: GhostApiResponse | null = null;
	let testResults: GhostApiTestResult[] = [];
	let environments: GhostApiEnvironment[] = [];
	let activeEnvironment: GhostApiEnvironment | null = null;
	let history: GhostApiHistoryEntry[] = [];
	let generatedCode = '';
	let selectedLanguage: GhostApiCodeLanguage = 'Curl';

	let loading = false;
	let error = '';
	let activeTab: 'request' | 'history' | 'environments' = 'request';
	let requestSubTab: 'params' | 'headers' | 'body' | 'auth' | 'code' = 'params';
	let responseTab: 'body' | 'headers' | 'cookies' | 'tests' = 'body';

	// Derived values for selects
	let bodyType: 'none' | 'json' | 'text' | 'xml' = 'none';
	let authType: 'none' | 'basic' | 'bearer' | 'api_key' = 'none';

	// HTTP Method colors
	const methodColors: Record<string, string> = {
		Get: '#00ff88',
		Post: '#ffaa00',
		Put: '#00aaff',
		Patch: '#aa66ff',
		Delete: '#ff4466',
		Head: '#888888',
		Options: '#888888'
	};

	const methodGlows: Record<string, string> = {
		Get: 'rgba(0, 255, 136, 0.5)',
		Post: 'rgba(255, 170, 0, 0.5)',
		Put: 'rgba(0, 170, 255, 0.5)',
		Patch: 'rgba(170, 102, 255, 0.5)',
		Delete: 'rgba(255, 68, 102, 0.5)',
		Head: 'rgba(136, 136, 136, 0.5)',
		Options: 'rgba(136, 136, 136, 0.5)'
	};

	const methods: GhostApiHttpMethod[] = ['Get', 'Post', 'Put', 'Patch', 'Delete', 'Head', 'Options'];
	const languages: { value: GhostApiCodeLanguage; label: string }[] = [
		{ value: 'Curl', label: 'cURL' },
		{ value: 'PythonRequests', label: 'Python' },
		{ value: 'JavaScript', label: 'JavaScript' },
		{ value: 'Rust', label: 'Rust' },
		{ value: 'PowerShell', label: 'PowerShell' },
		{ value: 'Go', label: 'Go' }
	];

	onMount(async () => {
		try {
			currentRequest = await api.ghostapi.getDefaultRequest();
			syncSelectValues();
			environments = await api.ghostapi.getEnvironments();
			activeEnvironment = environments.find(e => e.is_active) || null;
			history = await api.ghostapi.getHistory(50);
		} catch (e) {
			error = e instanceof Error ? e.message : 'Failed to initialize';
		}
	});

	function syncSelectValues() {
		if (!currentRequest) return;
		if (currentRequest.body) {
			bodyType = currentRequest.body.type as 'none' | 'json' | 'text' | 'xml';
		} else {
			bodyType = 'none';
		}
		if (currentRequest.auth) {
			authType = currentRequest.auth.type as 'none' | 'basic' | 'bearer' | 'api_key';
		} else {
			authType = 'none';
		}
	}

	function handleBodyTypeChange() {
		if (!currentRequest) return;
		switch (bodyType) {
			case 'none':
				currentRequest.body = { type: 'none' };
				break;
			case 'json':
				currentRequest.body = { type: 'json', content: '' };
				break;
			case 'text':
				currentRequest.body = { type: 'text', content: '' };
				break;
			case 'xml':
				currentRequest.body = { type: 'xml', content: '' };
				break;
		}
	}

	function handleAuthTypeChange() {
		if (!currentRequest) return;
		switch (authType) {
			case 'none':
				currentRequest.auth = { type: 'none' };
				break;
			case 'basic':
				currentRequest.auth = { type: 'basic', username: '', password: '' };
				break;
			case 'bearer':
				currentRequest.auth = { type: 'bearer', token: '' };
				break;
			case 'api_key':
				currentRequest.auth = { type: 'api_key', key: '', value: '', location: 'Header' };
				break;
		}
	}

	async function sendRequest() {
		if (!currentRequest) return;

		loading = true;
		error = '';
		response = null;
		testResults = [];

		try {
			const result = await api.ghostapi.executeRequest(currentRequest);
			response = result.response;
			testResults = result.test_results;
			history = await api.ghostapi.getHistory(50);
		} catch (e) {
			error = e instanceof Error ? e.message : 'Request failed';
		} finally {
			loading = false;
		}
	}

	async function generateCode() {
		if (!currentRequest) return;
		try {
			generatedCode = await api.ghostapi.generateCode(currentRequest, selectedLanguage);
		} catch (e) {
			error = e instanceof Error ? e.message : 'Code generation failed';
		}
	}

	async function loadFromHistory(entry: GhostApiHistoryEntry) {
		currentRequest = { ...entry.request };
		syncSelectValues();
		response = entry.response;
		testResults = entry.test_results;
		activeTab = 'request';
	}

	async function clearHistory() {
		if (confirm('Clear all history?')) {
			await api.ghostapi.clearHistory();
			history = [];
		}
	}

	async function setActiveEnv(env: GhostApiEnvironment | null) {
		await api.ghostapi.setActiveEnvironment(env?.id || null);
		environments = await api.ghostapi.getEnvironments();
		activeEnvironment = env;
	}

	function addHeader() {
		if (!currentRequest) return;
		currentRequest.headers = [...currentRequest.headers, { key: '', value: '', enabled: true }];
	}

	function removeHeader(index: number) {
		if (!currentRequest) return;
		currentRequest.headers = currentRequest.headers.filter((_, i) => i !== index);
	}

	function addQueryParam() {
		if (!currentRequest) return;
		currentRequest.query_params = [...currentRequest.query_params, { key: '', value: '', enabled: true }];
	}

	function removeQueryParam(index: number) {
		if (!currentRequest) return;
		currentRequest.query_params = currentRequest.query_params.filter((_, i) => i !== index);
	}

	function formatJson(text: string): string {
		try {
			return JSON.stringify(JSON.parse(text), null, 2);
		} catch {
			return text;
		}
	}

	function copyToClipboard(text: string) {
		navigator.clipboard.writeText(text);
	}

	$: if (currentRequest && requestSubTab === 'code') {
		generateCode();
	}
</script>

<div class="ghostapi-page">
	<!-- Animated Background -->
	<div class="cyber-bg">
		<div class="grid-lines"></div>
		<div class="data-streams">
			{#each Array(8) as _, i}
				<div class="data-stream" style="--stream-index: {i}"></div>
			{/each}
		</div>
	</div>

	<!-- Header -->
	<header class="page-header">
		<div class="header-glow"></div>
		<div class="header-content">
			<div class="header-left">
				<a href="/ghostsuite" class="back-link">
					<span class="back-arrow">←</span>
					<span class="back-text">BACK</span>
				</a>
				<div class="title-group">
					<div class="ghost-icon">
						<svg viewBox="0 0 200 240" xmlns="http://www.w3.org/2000/svg">
							<defs>
								<linearGradient id="apiGhost" x1="0%" y1="0%" x2="100%" y2="100%">
									<stop offset="0%" style="stop-color:#00ffff">
										<animate attributeName="stop-color" values="#00ffff;#ff00ff;#00ffff" dur="3s" repeatCount="indefinite"/>
									</stop>
									<stop offset="100%" style="stop-color:#ff00ff">
										<animate attributeName="stop-color" values="#ff00ff;#00ffff;#ff00ff" dur="3s" repeatCount="indefinite"/>
									</stop>
								</linearGradient>
							</defs>
							<path d="M100 20 C140 20 170 50 170 90 L170 160 C170 165 172 175 160 175 C148 175 150 160 140 160 C130 160 132 175 120 175 C108 175 110 160 100 160 C90 160 92 175 80 175 C68 175 70 160 60 160 C50 160 52 175 40 175 C28 175 30 165 30 160 L30 90 C30 50 60 20 100 20 Z" fill="url(#apiGhost)"/>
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
						<h1 class="page-title" data-text="GHOST API">GHOST API</h1>
						<span class="page-subtitle">API TESTING INTERFACE</span>
					</div>
				</div>
			</div>
			<div class="header-right">
				{#if activeEnvironment}
					<div class="env-badge">
						<span class="env-icon">🌐</span>
						<span class="env-name">{activeEnvironment.name}</span>
						<span class="env-pulse"></span>
					</div>
				{/if}
				<div class="status-badge">
					<span class="status-dot"></span>
					<span class="status-text">ONLINE</span>
				</div>
			</div>
		</div>
		<div class="header-border"></div>
	</header>

	<!-- Error Banner -->
	{#if error}
		<div class="error-banner">
			<div class="error-pulse"></div>
			<span class="error-icon">⚠️</span>
			<span class="error-text">{error}</span>
			<button class="error-close" on:click={() => error = ''}>✕</button>
		</div>
	{/if}

	<!-- Main Tabs -->
	<div class="main-tabs">
		<button 
			class="cyber-tab" 
			class:active={activeTab === 'request'} 
			on:click={() => activeTab = 'request'}
		>
			<span class="tab-icon">📡</span>
			<span class="tab-text">REQUEST</span>
			<div class="tab-glow"></div>
		</button>
		<button 
			class="cyber-tab" 
			class:active={activeTab === 'history'} 
			on:click={() => activeTab = 'history'}
		>
			<span class="tab-icon">📜</span>
			<span class="tab-text">HISTORY</span>
			<span class="tab-badge">{history.length}</span>
			<div class="tab-glow"></div>
		</button>
		<button 
			class="cyber-tab" 
			class:active={activeTab === 'environments'} 
			on:click={() => activeTab = 'environments'}
		>
			<span class="tab-icon">🌐</span>
			<span class="tab-text">ENVIRONMENTS</span>
			<div class="tab-glow"></div>
		</button>
	</div>

	<!-- Request Tab Content -->
	{#if activeTab === 'request' && currentRequest}
		<div class="request-builder">
			<!-- URL Bar -->
			<div class="url-bar">
				<div class="url-glow"></div>
				<div class="method-select-wrapper">
					<select 
						bind:value={currentRequest.method} 
						class="method-select"
						style="--method-color: {methodColors[currentRequest.method]}; --method-glow: {methodGlows[currentRequest.method]}"
					>
						{#each methods as method}
							<option value={method}>{method.toUpperCase()}</option>
						{/each}
					</select>
					<div class="method-indicator" style="background: {methodColors[currentRequest.method]}"></div>
				</div>
				<div class="url-input-wrapper">
					<span class="url-prefix">https://</span>
					<input
						type="text"
						bind:value={currentRequest.url}
						placeholder="api.example.com/endpoint"
						class="url-input"
					/>
					<div class="url-scanner"></div>
				</div>
				<button class="send-btn" on:click={sendRequest} disabled={loading}>
					{#if loading}
						<span class="send-spinner"></span>
						<span class="send-text">TRANSMITTING...</span>
					{:else}
						<span class="send-icon">⚡</span>
						<span class="send-text">SEND</span>
					{/if}
					<div class="send-glow"></div>
				</button>
			</div>

			<!-- Request Sub-Tabs -->
			<div class="sub-tabs">
				<button 
					class="sub-tab" 
					class:active={requestSubTab === 'params'} 
					on:click={() => requestSubTab = 'params'}
				>
					PARAMS
					{#if currentRequest.query_params.length > 0}
						<span class="sub-badge">{currentRequest.query_params.length}</span>
					{/if}
				</button>
				<button 
					class="sub-tab" 
					class:active={requestSubTab === 'headers'} 
					on:click={() => requestSubTab = 'headers'}
				>
					HEADERS
					{#if currentRequest.headers.length > 0}
						<span class="sub-badge">{currentRequest.headers.length}</span>
					{/if}
				</button>
				<button 
					class="sub-tab" 
					class:active={requestSubTab === 'body'} 
					on:click={() => requestSubTab = 'body'}
				>
					BODY
				</button>
				<button 
					class="sub-tab" 
					class:active={requestSubTab === 'auth'} 
					on:click={() => requestSubTab = 'auth'}
				>
					AUTH
				</button>
				<button 
					class="sub-tab" 
					class:active={requestSubTab === 'code'} 
					on:click={() => requestSubTab = 'code'}
				>
					CODE
				</button>
			</div>

			<!-- Request Content Panel -->
			<div class="request-panel">
				<div class="panel-glow"></div>
				<div class="panel-border"></div>

				{#if requestSubTab === 'params'}
					<div class="params-section">
						<div class="section-header">
							<span class="section-title">QUERY PARAMETERS</span>
							<button class="add-btn" on:click={addQueryParam}>
								<span>+ ADD PARAM</span>
							</button>
						</div>
						<div class="params-list">
							{#each currentRequest.query_params as param, i}
								<div class="param-row" style="--row-index: {i}">
									<label class="cyber-checkbox">
										<input type="checkbox" bind:checked={param.enabled} />
										<span class="checkbox-mark"></span>
									</label>
									<input type="text" bind:value={param.key} placeholder="Key" class="cyber-input key-input" />
									<span class="param-separator">=</span>
									<input type="text" bind:value={param.value} placeholder="Value" class="cyber-input value-input" />
									<button class="remove-btn" on:click={() => removeQueryParam(i)}>×</button>
								</div>
							{/each}
							{#if currentRequest.query_params.length === 0}
								<div class="empty-state">
									<span class="empty-icon">📋</span>
									<span class="empty-text">No query parameters defined</span>
									<span class="empty-hint">Click "ADD PARAM" to create one</span>
								</div>
							{/if}
						</div>
					</div>

				{:else if requestSubTab === 'headers'}
					<div class="headers-section">
						<div class="section-header">
							<span class="section-title">REQUEST HEADERS</span>
							<button class="add-btn" on:click={addHeader}>
								<span>+ ADD HEADER</span>
							</button>
						</div>
						<div class="headers-list">
							{#each currentRequest.headers as header, i}
								<div class="param-row" style="--row-index: {i}">
									<label class="cyber-checkbox">
										<input type="checkbox" bind:checked={header.enabled} />
										<span class="checkbox-mark"></span>
									</label>
									<input type="text" bind:value={header.key} placeholder="Header Name" class="cyber-input key-input" />
									<span class="param-separator">:</span>
									<input type="text" bind:value={header.value} placeholder="Value" class="cyber-input value-input" />
									<button class="remove-btn" on:click={() => removeHeader(i)}>×</button>
								</div>
							{/each}
							{#if currentRequest.headers.length === 0}
								<div class="empty-state">
									<span class="empty-icon">📨</span>
									<span class="empty-text">No custom headers defined</span>
									<span class="empty-hint">Click "ADD HEADER" to create one</span>
								</div>
							{/if}
						</div>
					</div>

				{:else if requestSubTab === 'body'}
					<div class="body-section">
						<div class="section-header">
							<span class="section-title">REQUEST BODY</span>
							<div class="body-type-select">
								<select bind:value={bodyType} on:change={handleBodyTypeChange} class="cyber-select">
									<option value="none">None</option>
									<option value="json">JSON</option>
									<option value="text">Text</option>
									<option value="xml">XML</option>
								</select>
							</div>
						</div>
						{#if currentRequest.body && currentRequest.body.type !== 'none' && 'content' in currentRequest.body}
							<div class="body-editor-wrapper">
								<div class="editor-header">
									<span class="editor-lang">{bodyType.toUpperCase()}</span>
									<button class="format-btn" on:click={() => {
										if (currentRequest?.body && 'content' in currentRequest.body) {
											currentRequest.body.content = formatJson(currentRequest.body.content);
										}
									}}>FORMAT</button>
								</div>
								<textarea
									class="body-editor"
									bind:value={currentRequest.body.content}
									placeholder={bodyType === 'json' ? '{\n  "key": "value"\n}' : 'Enter request body...'}
									spellcheck="false"
								></textarea>
								<div class="editor-glow"></div>
							</div>
						{:else}
							<div class="empty-state">
								<span class="empty-icon">📝</span>
								<span class="empty-text">No body content</span>
								<span class="empty-hint">Select a body type above</span>
							</div>
						{/if}
					</div>

				{:else if requestSubTab === 'auth'}
					<div class="auth-section">
						<div class="section-header">
							<span class="section-title">AUTHENTICATION</span>
							<div class="auth-type-select">
								<select bind:value={authType} on:change={handleAuthTypeChange} class="cyber-select">
									<option value="none">No Auth</option>
									<option value="basic">Basic Auth</option>
									<option value="bearer">Bearer Token</option>
									<option value="api_key">API Key</option>
								</select>
							</div>
						</div>
						{#if currentRequest.auth && currentRequest.auth.type === 'basic' && 'username' in currentRequest.auth}
							<div class="auth-fields">
								<div class="auth-field">
									<label class="field-label">USERNAME</label>
									<input type="text" bind:value={currentRequest.auth.username} placeholder="Enter username" class="cyber-input" />
								</div>
								<div class="auth-field">
									<label class="field-label">PASSWORD</label>
									<input type="password" bind:value={currentRequest.auth.password} placeholder="Enter password" class="cyber-input" />
								</div>
							</div>
						{:else if currentRequest.auth && currentRequest.auth.type === 'bearer' && 'token' in currentRequest.auth}
							<div class="auth-fields">
								<div class="auth-field">
									<label class="field-label">BEARER TOKEN</label>
									<input type="text" bind:value={currentRequest.auth.token} placeholder="Enter token" class="cyber-input" />
								</div>
							</div>
						{:else if currentRequest.auth && currentRequest.auth.type === 'api_key' && 'key' in currentRequest.auth}
							<div class="auth-fields">
								<div class="auth-field">
									<label class="field-label">KEY NAME</label>
									<input type="text" bind:value={currentRequest.auth.key} placeholder="X-API-Key" class="cyber-input" />
								</div>
								<div class="auth-field">
									<label class="field-label">KEY VALUE</label>
									<input type="text" bind:value={currentRequest.auth.value} placeholder="Enter API key" class="cyber-input" />
								</div>
								<div class="auth-field">
									<label class="field-label">LOCATION</label>
									<select bind:value={currentRequest.auth.location} class="cyber-select">
										<option value="Header">Header</option>
										<option value="Query">Query Param</option>
									</select>
								</div>
							</div>
						{:else}
							<div class="empty-state">
								<span class="empty-icon">🔓</span>
								<span class="empty-text">No authentication configured</span>
								<span class="empty-hint">Select an auth type above</span>
							</div>
						{/if}
					</div>

				{:else if requestSubTab === 'code'}
					<div class="code-section">
						<div class="section-header">
							<span class="section-title">GENERATED CODE</span>
							<div class="code-controls">
								<select bind:value={selectedLanguage} on:change={generateCode} class="cyber-select">
									{#each languages as lang}
										<option value={lang.value}>{lang.label}</option>
									{/each}
								</select>
								<button class="copy-btn" on:click={() => copyToClipboard(generatedCode)}>
									<span>📋 COPY</span>
								</button>
							</div>
						</div>
						<div class="code-output-wrapper">
							<div class="code-header">
								<span class="code-lang">{selectedLanguage}</span>
								<div class="code-dots">
									<span class="dot red"></span>
									<span class="dot yellow"></span>
									<span class="dot green"></span>
								</div>
							</div>
							<pre class="code-output">{generatedCode}</pre>
							<div class="code-glow"></div>
						</div>
					</div>
				{/if}
			</div>
		</div>

		<!-- Response Section -->
		{#if response}
			<div class="response-section">
				<div class="response-glow"></div>
				<div class="response-border"></div>
				
				<div class="response-header">
					<div class="response-status" class:success={response.status < 400} class:error={response.status >= 400}>
						<span class="status-code">{response.status}</span>
						<span class="status-text">{response.status_text}</span>
					</div>
					<div class="response-meta">
						<div class="meta-item">
							<span class="meta-icon">⚡</span>
							<span class="meta-value">{response.elapsed_ms}ms</span>
						</div>
						<div class="meta-item">
							<span class="meta-icon">📦</span>
							<span class="meta-value">{(response.body_size / 1024).toFixed(2)} KB</span>
						</div>
					</div>
				</div>

				<div class="response-tabs">
					<button class="resp-tab" class:active={responseTab === 'body'} on:click={() => responseTab = 'body'}>
						BODY
					</button>
					<button class="resp-tab" class:active={responseTab === 'headers'} on:click={() => responseTab = 'headers'}>
						HEADERS
						<span class="resp-badge">{response.headers.length}</span>
					</button>
					<button class="resp-tab" class:active={responseTab === 'cookies'} on:click={() => responseTab = 'cookies'}>
						COOKIES
						<span class="resp-badge">{response.cookies.length}</span>
					</button>
					<button class="resp-tab" class:active={responseTab === 'tests'} on:click={() => responseTab = 'tests'}>
						TESTS
						{#if testResults.length > 0}
							<span class="resp-badge" class:success={testResults.every(t => t.passed)} class:error={!testResults.every(t => t.passed)}>
								{testResults.filter(t => t.passed).length}/{testResults.length}
							</span>
						{/if}
					</button>
				</div>

				<div class="response-content">
					{#if responseTab === 'body'}
						<div class="response-body-wrapper">
							<button class="copy-btn floating" on:click={() => copyToClipboard(response?.body || '')}>📋</button>
							<pre class="response-body">{formatJson(response.body)}</pre>
						</div>
					{:else if responseTab === 'headers'}
						<div class="response-headers-list">
							{#each response.headers as header, i}
								<div class="response-header-item" style="--item-index: {i}">
									<span class="header-key">{header.key}</span>
									<span class="header-separator">:</span>
									<span class="header-value">{header.value}</span>
								</div>
							{/each}
						</div>
					{:else if responseTab === 'cookies'}
						{#if response.cookies.length > 0}
							<div class="response-cookies-list">
								{#each response.cookies as cookie, i}
									<div class="response-cookie-item" style="--item-index: {i}">
										<span class="cookie-name">{cookie.name}</span>
										<span class="cookie-separator">=</span>
										<span class="cookie-value">{cookie.value}</span>
									</div>
								{/each}
							</div>
						{:else}
							<div class="empty-state">
								<span class="empty-icon">🍪</span>
								<span class="empty-text">No cookies in response</span>
							</div>
						{/if}
					{:else if responseTab === 'tests'}
						{#if testResults.length > 0}
							<div class="tests-list">
								{#each testResults as test, i}
									<div class="test-item" class:passed={test.passed} class:failed={!test.passed} style="--item-index: {i}">
										<span class="test-status">{test.passed ? '✓' : '✗'}</span>
										<span class="test-name">{test.test_name}</span>
									</div>
								{/each}
							</div>
						{:else}
							<div class="empty-state">
								<span class="empty-icon">🧪</span>
								<span class="empty-text">No tests defined</span>
							</div>
						{/if}
					{/if}
				</div>
			</div>
		{/if}

	{:else if activeTab === 'history'}
		<div class="history-section">
			<div class="panel-glow"></div>
			<div class="panel-border"></div>
			<div class="section-header">
				<span class="section-title">REQUEST HISTORY</span>
				{#if history.length > 0}
					<button class="danger-btn" on:click={clearHistory}>
						<span>🗑️ CLEAR ALL</span>
					</button>
				{/if}
			</div>
			<div class="history-list">
				{#each history as entry, i}
					<button class="history-item" on:click={() => loadFromHistory(entry)} style="--item-index: {i}">
						<div class="history-method" style="--method-color: {methodColors[entry.request.method]}">
							{entry.request.method.toUpperCase()}
						</div>
						<div class="history-url">{entry.request.url}</div>
						<div class="history-status" class:success={entry.response.status < 400} class:error={entry.response.status >= 400}>
							{entry.response.status}
						</div>
						<div class="history-time">{entry.response.elapsed_ms}ms</div>
						<div class="history-timestamp">{new Date(entry.timestamp).toLocaleString()}</div>
						<div class="history-glow"></div>
					</button>
				{/each}
				{#if history.length === 0}
					<div class="empty-state large">
						<span class="empty-icon">📜</span>
						<span class="empty-text">No request history</span>
						<span class="empty-hint">Send a request to start building history</span>
					</div>
				{/if}
			</div>
		</div>

	{:else if activeTab === 'environments'}
		<div class="environments-section">
			<div class="panel-glow"></div>
			<div class="panel-border"></div>
			<div class="section-header">
				<span class="section-title">ENVIRONMENTS</span>
			</div>
			<div class="environments-list">
				<button
					class="env-item"
					class:active={activeEnvironment === null}
					on:click={() => setActiveEnv(null)}
				>
					<div class="env-info">
						<span class="env-icon">🚫</span>
						<span class="env-name">No Environment</span>
					</div>
					{#if activeEnvironment === null}
						<span class="env-active-badge">ACTIVE</span>
					{/if}
					<div class="env-glow"></div>
				</button>
				{#each environments as env, i}
					<button
						class="env-item"
						class:active={activeEnvironment?.id === env.id}
						on:click={() => setActiveEnv(env)}
						style="--item-index: {i}"
					>
						<div class="env-info">
							<span class="env-icon">🌐</span>
							<span class="env-name">{env.name}</span>
						</div>
						<div class="env-meta">
							<span class="var-count">{env.variables.length} variables</span>
							{#if activeEnvironment?.id === env.id}
								<span class="env-active-badge">ACTIVE</span>
							{/if}
						</div>
						<div class="env-glow"></div>
					</button>
				{/each}
				{#if environments.length === 0}
					<div class="empty-state large">
						<span class="empty-icon">🌐</span>
						<span class="empty-text">No environments configured</span>
					</div>
				{/if}
			</div>
		</div>
	{/if}
</div>

<style>
	/* Base Page */
	.ghostapi-page {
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
			linear-gradient(90deg, transparent 98%, rgba(0, 255, 255, 0.02) 100%),
			linear-gradient(0deg, transparent 98%, rgba(0, 255, 255, 0.02) 100%);
		background-size: 50px 50px;
	}

	.data-streams {
		position: absolute;
		inset: 0;
		overflow: hidden;
	}

	.data-stream {
		position: absolute;
		width: 2px;
		height: 100px;
		background: linear-gradient(180deg, transparent, #00ffff, transparent);
		left: calc(var(--stream-index) * 12.5% + 6%);
		animation: streamFall 3s linear infinite;
		animation-delay: calc(var(--stream-index) * 0.4s);
		opacity: 0.3;
	}

	@keyframes streamFall {
		0% { top: -100px; opacity: 0; }
		10% { opacity: 0.3; }
		90% { opacity: 0.3; }
		100% { top: 100%; opacity: 0; }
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
		justify-content: space-between;
		padding: 1rem 1.5rem;
	}

	.header-border {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.3), rgba(255, 0, 255, 0.3), transparent);
	}

	.header-left {
		display: flex;
		align-items: center;
		gap: 1.5rem;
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

	.back-arrow {
		font-size: 1rem;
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

	.header-right {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.env-badge {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(255, 0, 255, 0.1);
		border: 1px solid rgba(255, 0, 255, 0.3);
		border-radius: 20px;
		position: relative;
	}

	.env-icon {
		font-size: 0.9rem;
	}

	.env-name {
		font-size: 0.75rem;
		letter-spacing: 1px;
		color: #ff00ff;
	}

	.env-pulse {
		position: absolute;
		right: 10px;
		width: 8px;
		height: 8px;
		background: #ff00ff;
		border-radius: 50%;
		animation: pulse 2s ease-in-out infinite;
	}

	.status-badge {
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
		animation: pulse 2s ease-in-out infinite;
		box-shadow: 0 0 10px #00ff88;
	}

	@keyframes pulse {
		0%, 100% { opacity: 1; transform: scale(1); }
		50% { opacity: 0.5; transform: scale(1.1); }
	}

	.status-text {
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #00ff88;
	}

	/* Error Banner */
	.error-banner {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.75rem 1.5rem;
		margin: 1rem 1.5rem 0;
		background: rgba(255, 50, 50, 0.1);
		border: 1px solid rgba(255, 50, 50, 0.3);
		border-radius: 8px;
		animation: errorSlide 0.3s ease-out;
	}

	@keyframes errorSlide {
		from { opacity: 0; transform: translateY(-10px); }
		to { opacity: 1; transform: translateY(0); }
	}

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

	.error-icon {
		font-size: 1.2rem;
	}

	.error-text {
		flex: 1;
		color: #ff6b6b;
		font-size: 0.85rem;
	}

	.error-close {
		background: transparent;
		border: none;
		color: #ff6b6b;
		font-size: 1.2rem;
		cursor: pointer;
		padding: 0.25rem;
		opacity: 0.7;
		transition: opacity 0.2s;
	}

	.error-close:hover {
		opacity: 1;
	}

	/* Main Tabs */
	.main-tabs {
		display: flex;
		gap: 0.5rem;
		padding: 1rem 1.5rem;
	}

	.cyber-tab {
		position: relative;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1.25rem;
		background: rgba(15, 15, 25, 0.8);
		border: 1px solid rgba(0, 255, 255, 0.2);
		border-radius: 8px 8px 0 0;
		color: #666;
		font-family: inherit;
		font-size: 0.75rem;
		font-weight: 600;
		letter-spacing: 2px;
		cursor: pointer;
		transition: all 0.3s ease;
		overflow: hidden;
	}

	.cyber-tab:hover {
		background: rgba(0, 255, 255, 0.05);
		color: #888;
	}

	.cyber-tab.active {
		background: rgba(0, 255, 255, 0.1);
		border-color: #00ffff;
		border-bottom-color: transparent;
		color: #00ffff;
		text-shadow: 0 0 10px #00ffff;
	}

	.cyber-tab.active .tab-glow {
		opacity: 1;
	}

	.tab-icon {
		font-size: 1rem;
	}

	.tab-badge {
		padding: 0.15rem 0.4rem;
		background: rgba(255, 0, 255, 0.2);
		border-radius: 10px;
		font-size: 0.65rem;
		color: #ff00ff;
	}

	.tab-glow {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg, transparent, #00ffff, transparent);
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	/* Request Builder */
	.request-builder {
		padding: 0 1.5rem;
		position: relative;
		z-index: 10;
	}

	/* URL Bar */
	.url-bar {
		position: relative;
		display: flex;
		gap: 0.5rem;
		padding: 1rem;
		background: rgba(10, 10, 20, 0.9);
		border: 1px solid rgba(0, 255, 255, 0.2);
		border-radius: 12px;
		margin-bottom: 1rem;
	}

	.url-glow {
		position: absolute;
		inset: -1px;
		border-radius: 12px;
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.1), rgba(255, 0, 255, 0.1));
		filter: blur(10px);
		z-index: -1;
	}

	.method-select-wrapper {
		position: relative;
	}

	.method-select {
		padding: 0.75rem 1rem;
		padding-right: 2rem;
		background: rgba(0, 0, 0, 0.4);
		border: 2px solid var(--method-color);
		border-radius: 8px;
		color: var(--method-color);
		font-family: inherit;
		font-size: 0.85rem;
		font-weight: 700;
		letter-spacing: 1px;
		cursor: pointer;
		transition: all 0.3s ease;
		box-shadow: 0 0 15px var(--method-glow);
		appearance: none;
	}

	.method-select:hover {
		box-shadow: 0 0 25px var(--method-glow);
	}

	.method-select option {
		background: #0a0a15;
		color: #fff;
	}

	.method-indicator {
		position: absolute;
		right: 10px;
		top: 50%;
		transform: translateY(-50%);
		width: 8px;
		height: 8px;
		border-radius: 50%;
		pointer-events: none;
		box-shadow: 0 0 10px currentColor;
	}

	.url-input-wrapper {
		flex: 1;
		position: relative;
		display: flex;
		align-items: center;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(0, 255, 255, 0.2);
		border-radius: 8px;
		overflow: hidden;
	}

	.url-prefix {
		padding: 0 0.75rem;
		color: #444;
		font-size: 0.85rem;
		border-right: 1px solid rgba(0, 255, 255, 0.1);
	}

	.url-input {
		flex: 1;
		padding: 0.75rem;
		background: transparent;
		border: none;
		color: #00ffff;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.9rem;
		outline: none;
	}

	.url-input::placeholder {
		color: #444;
	}

	.url-input-wrapper:focus-within {
		border-color: #00ffff;
		box-shadow: 0 0 20px rgba(0, 255, 255, 0.2);
	}

	.url-scanner {
		position: absolute;
		top: 0;
		left: 0;
		width: 100px;
		height: 100%;
		background: linear-gradient(90deg, transparent, rgba(0, 255, 255, 0.1), transparent);
		animation: urlScan 4s ease-in-out infinite;
	}

	@keyframes urlScan {
		0%, 100% { transform: translateX(-100px); }
		50% { transform: translateX(calc(100% + 100px)); }
	}

	.send-btn {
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

	.send-btn:hover:not(:disabled) {
		background: linear-gradient(135deg, rgba(0, 255, 255, 0.3), rgba(255, 0, 255, 0.3));
		box-shadow: 0 0 30px rgba(0, 255, 255, 0.5), inset 0 0 30px rgba(0, 255, 255, 0.1);
		transform: translateY(-2px);
	}

	.send-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.send-icon {
		font-size: 1rem;
	}

	.send-spinner {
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

	.send-glow {
		position: absolute;
		top: 0;
		left: -100%;
		width: 100%;
		height: 100%;
		background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.3), transparent);
		transition: left 0.5s ease;
	}

	.send-btn:hover:not(:disabled) .send-glow {
		left: 100%;
	}

	/* Sub Tabs */
	.sub-tabs {
		display: flex;
		gap: 0.25rem;
		margin-bottom: 0;
	}

	.sub-tab {
		padding: 0.6rem 1rem;
		background: transparent;
		border: none;
		border-bottom: 2px solid transparent;
		color: #555;
		font-family: inherit;
		font-size: 0.7rem;
		font-weight: 600;
		letter-spacing: 2px;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.sub-tab:hover {
		color: #888;
	}

	.sub-tab.active {
		color: #ff00ff;
		border-bottom-color: #ff00ff;
		text-shadow: 0 0 10px #ff00ff;
	}

	.sub-badge {
		margin-left: 0.3rem;
		padding: 0.1rem 0.3rem;
		background: rgba(255, 0, 255, 0.2);
		border-radius: 8px;
		font-size: 0.6rem;
		color: #ff00ff;
	}

	/* Request Panel */
	.request-panel {
		position: relative;
		background: rgba(10, 10, 20, 0.9);
		border: 1px solid rgba(0, 255, 255, 0.15);
		border-top: none;
		border-radius: 0 0 12px 12px;
		padding: 1.25rem;
		min-height: 250px;
	}

	.panel-glow {
		position: absolute;
		inset: -1px;
		border-radius: 0 0 12px 12px;
		background: linear-gradient(180deg, transparent, rgba(0, 255, 255, 0.05));
		pointer-events: none;
	}

	.panel-border {
		position: absolute;
		inset: 0;
		border-radius: 0 0 12px 12px;
		padding: 1px;
		background: linear-gradient(180deg, rgba(255, 0, 255, 0.2), rgba(0, 255, 255, 0.2));
		-webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
		-webkit-mask-composite: xor;
		mask-composite: exclude;
		pointer-events: none;
		opacity: 0.5;
	}

	/* Section Header */
	.section-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		margin-bottom: 1rem;
		padding-bottom: 0.75rem;
		border-bottom: 1px solid rgba(0, 255, 255, 0.1);
	}

	.section-title {
		font-size: 0.75rem;
		font-weight: 700;
		letter-spacing: 3px;
		color: #00ffff;
		text-shadow: 0 0 10px rgba(0, 255, 255, 0.5);
	}

	.add-btn {
		padding: 0.4rem 0.75rem;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 6px;
		color: #00ff88;
		font-family: inherit;
		font-size: 0.7rem;
		font-weight: 600;
		letter-spacing: 1px;
		cursor: pointer;
		transition: all 0.3s ease;
	}

	.add-btn:hover {
		background: rgba(0, 255, 136, 0.2);
		border-color: #00ff88;
		box-shadow: 0 0 15px rgba(0, 255, 136, 0.3);
	}

	/* Param Rows */
	.params-list,
	.headers-list {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.param-row {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 8px;
		animation: rowFadeIn 0.3s ease-out forwards;
		animation-delay: calc(var(--row-index) * 0.05s);
		opacity: 0;
	}

	@keyframes rowFadeIn {
		from { opacity: 0; transform: translateX(-10px); }
		to { opacity: 1; transform: translateX(0); }
	}

	.cyber-checkbox {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		cursor: pointer;
	}

	.cyber-checkbox input {
		position: absolute;
		opacity: 0;
		width: 100%;
		height: 100%;
		cursor: pointer;
	}

	.checkbox-mark {
		width: 18px;
		height: 18px;
		border: 2px solid rgba(0, 255, 255, 0.3);
		border-radius: 4px;
		transition: all 0.2s ease;
	}

	.cyber-checkbox input:checked + .checkbox-mark {
		background: #00ffff;
		border-color: #00ffff;
		box-shadow: 0 0 10px #00ffff;
	}

	.cyber-checkbox input:checked + .checkbox-mark::after {
		content: '✓';
		display: flex;
		align-items: center;
		justify-content: center;
		color: #0a0a0f;
		font-size: 0.7rem;
		font-weight: bold;
	}

	.cyber-input {
		padding: 0.5rem 0.75rem;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(0, 255, 255, 0.15);
		border-radius: 6px;
		color: #e0e0e0;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.85rem;
		outline: none;
		transition: all 0.2s ease;
	}

	.cyber-input:focus {
		border-color: #00ffff;
		box-shadow: 0 0 10px rgba(0, 255, 255, 0.2);
	}

	.cyber-input::placeholder {
		color: #444;
	}

	.key-input {
		flex: 1;
		max-width: 200px;
	}

	.value-input {
		flex: 2;
	}

	.param-separator {
		color: #444;
		font-weight: bold;
	}

	.remove-btn {
		width: 28px;
		height: 28px;
		background: rgba(255, 50, 50, 0.1);
		border: 1px solid rgba(255, 50, 50, 0.3);
		border-radius: 6px;
		color: #ff6b6b;
		font-size: 1.2rem;
		cursor: pointer;
		transition: all 0.2s ease;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.remove-btn:hover {
		background: rgba(255, 50, 50, 0.2);
		border-color: #ff6b6b;
		box-shadow: 0 0 10px rgba(255, 50, 50, 0.3);
	}

	/* Empty State */
	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
		padding: 2rem;
		text-align: center;
	}

	.empty-state.large {
		padding: 4rem 2rem;
	}

	.empty-icon {
		font-size: 2.5rem;
		opacity: 0.3;
	}

	.empty-text {
		font-size: 0.85rem;
		letter-spacing: 2px;
		color: #555;
	}

	.empty-hint {
		font-size: 0.75rem;
		color: #444;
	}

	/* Body Section */
	.body-type-select,
	.auth-type-select {
		display: flex;
	}

	.cyber-select {
		padding: 0.5rem 1rem;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid rgba(255, 0, 255, 0.3);
		border-radius: 6px;
		color: #ff00ff;
		font-family: inherit;
		font-size: 0.75rem;
		letter-spacing: 1px;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.cyber-select:hover {
		border-color: #ff00ff;
		box-shadow: 0 0 10px rgba(255, 0, 255, 0.2);
	}

	.cyber-select option {
		background: #0a0a15;
		color: #fff;
	}

	.body-editor-wrapper {
		position: relative;
		border: 1px solid rgba(0, 255, 255, 0.15);
		border-radius: 8px;
		overflow: hidden;
		margin-top: 1rem;
	}

	.editor-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 0.5rem 1rem;
		background: rgba(0, 0, 0, 0.4);
		border-bottom: 1px solid rgba(0, 255, 255, 0.1);
	}

	.editor-lang {
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #00ffff;
	}

	.format-btn {
		padding: 0.25rem 0.5rem;
		background: transparent;
		border: 1px solid rgba(0, 255, 255, 0.3);
		border-radius: 4px;
		color: #00ffff;
		font-family: inherit;
		font-size: 0.6rem;
		letter-spacing: 1px;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.format-btn:hover {
		background: rgba(0, 255, 255, 0.1);
	}

	.body-editor {
		width: 100%;
		min-height: 200px;
		padding: 1rem;
		background: rgba(0, 0, 0, 0.3);
		border: none;
		color: #00ff88;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.85rem;
		line-height: 1.5;
		resize: vertical;
		outline: none;
	}

	.body-editor::placeholder {
		color: #444;
	}

	.editor-glow {
		position: absolute;
		inset: 0;
		border-radius: 8px;
		box-shadow: inset 0 0 30px rgba(0, 255, 255, 0.05);
		pointer-events: none;
	}

	/* Auth Section */
	.auth-fields {
		display: flex;
		flex-direction: column;
		gap: 1rem;
		margin-top: 1rem;
	}

	.auth-field {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.field-label {
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #666;
	}

	/* Code Section */
	.code-controls {
		display: flex;
		gap: 0.5rem;
	}

	.copy-btn {
		padding: 0.4rem 0.75rem;
		background: rgba(0, 255, 255, 0.1);
		border: 1px solid rgba(0, 255, 255, 0.3);
		border-radius: 6px;
		color: #00ffff;
		font-family: inherit;
		font-size: 0.7rem;
		letter-spacing: 1px;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.copy-btn:hover {
		background: rgba(0, 255, 255, 0.2);
		box-shadow: 0 0 10px rgba(0, 255, 255, 0.3);
	}

	.copy-btn.floating {
		position: absolute;
		top: 0.75rem;
		right: 0.75rem;
		z-index: 10;
	}

	.code-output-wrapper {
		position: relative;
		border: 1px solid rgba(0, 255, 255, 0.15);
		border-radius: 8px;
		overflow: hidden;
		margin-top: 1rem;
	}

	.code-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 0.5rem 1rem;
		background: rgba(0, 0, 0, 0.5);
		border-bottom: 1px solid rgba(0, 255, 255, 0.1);
	}

	.code-lang {
		font-size: 0.65rem;
		letter-spacing: 2px;
		color: #888;
	}

	.code-dots {
		display: flex;
		gap: 0.4rem;
	}

	.code-dots .dot {
		width: 10px;
		height: 10px;
		border-radius: 50%;
	}

	.code-dots .red { background: #ff5f56; }
	.code-dots .yellow { background: #ffbd2e; }
	.code-dots .green { background: #27ca40; }

	.code-output {
		padding: 1rem;
		margin: 0;
		background: rgba(0, 0, 0, 0.3);
		color: #00ff88;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.8rem;
		line-height: 1.6;
		overflow-x: auto;
		white-space: pre-wrap;
		max-height: 300px;
	}

	.code-glow {
		position: absolute;
		inset: 0;
		box-shadow: inset 0 0 30px rgba(0, 255, 136, 0.05);
		pointer-events: none;
	}

	/* Response Section */
	.response-section {
		position: relative;
		margin: 1.5rem 1.5rem 1.5rem;
		background: rgba(10, 10, 20, 0.9);
		border: 1px solid rgba(255, 0, 255, 0.2);
		border-radius: 12px;
		overflow: hidden;
	}

	.response-glow {
		position: absolute;
		inset: -1px;
		border-radius: 12px;
		background: linear-gradient(135deg, rgba(255, 0, 255, 0.1), rgba(0, 255, 255, 0.1));
		filter: blur(15px);
		z-index: -1;
	}

	.response-border {
		position: absolute;
		inset: 0;
		border-radius: 12px;
		padding: 1px;
		background: linear-gradient(135deg, rgba(255, 0, 255, 0.4), rgba(0, 255, 255, 0.4));
		-webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
		-webkit-mask-composite: xor;
		mask-composite: exclude;
		pointer-events: none;
	}

	.response-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: 1rem 1.25rem;
		border-bottom: 1px solid rgba(255, 0, 255, 0.1);
	}

	.response-status {
		display: flex;
		align-items: baseline;
		gap: 0.5rem;
	}

	.response-status .status-code {
		font-size: 1.5rem;
		font-weight: 900;
		letter-spacing: 2px;
	}

	.response-status .status-text {
		font-size: 0.85rem;
		letter-spacing: 1px;
	}

	.response-status.success {
		color: #00ff88;
		text-shadow: 0 0 15px rgba(0, 255, 136, 0.5);
	}

	.response-status.error {
		color: #ff4466;
		text-shadow: 0 0 15px rgba(255, 68, 102, 0.5);
	}

	.response-meta {
		display: flex;
		gap: 1.5rem;
	}

	.meta-item {
		display: flex;
		align-items: center;
		gap: 0.4rem;
	}

	.meta-icon {
		font-size: 0.9rem;
	}

	.meta-value {
		font-size: 0.85rem;
		color: #888;
		font-family: 'Share Tech Mono', monospace;
	}

	/* Response Tabs */
	.response-tabs {
		display: flex;
		gap: 0.25rem;
		padding: 0.5rem 1rem;
		border-bottom: 1px solid rgba(255, 0, 255, 0.1);
	}

	.resp-tab {
		padding: 0.5rem 1rem;
		background: transparent;
		border: none;
		border-bottom: 2px solid transparent;
		color: #555;
		font-family: inherit;
		font-size: 0.7rem;
		font-weight: 600;
		letter-spacing: 2px;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.resp-tab:hover {
		color: #888;
	}

	.resp-tab.active {
		color: #ff00ff;
		border-bottom-color: #ff00ff;
		text-shadow: 0 0 10px #ff00ff;
	}

	.resp-badge {
		margin-left: 0.3rem;
		padding: 0.1rem 0.35rem;
		background: rgba(255, 0, 255, 0.2);
		border-radius: 8px;
		font-size: 0.6rem;
	}

	.resp-badge.success {
		background: rgba(0, 255, 136, 0.2);
		color: #00ff88;
	}

	.resp-badge.error {
		background: rgba(255, 68, 102, 0.2);
		color: #ff4466;
	}

	/* Response Content */
	.response-content {
		padding: 1rem;
		max-height: 400px;
		overflow: auto;
	}

	.response-body-wrapper {
		position: relative;
	}

	.response-body {
		margin: 0;
		padding: 1rem;
		background: rgba(0, 0, 0, 0.3);
		border-radius: 8px;
		color: #00ff88;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.8rem;
		line-height: 1.5;
		white-space: pre-wrap;
		overflow-x: auto;
	}

	.response-headers-list,
	.response-cookies-list {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.response-header-item,
	.response-cookie-item {
		display: flex;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 6px;
		animation: itemFadeIn 0.3s ease-out forwards;
		animation-delay: calc(var(--item-index) * 0.03s);
		opacity: 0;
	}

	@keyframes itemFadeIn {
		from { opacity: 0; transform: translateX(-5px); }
		to { opacity: 1; transform: translateX(0); }
	}

	.header-key,
	.cookie-name {
		font-weight: 600;
		color: #00ffff;
		font-size: 0.8rem;
	}

	.header-separator,
	.cookie-separator {
		color: #444;
	}

	.header-value,
	.cookie-value {
		color: #888;
		font-family: 'Share Tech Mono', monospace;
		font-size: 0.8rem;
	}

	/* Tests */
	.tests-list {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.test-item {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		padding: 0.6rem 1rem;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 6px;
		animation: itemFadeIn 0.3s ease-out forwards;
		animation-delay: calc(var(--item-index) * 0.05s);
		opacity: 0;
	}

	.test-item.passed {
		border-left: 3px solid #00ff88;
	}

	.test-item.failed {
		border-left: 3px solid #ff4466;
	}

	.test-status {
		font-size: 1rem;
		font-weight: bold;
	}

	.test-item.passed .test-status {
		color: #00ff88;
		text-shadow: 0 0 10px #00ff88;
	}

	.test-item.failed .test-status {
		color: #ff4466;
		text-shadow: 0 0 10px #ff4466;
	}

	.test-name {
		font-size: 0.85rem;
		color: #e0e0e0;
	}

	/* History Section */
	.history-section,
	.environments-section {
		position: relative;
		margin: 0 1.5rem 1.5rem;
		padding: 1.25rem;
		background: rgba(10, 10, 20, 0.9);
		border: 1px solid rgba(0, 255, 255, 0.15);
		border-radius: 12px;
	}

	.history-list {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.history-item {
		position: relative;
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 8px;
		cursor: pointer;
		font-family: inherit;
		text-align: left;
		color: inherit;
		transition: all 0.3s ease;
		animation: itemFadeIn 0.3s ease-out forwards;
		animation-delay: calc(var(--item-index) * 0.03s);
		opacity: 0;
		overflow: hidden;
	}

	.history-item:hover {
		border-color: rgba(0, 255, 255, 0.3);
		background: rgba(0, 255, 255, 0.05);
	}

	.history-item:hover .history-glow {
		opacity: 1;
	}

	.history-glow {
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 3px;
		background: linear-gradient(180deg, #00ffff, #ff00ff);
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	.history-method {
		padding: 0.3rem 0.6rem;
		background: rgba(0, 0, 0, 0.4);
		border: 1px solid var(--method-color);
		border-radius: 4px;
		color: var(--method-color);
		font-size: 0.7rem;
		font-weight: 700;
		letter-spacing: 1px;
		min-width: 60px;
		text-align: center;
	}

	.history-url {
		flex: 1;
		color: #888;
		font-size: 0.85rem;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.history-status {
		padding: 0.2rem 0.5rem;
		border-radius: 4px;
		font-size: 0.75rem;
		font-weight: 600;
	}

	.history-status.success {
		background: rgba(0, 255, 136, 0.1);
		color: #00ff88;
	}

	.history-status.error {
		background: rgba(255, 68, 102, 0.1);
		color: #ff4466;
	}

	.history-time {
		color: #555;
		font-size: 0.75rem;
		font-family: 'Share Tech Mono', monospace;
	}

	.history-timestamp {
		color: #444;
		font-size: 0.7rem;
	}

	.danger-btn {
		padding: 0.4rem 0.75rem;
		background: rgba(255, 50, 50, 0.1);
		border: 1px solid rgba(255, 50, 50, 0.3);
		border-radius: 6px;
		color: #ff6b6b;
		font-family: inherit;
		font-size: 0.7rem;
		letter-spacing: 1px;
		cursor: pointer;
		transition: all 0.3s ease;
	}

	.danger-btn:hover {
		background: rgba(255, 50, 50, 0.2);
		border-color: #ff6b6b;
		box-shadow: 0 0 15px rgba(255, 50, 50, 0.3);
	}

	/* Environments */
	.environments-list {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.env-item {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(255, 255, 255, 0.05);
		border-radius: 8px;
		cursor: pointer;
		font-family: inherit;
		text-align: left;
		color: inherit;
		transition: all 0.3s ease;
		overflow: hidden;
	}

	.env-item:hover {
		border-color: rgba(255, 0, 255, 0.3);
		background: rgba(255, 0, 255, 0.05);
	}

	.env-item:hover .env-glow {
		opacity: 1;
	}

	.env-item.active {
		border-color: #ff00ff;
		background: rgba(255, 0, 255, 0.1);
	}

	.env-glow {
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 3px;
		background: #ff00ff;
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	.env-item.active .env-glow {
		opacity: 1;
		box-shadow: 0 0 10px #ff00ff;
	}

	.env-info {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.env-info .env-icon {
		font-size: 1.2rem;
	}

	.env-info .env-name {
		font-size: 0.9rem;
		color: #e0e0e0;
	}

	.env-meta {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.var-count {
		font-size: 0.75rem;
		color: #555;
	}

	.env-active-badge {
		padding: 0.2rem 0.5rem;
		background: rgba(255, 0, 255, 0.2);
		border-radius: 4px;
		font-size: 0.6rem;
		font-weight: 600;
		letter-spacing: 1px;
		color: #ff00ff;
	}

	/* Responsive */
	@media (max-width: 768px) {
		.header-content {
			flex-direction: column;
			gap: 1rem;
			align-items: flex-start;
		}

		.header-right {
			width: 100%;
			justify-content: flex-end;
		}

		.url-bar {
			flex-direction: column;
		}

		.method-select-wrapper,
		.url-input-wrapper,
		.send-btn {
			width: 100%;
		}

		.param-row {
			flex-wrap: wrap;
		}

		.key-input,
		.value-input {
			max-width: none;
			flex: 1 1 100%;
		}

		.history-item {
			flex-wrap: wrap;
		}

		.history-url {
			order: 5;
			flex: 1 1 100%;
			margin-top: 0.5rem;
		}

		.main-tabs {
			flex-wrap: wrap;
		}
	}
</style>
