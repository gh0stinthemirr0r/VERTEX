<script lang="ts">
	import { fly } from 'svelte/transition';
	import { SCENARIO_CONFIGS } from '$lib/types/omnnis';
	import {
		ChevronDown,
		Activity,
		ShieldAlert,
		Zap,
		RefreshCw,
		Network
	} from 'lucide-svelte';

	interface Props {
		currentScenario: string;
		onSelect: (scenarioId: string) => void;
	}

	let { currentScenario, onSelect }: Props = $props();

	let isOpen = $state(false);

	const scenarios = SCENARIO_CONFIGS;

	let currentConfig = $derived(scenarios.find(s => s.id === currentScenario) || scenarios[0]);

	function getScenarioIcon(iconName: string) {
		switch (iconName) {
			case 'Activity': return Activity;
			case 'ShieldAlert': return ShieldAlert;
			case 'Zap': return Zap;
			case 'RefreshCw': return RefreshCw;
			case 'Network': return Network;
			default: return Activity;
		}
	}

	function selectScenario(id: string) {
		onSelect(id);
		isOpen = false;
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			isOpen = false;
		}
	}
</script>

<svelte:window on:keydown={handleKeydown} />

<div class="scenario-selector">
	<button
		class="selector-trigger"
		onclick={() => isOpen = !isOpen}
		aria-expanded={isOpen}
	>
		<svelte:component this={getScenarioIcon(currentConfig.icon)} size={18} />
		<span class="scenario-name">{currentConfig.name}</span>
		<ChevronDown size={16} class="chevron" style="transform: rotate({isOpen ? 180 : 0}deg)" />
	</button>

	{#if isOpen}
		<div
			class="dropdown"
			transition:fly={{ y: -10, duration: 150 }}
			role="listbox"
		>
			{#each scenarios as scenario}
				<button
					class="scenario-option"
					class:active={scenario.id === currentScenario}
					onclick={() => selectScenario(scenario.id)}
					role="option"
					aria-selected={scenario.id === currentScenario}
				>
					<svelte:component this={getScenarioIcon(scenario.icon)} size={18} />
					<div class="option-info">
						<span class="option-name">{scenario.name}</span>
						<span class="option-desc">{scenario.description}</span>
					</div>
				</button>
			{/each}
		</div>
	{/if}
</div>

{#if isOpen}
	<button class="backdrop" onclick={() => isOpen = false} aria-label="Close menu"></button>
{/if}

<style>
	.scenario-selector {
		position: relative;
		z-index: 50;
	}

	.selector-trigger {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(0, 229, 255, 0.1);
		border: 1px solid rgba(0, 229, 255, 0.3);
		border-radius: 8px;
		color: #00E5FF;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.selector-trigger:hover {
		background: rgba(0, 229, 255, 0.15);
		border-color: rgba(0, 229, 255, 0.5);
	}

	.scenario-name {
		font-size: 0.875rem;
		font-weight: 500;
	}

	.selector-trigger :global(.chevron) {
		transition: transform 0.2s ease;
		opacity: 0.7;
	}

	.dropdown {
		position: absolute;
		top: calc(100% + 0.5rem);
		left: 50%;
		transform: translateX(-50%);
		min-width: 320px;
		background: rgba(17, 24, 39, 0.95);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 12px;
		padding: 0.5rem;
		backdrop-filter: blur(20px);
		box-shadow: 0 20px 40px rgba(0, 0, 0, 0.5);
	}

	.scenario-option {
		display: flex;
		align-items: flex-start;
		gap: 0.75rem;
		width: 100%;
		padding: 0.75rem;
		background: transparent;
		border: none;
		border-radius: 8px;
		color: rgba(255, 255, 255, 0.7);
		text-align: left;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.scenario-option:hover {
		background: rgba(255, 255, 255, 0.05);
		color: #fff;
	}

	.scenario-option.active {
		background: rgba(0, 229, 255, 0.1);
		color: #00E5FF;
	}

	.scenario-option :global(svg) {
		flex-shrink: 0;
		margin-top: 0.125rem;
	}

	.option-info {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.option-name {
		font-size: 0.875rem;
		font-weight: 500;
	}

	.option-desc {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.4);
		line-height: 1.4;
	}

	.scenario-option.active .option-desc {
		color: rgba(0, 229, 255, 0.6);
	}

	.backdrop {
		position: fixed;
		inset: 0;
		background: transparent;
		border: none;
		cursor: default;
		z-index: 40;
	}
</style>
