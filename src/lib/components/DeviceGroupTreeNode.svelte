<!--
  =============================================================================
  DeviceGroupTreeNode v4.0 - Premium Hierarchical Tree Component
  =============================================================================
  
  Enterprise-grade tree node for device group visualization.
  
  Premium Features:
  - Glassmorphism node cards with hover glow
  - Animated expand/collapse with smooth transitions
  - Color-coded health status with gradient icons
  - Metric badges with themed styling
  - Connection lines with gradient effect
  - Selected state with cyan glow
  - Keyboard navigation support
  - Responsive badge layout
  
  @version 4.0.0
-->

<script lang="ts">
  import { slide, fade } from 'svelte/transition';
  import { cubicOut, backOut } from 'svelte/easing';
  import { 
    Layers, 
    ChevronRight, 
    ChevronDown, 
    Server,
    FileText,
    GitBranch,
    Share2,
    AlertTriangle,
    CheckCircle,
    AlertCircle,
    HelpCircle,
    FolderTree,
    Cpu,
    Shield
  } from 'lucide-svelte';
  import type { DeviceGroupNode, HealthStatus } from '$lib/types/dominion';
  
  // =========================================================================
  // Props
  // =========================================================================
  
  export let node: DeviceGroupNode;
  export let level: number = 0;
  export let expandedNodes: Set<string>;
  export let toggleNode: (name: string) => void;
  export let deviceGroupTree: DeviceGroupNode[];
  export let onSelect: ((node: DeviceGroupNode) => void) | undefined = undefined;
  export let selectedNode: string | null = null;
  
  // =========================================================================
  // Computed
  // =========================================================================
  
  $: hasChildren = node.children && node.children.length > 0;
  $: isExpanded = expandedNodes.has(node.name);
  $: isSelected = selectedNode === node.name;
  $: childNodes = node.children
    .map(childName => deviceGroupTree.find(n => n.name === childName))
    .filter((n): n is DeviceGroupNode => n !== undefined);
  
  // Device count (handle both array of objects and array of strings)
  $: deviceCount = Array.isArray(node.devices) ? node.devices.length : 0;
  
  // Total rules (use total_rules if available, fallback to rule_count)
  $: totalRules = node.total_rules ?? (node as any).rule_count ?? 0;
  
  // =========================================================================
  // Health Status Configuration
  // =========================================================================
  
  const healthConfig: Record<HealthStatus | 'unknown', {
    icon: any;
    color: string;
    bgColor: string;
    borderColor: string;
    glowColor: string;
    label: string;
  }> = {
    healthy: {
      icon: CheckCircle,
      color: 'text-emerald-400',
      bgColor: 'bg-emerald-500/10',
      borderColor: 'border-emerald-500/30',
      glowColor: 'shadow-emerald-500/20',
      label: 'Healthy'
    },
    warning: {
      icon: AlertTriangle,
      color: 'text-amber-400',
      bgColor: 'bg-amber-500/10',
      borderColor: 'border-amber-500/30',
      glowColor: 'shadow-amber-500/20',
      label: 'Warning'
    },
    critical: {
      icon: AlertCircle,
      color: 'text-rose-400',
      bgColor: 'bg-rose-500/10',
      borderColor: 'border-rose-500/30',
      glowColor: 'shadow-rose-500/20',
      label: 'Critical'
    },
    unknown: {
      icon: HelpCircle,
      color: 'text-slate-400',
      bgColor: 'bg-slate-500/10',
      borderColor: 'border-slate-500/30',
      glowColor: 'shadow-slate-500/20',
      label: 'Unknown'
    }
  };

  $: healthStatus = healthConfig[node.health_status || 'unknown'];
  
  // =========================================================================
  // Event Handlers
  // =========================================================================
  
  function handleClick() {
    if (hasChildren) {
      toggleNode(node.name);
    }
    if (onSelect) {
      onSelect(node);
    }
  }
  
  function getTransitionDelay(index: number): number {
    return index * 30;
  }

  function handleKeyDown(event: KeyboardEvent) {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault();
      handleClick();
    }
    // Arrow key navigation
    if (event.key === 'ArrowRight' && hasChildren && !isExpanded) {
      event.preventDefault();
      toggleNode(node.name);
    }
    if (event.key === 'ArrowLeft' && hasChildren && isExpanded) {
      event.preventDefault();
      toggleNode(node.name);
    }
  }

  function handleExpandClick(event: MouseEvent) {
    event.stopPropagation();
    toggleNode(node.name);
  }

  // =========================================================================
  // Helpers
  // =========================================================================

  function getRuleCountStyle(count: number): string {
    if (count > 200) return 'bg-rose-500/10 text-rose-400 border-rose-500/30';
    if (count > 100) return 'bg-amber-500/10 text-amber-400 border-amber-500/30';
    return 'bg-slate-700/50 text-slate-300 border-slate-600/30';
  }
