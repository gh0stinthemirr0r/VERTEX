<script lang="ts">
	import { fade, fly } from 'svelte/transition';
	import { Server, ChevronDown, Check, Wifi, WifiOff, AlertCircle } from 'lucide-svelte';

	// Types
	interface Device {
		id: string;
		hostname: string;
		ip: string;
		model?: string;
		version?: string;
		status: 'connected' | 'disconnected' | 'warning' | 'connecting';
		haRole?: 'active' | 'passive' | 'standalone';
		lastSeen?: Date;
	}

	// Props
	interface Props {
		devices?: Device[];
		selected?: string[];
		multiSelect?: boolean;
		onSelect?: (deviceIds: string[]) => void;
	}

	let { devices = [], selected = [], multiSelect = false, onSelect }: Props = $props();

	// State
	let isOpen = $state(false);
	let searchQuery = $state('');

	// Computed
	let filteredDevices = $derived(() => {
		if (!searchQuery) return devices;
		const query = searchQuery.toLowerCase();
		return devices.filter(d =>
			d.hostname.toLowerCase().includes(query) ||
			d.ip.includes(query) ||
			(d.model && d.model.toLowerCase().includes(query))
		);
	});

	let selectedDevices = $derived(() => {
		return devices.filter(d => selected.includes(d.id));
	});

	let displayText = $derived(() => {
		if (selectedDevices().length === 0) return 'Select device...';
		if (selectedDevices().length === 1) return selectedDevices()[0].hostname;
		return `${selectedDevices().length} devices selected`;
	});

	// Functions
	function getStatusColor(status: string): string {
		switch (status) {
			case 'connected': return '#00ff88';
			case 'disconnected': return '#ff3366';
			case 'warning': return '#ff8800';
			case 'connecting': return '#00c8ff';
			default: return '#888888';
		}
	}

	function getStatusIcon(status: string) {
		switch (status) {
			case 'connected': return Wifi;
			case 'disconnected': return WifiOff;
			case 'warning': return AlertCircle;
			default: return Wifi;
		}
	}

	function toggleDevice(deviceId: string) {
		let newSelected: string[];

		if (multiSelect) {
			if (selected.includes(deviceId)) {
				newSelected = selected.filter(id => id !== deviceId);
			} else {
				newSelected = [...selected, deviceId];
			}
		} else {
			newSelected = [deviceId];
			isOpen = false;
		}

		onSelect?.(newSelected);
	}

	function selectAll() {
		onSelect?.(devices.map(d => d.id));
	}

	function clearSelection() {
		onSelect?.([]);
	}

	function handleClickOutside(event: MouseEvent) {
		const target = event.target as HTMLElement;
		if (!target.closest('.device-selector')) {
			isOpen = false;
		}
	}
</script>

<svelte:window onclick={handleClickOutside} />

