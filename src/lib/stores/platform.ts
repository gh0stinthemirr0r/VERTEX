import { writable, derived } from 'svelte/store';
import type { Platform, PlatformAccess } from '$lib/types/platform';

// Current selected platform - null means no platform selected yet
const currentPlatform = writable<Platform | null>(null);

// User's platform access permissions
const platformAccess = writable<PlatformAccess | null>(null);

export const platformStore = {
  // Current platform
  subscribe: currentPlatform.subscribe,
  
  setPlatform: (platform: Platform) => {
    currentPlatform.set(platform);
    // Always persist current selection to localStorage for immediate UI updates
    // The behavior preference only affects what gets loaded on init
    if (typeof window !== 'undefined') {
      localStorage.setItem('selected_platform', platform);
    }
  },

  // Initialize platform store - doesn't set a platform, just clears any invalid state
  init: () => {
    // Don't set any platform by default - wait for user access to be loaded
    // This ensures we don't select a platform the user doesn't have access to
    if (typeof window !== 'undefined') {
      // Clear any invalid platform selection
      const stored = localStorage.getItem('selected_platform');
      if (stored && !['pa_cntrl', 'ise_cntrl', 'catalyst_cntrl', 'mist_cntrl', 'cntrl_omni', 'aaron_cntrl'].includes(stored)) {
        localStorage.removeItem('selected_platform');
      }
    }
  },

  // Initialize platform after user access is loaded
  // This validates the stored platform against user access
  // Only auto-selects if user has explicitly set a preference in Settings
  initWithAccess: (access: PlatformAccess) => {
    if (typeof window === 'undefined') return;

    // Check if user has access to any platform
    const hasAccess = access.pa_cntrl || access.ise_cntrl || access.catalyst_cntrl || access.mist_cntrl || access.cntrl_omni || access.aaron_cntrl;
    if (!hasAccess) {
      // User has no access to any platform - keep platform null
      currentPlatform.set(null);
      return;
    }

    const behavior = localStorage.getItem('platform_behavior') || 'default';
    let platformToSet: Platform | null = null;

    if (behavior === 'last_used') {
      // Try to use last selected platform if user has access
      const lastUsed = localStorage.getItem('selected_platform');
      if (lastUsed && ['pa_cntrl', 'ise_cntrl', 'catalyst_cntrl', 'mist_cntrl', 'cntrl_omni', 'aaron_cntrl'].includes(lastUsed)) {
        const platform = lastUsed as Platform;
        // Validate user has access to this platform
        if (access[platform]) {
          platformToSet = platform;
        }
      }
    } else if (behavior === 'default') {
      // Only use default_platform if it's explicitly set in Settings
      const defaultPlatform = localStorage.getItem('default_platform');
      if (defaultPlatform && ['pa_cntrl', 'ise_cntrl', 'catalyst_cntrl', 'mist_cntrl', 'cntrl_omni', 'aaron_cntrl'].includes(defaultPlatform)) {
        const platform = defaultPlatform as Platform;
        // Validate user has access to this platform
        if (access[platform]) {
          platformToSet = platform;
        }
      }
      // If no default_platform is set in Settings, don't auto-select anything
      // User must go to Settings and select a default platform
    }

    // Set the platform if we found one
    if (platformToSet) {
      currentPlatform.set(platformToSet);
      // Persist to localStorage
      localStorage.setItem('selected_platform', platformToSet);
    } else {
      // No platform selected - user must choose manually
      // This happens when:
      // 1. First-time user (no preferences set)
      // 2. User selected "default" behavior but hasn't set a default platform in Settings
      // 3. User's stored preference doesn't match their access permissions
      currentPlatform.set(null);
    }
  },

  // Platform access permissions
  access: {
    subscribe: platformAccess.subscribe,
    set: (access: PlatformAccess) => {
      platformAccess.set(access);
    },
    clear: () => {
      platformAccess.set(null);
    },
  },

  // Check if user has access to a platform
  hasAccess: (platform: Platform): boolean => {
    let hasAccess = false;
    platformAccess.subscribe(access => {
      if (!access) {
        hasAccess = false;
        return;
      }
      hasAccess = access[platform] || false;
    })();
    return hasAccess;
  },
};

// Derived store for available platforms - filtered by user access and visibility rules
export const availablePlatforms = derived(
  [platformAccess, currentPlatform],
  ([$access, $currentPlatform]) => {
    // Import userStore dynamically to avoid circular dependency
    let platforms: Platform[] = [
      'pa_cntrl' as Platform,
      'ise_cntrl' as Platform,
      'catalyst_cntrl' as Platform,
      'mist_cntrl' as Platform,
      'cntrl_omni' as Platform
    ];
    
    // Aaron-CNTRL is only visible to root and astovall users
    // We'll filter this in components that have access to userStore
    // For now, we include it here and let components filter it based on username
    platforms.push('aaron_cntrl' as Platform);
    
    return platforms;
  }
);

