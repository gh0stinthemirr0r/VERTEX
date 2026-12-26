<script lang="ts">
  let { size = 14 }: { size?: number } = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 16 16"
  class="shrink-0 animate-[turn_0.8s_linear_infinite]"
  aria-hidden="true"
>
  <circle cx="8" cy="8" r="6.5" fill="none" stroke="currentColor" stroke-width="2" opacity="0.25" />
  <path
    d="M8 1.5a6.5 6.5 0 0 1 6.5 6.5"
    fill="none"
    stroke="currentColor"
    stroke-width="2"
    stroke-linecap="round"
  />
</svg>
