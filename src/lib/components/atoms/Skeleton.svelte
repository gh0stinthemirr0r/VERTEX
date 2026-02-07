<script lang="ts">
	/**
	 * VERTEX Loading Skeleton
	 *
	 * Animated placeholder while content is loading.
	 * Supports various shapes and sizes.
	 */

	type SkeletonVariant = 'text' | 'title' | 'paragraph' | 'avatar' | 'button' | 'card' | 'custom';

	interface Props {
		variant?: SkeletonVariant;
		width?: string;
		height?: string;
		borderRadius?: string;
		lines?: number;
		animated?: boolean;
		class?: string;
	}

	let {
		variant = 'text',
		width,
		height,
		borderRadius,
		lines = 1,
		animated = true,
		class: className = ''
	}: Props = $props();

	// Default dimensions based on variant
	const defaults: Record<SkeletonVariant, { width: string; height: string; borderRadius: string }> = {
		text: { width: '100%', height: '14px', borderRadius: '4px' },
		title: { width: '60%', height: '24px', borderRadius: '6px' },
		paragraph: { width: '100%', height: '14px', borderRadius: '4px' },
		avatar: { width: '40px', height: '40px', borderRadius: '50%' },
		button: { width: '100px', height: '36px', borderRadius: '8px' },
		card: { width: '100%', height: '120px', borderRadius: '12px' },
		custom: { width: width || '100%', height: height || '20px', borderRadius: borderRadius || '4px' }
	};

	const config = $derived(defaults[variant]);
	const finalWidth = $derived(width || config.width);
	const finalHeight = $derived(height || config.height);
	const finalBorderRadius = $derived(borderRadius || config.borderRadius);
</script>

{#if variant === 'paragraph' && lines > 1}
	<div class="skeleton-paragraph {className}">
		{#each Array(lines) as _, i}
			<div
				class="skeleton"
				class:animated
				style="
					width: {i === lines - 1 ? '80%' : finalWidth};
					height: {finalHeight};
					border-radius: {finalBorderRadius};
				"
			></div>
		{/each}
	</div>
{:else}
	<div
		class="skeleton {className}"
		class:animated
		style="
			width: {finalWidth};
			height: {finalHeight};
			border-radius: {finalBorderRadius};
		"
	></div>
{/if}

<style>
	.skeleton {
		background: linear-gradient(
			90deg,
			rgba(255, 255, 255, 0.04) 0%,
			rgba(255, 255, 255, 0.08) 50%,
			rgba(255, 255, 255, 0.04) 100%
		);
		background-size: 200% 100%;
	}

	.skeleton.animated {
		animation: shimmer 1.5s ease-in-out infinite;
	}

	@keyframes shimmer {
		0% {
			background-position: 200% 0;
		}
		100% {
			background-position: -200% 0;
		}
	}

	.skeleton-paragraph {
		display: flex;
		flex-direction: column;
		gap: 8px;
	}
</style>