<div class="device-selector">
	<button
		class="selector-trigger"
		class:open={isOpen}
		onclick={() => isOpen = !isOpen}
	>
		<div class="trigger-content">
			<Server size={16} />
			<span class="trigger-text">{displayText()}</span>
			{#if selectedDevices().length > 0}
				<div class="selected-indicators">
					{#each selectedDevices().slice(0, 3) as device}
						<span
							class="status-dot"
							style="background: {getStatusColor(device.status)}"
						></span>
					{/each}
					{#if selectedDevices().length > 3}
						<span class="more-indicator">+{selectedDevices().length - 3}</span>
					{/if}
				</div>
			{/if}
		</div>
		<ChevronDown size={16} class="chevron" />
	</button>

	{#if isOpen}
		<div class="dropdown" transition:fly={{ y: -10, duration: 150 }}>
			<!-- Search -->
			<div class="dropdown-search">
				<input
					type="text"
					placeholder="Search devices..."
					bind:value={searchQuery}
				/>
			</div>

			<!-- Multi-select actions -->
			{#if multiSelect}
				<div class="dropdown-actions">
					<button onclick={selectAll}>Select All</button>
					<button onclick={clearSelection}>Clear</button>
				</div>
			{/if}

			<!-- Device list -->
			<div class="dropdown-list">
				{#each filteredDevices() as device (device.id)}
					<button
						class="device-item"
						class:selected={selected.includes(device.id)}
						onclick={() => toggleDevice(device.id)}
					>
						<div class="device-status">
							<span
								class="status-indicator"
								class:pulse={device.status === 'connecting'}
								style="background: {getStatusColor(device.status)}"
							></span>
						</div>

						<div class="device-info">
							<div class="device-hostname">{device.hostname}</div>
							<div class="device-details">
								<span class="device-ip">{device.ip}</span>
								{#if device.model}
									<span class="device-model">{device.model}</span>
								{/if}
								{#if device.haRole && device.haRole !== 'standalone'}
									<span class="device-ha" class:active={device.haRole === 'active'}>
										{device.haRole.toUpperCase()}
									</span>
								{/if}
							</div>
						</div>

						{#if selected.includes(device.id)}
							<div class="check-mark">
								<Check size={14} />
							</div>
						{/if}
					</button>
				{/each}

				{#if filteredDevices().length === 0}
					<div class="no-devices">
						<WifiOff size={20} />
						<span>No devices found</span>
					</div>
				{/if}
			</div>

			<!-- Status legend -->
			<div class="dropdown-legend">
				<div class="legend-item">
					<span class="legend-dot" style="background: #00ff88"></span>
					<span>Connected</span>
				</div>
				<div class="legend-item">
					<span class="legend-dot" style="background: #ff8800"></span>
					<span>Warning</span>
				</div>
				<div class="legend-item">
					<span class="legend-dot" style="background: #ff3366"></span>
					<span>Disconnected</span>
				</div>
			</div>
		</div>
	{/if}
</div>

<style>
	.device-selector {
		position: relative;
		font-family: 'Inter', sans-serif;
	}

	.selector-trigger {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		padding: 0.5rem 0.75rem;
		background: rgba(10, 15, 30, 0.8);
		border: 1px solid rgba(0, 255, 136, 0.2);
		border-radius: 8px;
		color: white;
		cursor: pointer;
		min-width: 200px;
		transition: all 0.2s ease;
	}

	.selector-trigger:hover {
		border-color: rgba(0, 255, 136, 0.4);
		background: rgba(10, 15, 30, 0.9);
	}

	.selector-trigger.open {
		border-color: #00ff88;
		box-shadow: 0 0 15px rgba(0, 255, 136, 0.2);
	}

	.trigger-content {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.trigger-text {
		font-size: 0.875rem;
		color: rgba(255, 255, 255, 0.9);
	}

	.selected-indicators {
		display: flex;
		align-items: center;
		gap: 4px;
		margin-left: 0.5rem;
	}

	.status-dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
	}

	.more-indicator {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.selector-trigger :global(.chevron) {
		transition: transform 0.2s ease;
		color: rgba(255, 255, 255, 0.5);
	}

	.selector-trigger.open :global(.chevron) {
		transform: rotate(180deg);
	}

	/* Dropdown */
	.dropdown {
		position: absolute;
		top: calc(100% + 4px);
		left: 0;
		right: 0;
		min-width: 280px;
		background: rgba(10, 15, 30, 0.95);
		backdrop-filter: blur(20px);
		border: 1px solid rgba(0, 255, 136, 0.2);
		border-radius: 8px;
		overflow: hidden;
		z-index: 100;
		box-shadow: 0 10px 40px rgba(0, 0, 0, 0.5);
	}

	.dropdown-search {
		padding: 0.5rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.1);
	}

	.dropdown-search input {
		width: 100%;
		padding: 0.5rem 0.75rem;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 6px;
		color: white;
		font-size: 0.75rem;
		outline: none;
		transition: border-color 0.2s ease;
	}

	.dropdown-search input:focus {
		border-color: rgba(0, 255, 136, 0.4);
	}

	.dropdown-search input::placeholder {
		color: rgba(255, 255, 255, 0.3);
	}

	.dropdown-actions {
		display: flex;
		gap: 0.5rem;
		padding: 0.5rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.1);
	}

	.dropdown-actions button {
		flex: 1;
		padding: 0.375rem 0.5rem;
		background: transparent;
		border: 1px solid rgba(255, 255, 255, 0.2);
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.6);
		font-size: 0.625rem;
		font-weight: 600;
		text-transform: uppercase;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.dropdown-actions button:hover {
		border-color: #00ff88;
		color: #00ff88;
	}

	.dropdown-list {
		max-height: 250px;
		overflow-y: auto;
	}

	.dropdown-list::-webkit-scrollbar {
		width: 4px;
	}

	.dropdown-list::-webkit-scrollbar-track {
		background: rgba(0, 0, 0, 0.2);
	}

	.dropdown-list::-webkit-scrollbar-thumb {
		background: rgba(0, 255, 136, 0.3);
		border-radius: 2px;
	}

	/* Device item */
	.device-item {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		width: 100%;
		padding: 0.625rem 0.75rem;
		background: transparent;
		border: none;
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
		cursor: pointer;
		text-align: left;
		transition: background 0.15s ease;
	}

	.device-item:hover {
		background: rgba(0, 255, 136, 0.05);
	}

	.device-item.selected {
		background: rgba(0, 255, 136, 0.1);
	}

	.device-item:last-child {
		border-bottom: none;
	}

	.device-status {
		flex-shrink: 0;
	}

	.status-indicator {
		display: block;
		width: 10px;
		height: 10px;
		border-radius: 50%;
		box-shadow: 0 0 8px currentColor;
	}

	.status-indicator.pulse {
		animation: statusPulse 1.5s ease-in-out infinite;
	}

	@keyframes statusPulse {
		0%, 100% { opacity: 1; transform: scale(1); }
		50% { opacity: 0.5; transform: scale(0.8); }
	}

	.device-info {
		flex: 1;
		min-width: 0;
	}

	.device-hostname {
		font-size: 0.875rem;
		font-weight: 600;
		color: white;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.device-details {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-top: 2px;
	}

	.device-ip {
		font-size: 0.625rem;
		font-family: 'JetBrains Mono', monospace;
		color: rgba(255, 255, 255, 0.5);
	}

	.device-model {
		font-size: 0.625rem;
		color: rgba(0, 200, 255, 0.7);
	}

	.device-ha {
		font-size: 0.5rem;
		font-weight: 700;
		padding: 1px 4px;
		background: rgba(255, 255, 255, 0.1);
		border-radius: 3px;
		color: rgba(255, 255, 255, 0.5);
	}

	.device-ha.active {
		background: rgba(0, 255, 136, 0.2);
		color: #00ff88;
	}

	.check-mark {
		flex-shrink: 0;
		color: #00ff88;
	}

	.no-devices {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
		padding: 1.5rem;
		color: rgba(255, 255, 255, 0.3);
	}

	/* Legend */
	.dropdown-legend {
		display: flex;
		justify-content: center;
		gap: 1rem;
		padding: 0.5rem;
		border-top: 1px solid rgba(255, 255, 255, 0.1);
		background: rgba(0, 0, 0, 0.2);
	}

	.legend-item {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.5rem;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
	}

	.legend-dot {
		width: 6px;
		height: 6px;
		border-radius: 50%;
	}
</style>
