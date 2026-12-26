<script lang="ts">
  // The people a rule is for, unless it is for everybody.
  let { users }: { users: string[] } = $props();
</script>

{#if users.some((u) => u !== 'any')}
  <div>
    <div class="label">Users</div>
    {#each users as u (u)}<div class="text">{u}</div>{/each}
  </div>
{/if}
