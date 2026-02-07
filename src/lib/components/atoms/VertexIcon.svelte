<script lang="ts">
	/**
	 * VERTEX Logo Icon
	 *
	 * Uses the official VERTEX icon from the static folder.
	 */

	interface Props {
		size?: number;
		class?: string;
	}

	let { size = 24, class: className = '' }: Props = $props();
</script>

<img
	src="/icon.png"
	alt="VERTEX"
	width={size}
	height={size}
	class="vertex-icon {className}"
	draggable="false"
/>

<style>
	.vertex-icon {
		object-fit: contain;
		filter: drop-shadow(0 0 4px rgba(191, 0, 255, 0.4));
	}
</style>
