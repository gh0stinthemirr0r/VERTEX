<script lang="ts">
  // The impossible triangle of the icon, flat.
  let { size = 20 }: { size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
  <path d="M3.00 21.20L21.00 21.20L13.50 8.21L12.00 10.81L16.50 18.60L1.50 18.60Z" fill="#8f6bff" />
  <path d="M22.50 18.60L13.50 3.01L6.00 16.00L9.00 16.00L13.50 8.21L21.00 21.20Z" fill="#3cc8e6" />
  <path d="M10.50 3.01L1.50 18.60L16.50 18.60L15.00 16.00L6.00 16.00L13.50 3.01Z" fill="#2bd0b4" />
</svg>