</script>

<div class="select-none">
  <!-- Node Row -->
  <div 
    class="group relative flex items-center gap-2.5 py-2.5 px-3 rounded-xl transition-all duration-200 cursor-pointer
           {level === 0 ? 'font-semibold' : ''}
           {isSelected 
             ? 'bg-gradient-to-r from-cyan-500/15 to-violet-500/10 border border-cyan-500/40 shadow-lg shadow-cyan-500/10' 
             : 'hover:bg-slate-800/50 border border-transparent hover:border-slate-700/50'}"
    style="padding-left: {level * 1.25 + 0.75}rem;"
    on:click={handleClick}
    on:keydown={handleKeyDown}
    role="treeitem"
    aria-expanded={hasChildren ? isExpanded : undefined}
    aria-selected={isSelected ? 'true' : 'false'}
    tabindex="0"
  >
    <!-- Health Status Left Border -->
    {#if node.health_status === 'critical'}
      <div class="absolute left-0 top-2 bottom-2 w-0.5 bg-gradient-to-b from-rose-500 to-rose-600 rounded-full"></div>
    {:else if node.health_status === 'warning'}
      <div class="absolute left-0 top-2 bottom-2 w-0.5 bg-gradient-to-b from-amber-500 to-amber-600 rounded-full"></div>
    {/if}

    <!-- Selected Indicator -->
    {#if isSelected}
      <div class="absolute left-0 top-1/2 -translate-y-1/2 w-1 h-8 bg-gradient-to-b from-cyan-400 to-violet-400 rounded-r-full"></div>
    {/if}
    
    <!-- Expand/Collapse Icon -->
    <div class="w-5 h-5 flex items-center justify-center flex-shrink-0">
      {#if hasChildren}
        <button 
          class="p-1 rounded-lg hover:bg-slate-700/50 transition-all duration-200 group/expand"
          on:click={handleExpandClick}
          aria-label={isExpanded ? 'Collapse' : 'Expand'}
        >
          <div class="transition-transform duration-200 {isExpanded ? 'rotate-90' : ''}">
            <ChevronRight class="w-4 h-4 text-slate-400 group-hover/expand:text-white transition-colors" />
          </div>
        </button>
      {/if}
    </div>
    
    <!-- Node Icon -->
    <div class="relative flex-shrink-0">
      {#if isSelected}
        <div class="absolute -inset-1 bg-gradient-to-r from-cyan-500/30 to-violet-500/30 rounded-lg blur-sm"></div>
      {/if}
      <div class="relative p-1.5 rounded-lg bg-gradient-to-br from-cyan-500/20 to-violet-500/10 border border-cyan-500/20">
        {#if level === 0}
          <FolderTree class="w-4 h-4 text-cyan-400" />
        {:else}
          <Layers class="w-4 h-4 text-cyan-400" />
        {/if}
      </div>
    </div>
    
    <!-- Node Name -->
    <span 
      class="flex-1 truncate transition-colors duration-200 {isSelected ? 'text-white' : 'text-slate-200 group-hover:text-white'}" 
      title={node.name}
    >
      {node.name}
    </span>
    
    <!-- Metrics Badges -->
    <div class="flex items-center gap-1.5 text-xs opacity-70 group-hover:opacity-100 transition-opacity duration-200">
      <!-- Health Status -->
      {#if node.health_status && node.health_status !== 'unknown'}
        <div 
          class="flex items-center gap-1 px-1.5 py-0.5 rounded-md {healthStatus.bgColor} {healthStatus.borderColor} border"
          title="Health: {healthStatus.label}"
        >
          <svelte:component this={healthStatus.icon} class="w-3 h-3 {healthStatus.color}" />
        </div>
      {/if}
      
      <!-- Hierarchy Depth -->
      {#if node.hierarchy_depth > 0}
        <div 
          class="flex items-center gap-1 px-1.5 py-0.5 rounded-md bg-slate-700/50 text-slate-400 border border-slate-600/30"
          title="Hierarchy depth: {node.hierarchy_depth}"
        >
          <GitBranch class="w-3 h-3" />
          <span class="font-medium">L{node.hierarchy_depth}</span>
        </div>
      {/if}
      
      <!-- Device Count -->
      {#if deviceCount > 0}
        <div 
          class="flex items-center gap-1 px-1.5 py-0.5 rounded-md bg-blue-500/10 text-blue-400 border border-blue-500/30"
          title="{deviceCount} device{deviceCount !== 1 ? 's' : ''}"
        >
          <Server class="w-3 h-3" />
          <span class="font-medium">{deviceCount}</span>
        </div>
      {/if}
      
      <!-- Total Rule Count -->
      <div 
        class="flex items-center gap-1 px-1.5 py-0.5 rounded-md border {getRuleCountStyle(totalRules)}"
        title="{totalRules} total rule{totalRules !== 1 ? 's' : ''}"
      >
        <FileText class="w-3 h-3" />
        <span class="font-medium">{totalRules}</span>
      </div>
      
      <!-- Inherited Rules -->
      {#if node.inherited_rules > 0}
        <div 
          class="flex items-center gap-1 px-1.5 py-0.5 rounded-md bg-amber-500/10 text-amber-400 border border-amber-500/30"
          title="{node.inherited_rules} inherited rule{node.inherited_rules !== 1 ? 's' : ''}"
        >
          <GitBranch class="w-3 h-3" />
          <span class="font-medium">{node.inherited_rules}</span>
        </div>
      {/if}
      
      <!-- Local Rules -->
      {#if node.local_rules > 0}
        <div 
          class="flex items-center gap-1 px-1.5 py-0.5 rounded-md bg-emerald-500/10 text-emerald-400 border border-emerald-500/30"
          title="{node.local_rules} local rule{node.local_rules !== 1 ? 's' : ''}"
        >
          <Shield class="w-3 h-3" />
          <span class="font-medium">{node.local_rules}</span>
        </div>
      {/if}
      
      <!-- Shared Rules -->
      {#if node.shared_rules > 0}
        <div 
          class="flex items-center gap-1 px-1.5 py-0.5 rounded-md bg-violet-500/10 text-violet-400 border border-violet-500/30"
          title="{node.shared_rules} shared rule{node.shared_rules !== 1 ? 's' : ''}"
        >
          <Share2 class="w-3 h-3" />
          <span class="font-medium">{node.shared_rules}</span>
        </div>
      {/if}
      
      <!-- Children Count -->
      {#if hasChildren}
        <div 
          class="flex items-center gap-1 px-1.5 py-0.5 rounded-md bg-slate-700/50 text-slate-400 border border-slate-600/30"
          title="{node.children.length} child group{node.children.length !== 1 ? 's' : ''}"
        >
          <Layers class="w-3 h-3" />
          <span class="font-medium">{node.children.length}</span>
        </div>
      {/if}
    </div>
  </div>
  
  <!-- Children Container -->
  {#if hasChildren && isExpanded}
    <div 
      class="relative"
      transition:slide={{ duration: 200, easing: cubicOut }}
    >
      <!-- Vertical Connection Line -->
      <div 
        class="absolute top-0 bottom-4 w-px"
        style="left: {level * 1.25 + 1.5}rem;"
      >
        <div class="h-full w-full bg-gradient-to-b from-slate-600/50 via-slate-700/30 to-transparent"></div>
      </div>
      
      {#each childNodes as childNode, index}
        <div 
          class="relative"
          in:fade={{ duration: 150 }}
        >
          <!-- Horizontal Connection Line -->
          <div 
            class="absolute h-px bg-slate-700/50"
            style="left: {level * 1.25 + 1.5}rem; width: 0.875rem; top: 1.375rem;"
          ></div>
          
          <!-- Connection Dot -->
          <div 
            class="absolute w-1.5 h-1.5 rounded-full bg-slate-600 border border-slate-500"
            style="left: {level * 1.25 + 1.5 + 0.625}rem; top: 1.125rem;"
          ></div>
          
          <svelte:self 
            node={childNode} 
            level={level + 1} 
            {expandedNodes}
            {toggleNode}
            {deviceGroupTree}
            {onSelect}
            {selectedNode}
          />
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  /* Focus styles */
  div[role="treeitem"]:focus-visible {
    outline: 2px solid rgba(6, 182, 212, 0.5);
    outline-offset: 2px;
  }

  /* Smooth hover transition */
  div[role="treeitem"] {
    transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
  }

</style>
