<script lang="ts">
	import { createEventDispatcher, onMount, onDestroy } from 'svelte';
	import {
		Eye, EyeOff, RefreshCw, Play, Pause, Trash2,
		FileEdit, FilePlus, FileX, Folder, Clock
	} from 'lucide-svelte';
	import { invoke } from '@tauri-apps/api/core';

	export let watchPath = '';
	export let compact = false;

	const dispatch = createEventDispatcher();

	interface WatchEvent {
		path: string;
		event_type: 'created' | 'modified' | 'deleted' | 'renamed';
		is_dir: boolean;
		timestamp: string;
	}

	interface WatchStatus {
		active: boolean;
		watching_path: string | null;
		events_pending: number;
		last_event: string | null;
	}

	let status: WatchStatus = {
		active: false,
		watching_path: null,
		events_pending: 0,
		last_event: null
	};
	let events: WatchEvent[] = [];
	let loading = false;
	let error = '';
	let pollInterval: ReturnType<typeof setInterval> | null = null;

	onMount(() => {
		checkStatus();
		// Poll for status and events every 2 seconds when active
		pollInterval = setInterval(() => {
			if (status.active) {
				fetchEvents();
			}
		}, 2000);
	});

	onDestroy(() => {
		if (pollInterval) {
			clearInterval(pollInterval);
		}
	});

	async function checkStatus() {
		try {
			status = await invoke<WatchStatus>('get_watch_status');
		} catch (e) {
			console.error('Failed to get watch status:', e);
		}
	}

	async function startWatch() {
		if (!watchPath) {
			error = 'No path specified';
			return;
		}

		loading = true;
		error = '';

		try {
			await invoke('start_watch', { path: watchPath });
			await checkStatus();
			events = [];
		} catch (e) {
			error = String(e);
		} finally {
			loading = false;
		}
	}

	async function stopWatch() {
		loading = true;
		error = '';

		try {
			await invoke('stop_watch');
			await checkStatus();
		} catch (e) {
			error = String(e);
		} finally {
			loading = false;
		}
	}

	async function fetchEvents() {
		try {
			const newEvents = await invoke<WatchEvent[]>('get_watch_events');
			if (newEvents.length > 0) {
				events = [...newEvents, ...events].slice(0, 50); // Keep last 50 events
				dispatch('events', { events: newEvents });
			}
		} catch (e) {
			console.error('Failed to fetch events:', e);
		}
	}

	function clearEvents() {
		events = [];
	}

	function getEventIcon(event: WatchEvent) {
		if (event.is_dir) return Folder;
		switch (event.event_type) {
			case 'created': return FilePlus;
			case 'modified': return FileEdit;
			case 'deleted': return FileX;
			default: return FileEdit;
		}
	}

	function getEventColor(event: WatchEvent): string {
		switch (event.event_type) {
			case 'created': return 'var(--neon-green)';
			case 'modified': return 'var(--neon-yellow)';
			case 'deleted': return '#ff6666';
			default: return '#888';
		}
	}

	function formatPath(fullPath: string): string {
		// Show just the filename or last part of the path
		return fullPath.split(/[\\/]/).pop() || fullPath;
	}
</script>

