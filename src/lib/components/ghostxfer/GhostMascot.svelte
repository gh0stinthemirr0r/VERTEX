<script lang="ts">
	export let size: 'small' | 'medium' | 'large' = 'medium';
	export let animated = true;

	const sizeClasses = {
		small: 'text-3xl',
		medium: 'text-5xl',
		large: 'text-8xl'
	};

	const glowSizes = {
		small: '8px',
		medium: '15px',
		large: '25px'
	};
</script>

<div
	class="ghost-container {sizeClasses[size]}"
	class:animated
	style="--glow-size: {glowSizes[size]}"
>
	<span class="ghost-emoji">👻</span>
	<div class="ghost-glow"></div>
</div>

<style>
	.ghost-container {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.ghost-emoji {
		position: relative;
		z-index: 1;
		filter: drop-shadow(0 0 var(--glow-size) var(--neon-green))
		        drop-shadow(0 0 calc(var(--glow-size) * 2) var(--neon-green));
	}

	.ghost-container.animated .ghost-emoji {
		animation: ghost-bounce 2.5s ease-in-out infinite;
	}

	.ghost-glow {
		position: absolute;
		width: 80%;
		height: 80%;
		border-radius: 50%;
		background: radial-gradient(circle, rgba(0, 255, 136, 0.3) 0%, transparent 70%);
		filter: blur(20px);
		animation: pulse-glow 2s ease-in-out infinite;
	}

	@keyframes ghost-bounce {
		0%, 100% {
			transform: translateY(0) rotate(-5deg);
		}
		25% {
			transform: translateY(-10px) rotate(0deg);
		}
		50% {
			transform: translateY(-20px) rotate(5deg);
		}
		75% {
			transform: translateY(-10px) rotate(0deg);
		}
	}

	@keyframes pulse-glow {
		0%, 100% {
			opacity: 0.5;
			transform: scale(1);
		}
		50% {
			opacity: 0.8;
			transform: scale(1.1);
		}
	}
</style>
