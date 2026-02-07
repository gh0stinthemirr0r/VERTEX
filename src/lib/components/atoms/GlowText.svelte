<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		color?: 'cyan' | 'green' | 'red' | 'yellow' | 'violet' | 'gradient' | 'electric';
		size?: 'xs' | 'sm' | 'md' | 'lg' | 'xl' | '2xl' | '3xl' | '4xl';
		as?: 'span' | 'h1' | 'h2' | 'h3' | 'h4' | 'h5' | 'h6' | 'p' | 'div';
		weight?: 'normal' | 'medium' | 'semibold' | 'bold' | 'extrabold';
		animate?: boolean;
		pulse?: boolean;
		mono?: boolean;
		children: Snippet;
	}

	let {
		color = 'cyan',
		size = 'md',
		as = 'span',
		weight = 'semibold',
		animate = false,
		pulse = false,
		mono = false,
		children
	}: Props = $props();
</script>

<svelte:element 
	this={as} 
	class="glow-text glow-text--{color} glow-text--{size} glow-text--{weight}"
	class:animate
	class:pulse
	class:mono
>
	{@render children()}
</svelte:element>

<style>
	.glow-text {
		display: inline-block;
		letter-spacing: 0.02em;
		line-height: 1.3;
		margin: 0;
		transition: all 0.3s var(--ease-luxury, cubic-bezier(0.19, 1, 0.22, 1));
	}

	/* Weights */
	.glow-text--normal { font-weight: 400; }
	.glow-text--medium { font-weight: 500; }
	.glow-text--semibold { font-weight: 600; }
	.glow-text--bold { font-weight: 700; }
	.glow-text--extrabold { font-weight: 800; }

	/* Sizes */
	.glow-text--xs { font-size: var(--text-xs, 0.75rem); }
	.glow-text--sm { font-size: var(--text-sm, 0.875rem); }
	.glow-text--md { font-size: var(--text-base, 1rem); }
	.glow-text--lg { font-size: var(--text-lg, 1.125rem); }
	.glow-text--xl { font-size: var(--text-xl, 1.25rem); }
	.glow-text--2xl { font-size: var(--text-2xl, 1.5rem); }
	.glow-text--3xl { font-size: var(--text-3xl, 1.875rem); }
	.glow-text--4xl { font-size: var(--text-4xl, 2.25rem); }

	/* Colors with enhanced glow */
	.glow-text--cyan {
		color: var(--neon-cyan, #00f5ff);
		text-shadow: 
			0 0 5px var(--neon-cyan, #00f5ff),
			0 0 15px rgba(0, 245, 255, 0.6),
			0 0 30px rgba(0, 245, 255, 0.3);
	}

	.glow-text--green {
		color: var(--neon-green, #00ff88);
		text-shadow: 
			0 0 5px var(--neon-green, #00ff88),
			0 0 15px rgba(0, 255, 136, 0.6),
			0 0 30px rgba(0, 255, 136, 0.3);
	}

	.glow-text--electric {
		color: #00ffaa;
		text-shadow: 
			0 0 5px #00ffaa,
			0 0 15px rgba(0, 255, 170, 0.6),
			0 0 30px rgba(0, 255, 170, 0.3);
	}

	.glow-text--red {
		color: var(--neon-red, #ff3366);
		text-shadow: 
			0 0 5px var(--neon-red, #ff3366),
			0 0 15px rgba(255, 51, 102, 0.6),
			0 0 30px rgba(255, 51, 102, 0.3);
	}

	.glow-text--yellow {
		color: var(--neon-yellow, #ffaa00);
		text-shadow: 
			0 0 5px var(--neon-yellow, #ffaa00),
			0 0 15px rgba(255, 170, 0, 0.6),
			0 0 30px rgba(255, 170, 0, 0.3);
	}

	.glow-text--violet {
		color: var(--neon-violet, #bf00ff);
		text-shadow: 
			0 0 5px var(--neon-violet, #bf00ff),
			0 0 15px rgba(191, 0, 255, 0.6),
			0 0 30px rgba(191, 0, 255, 0.3);
	}

	/* Gradient text */
	.glow-text--gradient {
		background: linear-gradient(
			135deg, 
			var(--neon-cyan, #00f5ff) 0%, 
			var(--neon-violet, #bf00ff) 50%,
			var(--neon-cyan, #00f5ff) 100%
		);
		background-size: 200% 200%;
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		filter: drop-shadow(0 0 10px rgba(0, 245, 255, 0.4))
		        drop-shadow(0 0 20px rgba(191, 0, 255, 0.3));
	}

	.glow-text--gradient.animate {
		animation: gradientShift 4s ease-in-out infinite;
	}

	@keyframes gradientShift {
		0%, 100% { background-position: 0% 50%; }
		50% { background-position: 100% 50%; }
	}

	/* Mono font */
	.glow-text.mono {
		font-family: var(--font-mono, 'JetBrains Mono', monospace);
		letter-spacing: 0;
	}

	/* Pulse animation */
	.glow-text.pulse {
		animation: textPulse 2s ease-in-out infinite;
	}

	@keyframes textPulse {
		0%, 100% {
			opacity: 1;
			filter: brightness(1);
		}
		50% {
			opacity: 0.8;
			filter: brightness(1.2);
		}
	}

	/* Animate (subtle float) */
	.glow-text.animate:not(.glow-text--gradient) {
		animation: textFloat 3s ease-in-out infinite;
	}

	@keyframes textFloat {
		0%, 100% { 
			transform: translateY(0);
			filter: brightness(1);
		}
		50% { 
			transform: translateY(-2px);
			filter: brightness(1.1);
		}
	}

	/* Reduced motion */
	@media (prefers-reduced-motion: reduce) {
		.glow-text,
		.glow-text.animate,
		.glow-text.pulse,
		.glow-text--gradient.animate {
			animation: none;
			transition: none;
		}
	}
</style>