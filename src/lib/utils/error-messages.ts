// Uniform error messages for connection issues
import type { Platform } from '$lib/types/platform';

export function getConnectionErrorMessage(platform: Platform | null): { title: string; message: string } {
  const baseTitle = 'Backend Server Not Connected';
  
  if (platform === 'ise_cntrl') {
    return {
      title: baseTitle,
      message: 'Please navigate to Credentials Manager, and set up a new authentication method using ISE Connect to get connected.'
    };
  } else if (platform === 'pa_cntrl') {
    return {
      title: baseTitle,
      message: 'Please navigate to Credentials Manager, and set up a new authentication method for Palo Alto Panorama to get connected.'
    };
  } else if (platform === 'mist_cntrl') {
    return {
      title: baseTitle,
      message: 'Please navigate to Credentials Manager, and set up a new authentication method for Juniper Mist to get connected.'
    };
  } else {
    return {
      title: baseTitle,
      message: 'Please navigate to Credentials Manager, and set up a new authentication method to get connected.'
    };
  }
}

