import { writable, derived } from 'svelte/store';
import { authApi, isTauri } from '$lib/api/client';
import type { PlatformAccess } from '$lib/types/platform';
import { platformStore } from './platform';

export interface CurrentUser {
  id: string;
  email: string;
  username: string;
  is_admin: boolean;
  is_elevated: boolean;
  password_change_required: boolean;
  platform_access: PlatformAccess;
}

const currentUser = writable<CurrentUser | null>(null);
const isLoading = writable<boolean>(false);

export const userStore = {
  subscribe: currentUser.subscribe,
  isLoading: {
    subscribe: isLoading.subscribe
  },
  
  async loadUser() {
    if (isTauri()) {
      // In Tauri mode, assume admin with all platform access
      const defaultAccess: PlatformAccess = {
        pa_cntrl: true,
        ise_cntrl: true,
        catalyst_cntrl: true,
        mist_cntrl: true,
        cntrl_omni: true,
        aaron_cntrl: true,
      };
      currentUser.set({
        id: 'tauri-user',
        email: 'admin@localhost',
        username: 'admin',
        is_admin: true,
        is_elevated: true,
        password_change_required: false,
        platform_access: defaultAccess,
      });
      platformStore.access.set(defaultAccess);
      // Initialize platform selection with access
      platformStore.initWithAccess(defaultAccess);
      return;
    }

    isLoading.set(true);
    try {
      const user = await authApi.getCurrentUser() as any;
      
      // Transform platform_access if backend returns old format (cisco_cntrl) to new format (ise_cntrl + catalyst_cntrl)
      const userPlatformAccess = user.platform_access as any;
      let platformAccess: PlatformAccess;
      
      // Check if backend returned new format (has ise_cntrl and catalyst_cntrl)
      if ('ise_cntrl' in userPlatformAccess && 'catalyst_cntrl' in userPlatformAccess) {
        // Backend already returns new format
        platformAccess = {
          pa_cntrl: userPlatformAccess.pa_cntrl || false,
          ise_cntrl: userPlatformAccess.ise_cntrl || false,
          catalyst_cntrl: userPlatformAccess.catalyst_cntrl || false,
          mist_cntrl: userPlatformAccess.mist_cntrl || false,
          cntrl_omni: userPlatformAccess.cntrl_omni || false,
          aaron_cntrl: userPlatformAccess.aaron_cntrl || false
        };
      } else if ('cisco_cntrl' in userPlatformAccess) {
        // Backend returned old format, transform it
        const ciscoAccess = userPlatformAccess.cisco_cntrl || false;
        platformAccess = {
          pa_cntrl: userPlatformAccess.pa_cntrl || false,
          ise_cntrl: ciscoAccess,
          catalyst_cntrl: ciscoAccess, // Default to same access as ISE for now
          mist_cntrl: userPlatformAccess.mist_cntrl || false,
          cntrl_omni: userPlatformAccess.cntrl_omni || false,
          aaron_cntrl: userPlatformAccess.aaron_cntrl || false
        };
      } else {
        // Fallback: assume no access if format is unknown
        platformAccess = {
          pa_cntrl: false,
          ise_cntrl: false,
          catalyst_cntrl: false,
          mist_cntrl: false,
          cntrl_omni: false,
          aaron_cntrl: false
        };
      }
      
      // Update user object with transformed platform access
      const transformedUser: CurrentUser = {
        id: user.id,
        email: user.email,
        username: user.username,
        is_admin: user.is_admin,
        is_elevated: user.is_elevated ?? false,
        password_change_required: user.password_change_required ?? false,
        platform_access: platformAccess
      };
      
      currentUser.set(transformedUser);
      // Set platform access in platform store
      platformStore.access.set(platformAccess);
      // Initialize platform selection with user's access permissions
      platformStore.initWithAccess(platformAccess);
    } catch (error: any) {
      console.error('Failed to load user:', error);
      // CRITICAL: Only clear user store on actual auth errors (401/403)
      // Connection errors don't mean user data is invalid - preserve it
      const isAuthError = error?.status === 401 || error?.status === 403;
      if (isAuthError) {
        // Actual auth error - clear user data
        currentUser.set(null);
        platformStore.access.clear();
      } else {
        // Connection/timeout/server error - preserve user data
        // User data is still valid, just can't refresh it right now
        console.log('[UserStore] Connection error during user load, preserving existing user data');
        // Don't clear user data - keep what we have
      }
    } finally {
      isLoading.set(false);
    }
  },

  setUser(user: CurrentUser | null) {
    currentUser.set(user);
    if (user) {
      platformStore.access.set(user.platform_access);
      // Initialize platform selection with user's access permissions
      platformStore.initWithAccess(user.platform_access);
    } else {
      platformStore.access.clear();
    }
  },

  clear() {
    currentUser.set(null);
    platformStore.access.clear();
  }
};

// Derived store for admin status
export const isAdmin = derived(currentUser, ($user) => {
  return $user?.is_admin ?? false;
});

// Derived store for elevated status (Admin or Elevated)
export const isElevated = derived(currentUser, ($user) => {
  return ($user?.is_admin ?? false) || ($user?.is_elevated ?? false);
});