<div class="watch-panel" class:compact>
	<div class="panel-header">
		<div class="header-left">
			{#if status.active}
				<Eye size={16} class="icon active" />
			{:else}
				<EyeOff size={16} class="icon" />
			{/if}
			<span class="title">Watch Mode</span>
			{#if status.active}
				<span class="status-badge active">Active</span>
			{:else}
				<span class="status-badge">Inactive</span>
			{/if}
		</div>
		<div class="header-right">
			{#if status.active}
				<button class="control-btn" on:click={stopWatch} disabled={loading} title="Stop watching">
					<Pause size={14} />
				</button>
			{:else}
				<button class="control-btn start" on:click={startWatch} disabled={loading || !watchPath} title="Start watching">
					<Play size={14} />
				</button>
			{/if}
			{#if events.length > 0}
				<button class="control-btn" on:click={clearEvents} title="Clear events">
					<Trash2 size={14} />
				</button>
			{/if}
			<button class="control-btn" on:click={fetchEvents} disabled={!status.active} title="Refresh events">
				<RefreshCw size={14} class={loading ? 'animate-spin' : ''} />
			</button>
		</div>
	</div>

	{#if error}
		<div class="error-message">
			{error}
		</div>
	{/if}

	{#if status.active && status.watching_path}
		<div class="watch-info">
			<span class="watching-label">Watching:</span>
			<span class="watching-path">{status.watching_path}</span>
		</div>
	{/if}

	<div class="events-list">
		{#if events.length === 0}
			<div class="empty-state">
				{#if status.active}
					<Clock size={20} />
					<span>Waiting for file changes...</span>
				{:else}
					<EyeOff size={20} />
					<span>Start watching to detect changes</span>
				{/if}
			</div>
		{:else}
			{#each events as event}
				<div class="event-item" style="--event-color: {getEventColor(event)}">
					<svelte:component this={getEventIcon(event)} size={14} class="event-icon" />
					<span class="event-type">{event.event_type}</span>
					<span class="event-path" title={event.path}>{formatPath(event.path)}</span>
					<span class="event-time">{event.timestamp.split(' ')[1]}</span>
				</div>
			{/each}
		{/if}
	</div>
</div>

<style>
	.watch-panel {
		background: rgba(26, 26, 37, 0.95);
		border: 1px solid var(--dark-600);
		border-radius: 8px;
		overflow: hidden;
	}

	.watch-panel.compact {
		max-height: 200px;
	}

	.panel-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.625rem 0.875rem;
		background: rgba(18, 18, 26, 0.8);
		border-bottom: 1px solid var(--dark-600);
	}

	.header-left {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.header-right {
		display: flex;
		align-items: center;
		gap: 0.375rem;
	}

	:global(.icon) {
		color: #666;
	}

	:global(.icon.active) {
		color: var(--neon-green);
	}

	.title {
		font-size: 0.8125rem;
		font-weight: 600;
		color: #888;
	}

	.status-badge {
		padding: 0.125rem 0.375rem;
		border-radius: 3px;
		font-size: 0.6875rem;
		font-weight: 500;
		background: rgba(136, 136, 136, 0.15);
		color: #666;
	}

	.status-badge.active {
		background: rgba(0, 255, 136, 0.15);
		color: var(--neon-green);
	}

	.control-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 26px;
		height: 26px;
		background: var(--dark-700);
		border: 1px solid var(--dark-500);
		border-radius: 4px;
		color: #888;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.control-btn:hover:not(:disabled) {
		color: var(--neon-cyan);
		border-color: var(--neon-cyan);
	}

	.control-btn:disabled {
		opacity: 0.5;
		cursor: not-allowed;
	}

	.control-btn.start:hover:not(:disabled) {
		color: var(--neon-green);
		border-color: var(--neon-green);
	}

	.error-message {
		padding: 0.5rem 0.875rem;
		background: rgba(255, 0, 0, 0.1);
		border-bottom: 1px solid rgba(255, 0, 0, 0.2);
		color: #ff6666;
		font-size: 0.75rem;
	}

	.watch-info {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.875rem;
		background: rgba(0, 255, 136, 0.05);
		border-bottom: 1px solid var(--dark-600);
		font-size: 0.75rem;
	}

	.watching-label {
		color: #666;
	}

	.watching-path {
		color: var(--neon-green);
		font-family: monospace;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.events-list {
		max-height: 150px;
		overflow-y: auto;
	}

	.compact .events-list {
		max-height: 100px;
	}

	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
		padding: 1.5rem;
		color: #555;
		font-size: 0.8125rem;
	}

	.event-item {
		display: grid;
		grid-template-columns: 20px 70px 1fr auto;
		gap: 0.5rem;
		align-items: center;
		padding: 0.375rem 0.875rem;
		border-bottom: 1px solid var(--dark-700);
		font-size: 0.75rem;
	}

	.event-item:hover {
		background: rgba(0, 255, 255, 0.03);
	}

	:global(.event-icon) {
		color: var(--event-color);
	}

	.event-type {
		color: var(--event-color);
		font-weight: 500;
		text-transform: uppercase;
		font-size: 0.6875rem;
	}

	.event-path {
		color: #b8b8b8;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}

	.event-time {
		color: #555;
		font-family: monospace;
		font-size: 0.6875rem;
	}

	:global(.animate-spin) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}
</style>
