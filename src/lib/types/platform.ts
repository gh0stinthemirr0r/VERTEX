// Platform identifiers
export const PLATFORM_PA_CNTRL = 'pa_cntrl';
export const PLATFORM_ISE_CNTRL = 'ise_cntrl';
export const PLATFORM_CATALYST_CNTRL = 'catalyst_cntrl';
export const PLATFORM_MIST_CNTRL = 'mist_cntrl';
export const PLATFORM_CNTRL_OMNI = 'cntrl_omni';
export const PLATFORM_AARON_CNTRL = 'aaron_cntrl';

export type Platform = 
  | typeof PLATFORM_PA_CNTRL 
  | typeof PLATFORM_ISE_CNTRL 
  | typeof PLATFORM_CATALYST_CNTRL
  | typeof PLATFORM_MIST_CNTRL 
  | typeof PLATFORM_CNTRL_OMNI
  | typeof PLATFORM_AARON_CNTRL;

export interface PlatformAccess {
  pa_cntrl: boolean;
  ise_cntrl: boolean;
  catalyst_cntrl: boolean;
  mist_cntrl: boolean;
  cntrl_omni: boolean;
  aaron_cntrl: boolean;
}

export interface PlatformInfo {
  id: Platform;
  name: string;
  description: string;
  icon?: string;
  color: string;
}

export const PLATFORMS: Record<Platform, PlatformInfo> = {
  [PLATFORM_PA_CNTRL]: {
    id: PLATFORM_PA_CNTRL,
    name: 'PA-CNTRL',
    description: 'Palo Alto Networks Control',
    color: '#00FFD1',
  },
  [PLATFORM_ISE_CNTRL]: {
    id: PLATFORM_ISE_CNTRL,
    name: 'ISE-CNTRL',
    description: 'Cisco ISE Control',
    color: '#FF008C',
  },
  [PLATFORM_CATALYST_CNTRL]: {
    id: PLATFORM_CATALYST_CNTRL,
    name: 'Catalyst-CNTRL',
    description: 'Cisco Catalyst Center Control',
    color: '#8B5CF6',
  },
  [PLATFORM_MIST_CNTRL]: {
    id: PLATFORM_MIST_CNTRL,
    name: 'Mist-CNTRL',
    description: 'Juniper Mist Control',
    color: '#FFAA00',
  },
  [PLATFORM_CNTRL_OMNI]: {
    id: PLATFORM_CNTRL_OMNI,
    name: 'CNTRL-OMNI',
    description: 'Multi-Platform Control',
    color: '#00FF88',
  },
  [PLATFORM_AARON_CNTRL]: {
    id: PLATFORM_AARON_CNTRL,
    name: 'Aaron-CNTRL',
    description: "Aaron's Control Platform",
    color: '#FF6B6B',
  },
};

