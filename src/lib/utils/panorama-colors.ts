/**
 * ═══════════════════════════════════════════════════════════════════════════════════
 * PANORAMA COLOR MAPPING v5.0
 * ═══════════════════════════════════════════════════════════════════════════════════
 * 
 * Comprehensive color mapping utilities for Palo Alto Panorama tag colors.
 * Maps Panorama's color codes and names to hex values and Tailwind classes.
 * 
 * @version 5.0.0
 */

// ═══════════════════════════════════════════════════════════════════════════════════
// COLOR CODE MAPPING
// ═══════════════════════════════════════════════════════════════════════════════════

/**
 * Mapping from Panorama color codes (color1, color2, etc.) to actual color names
 * Based on Palo Alto Panorama's color picker order
 */
export const PANORAMA_COLOR_CODE_MAP: Record<string, string> = {
  'color1': 'Red',
  'color2': 'Maroon',
  'color3': 'Chestnut',
  'color4': 'Copper',
  'color5': 'Red-Orange',
  'color6': 'Orange',
  'color7': 'Yellow-Orange',
  'color8': 'Gold',
  'color9': 'Yellow',
  'color10': 'Lime',
  'color11': 'Olive',
  'color12': 'Forest Green',
  'color13': 'Green',
  'color14': 'Light Green',
  'color15': 'Cyan',
  'color16': 'Turquoise Blue',
  'color17': 'Azure Blue',
  'color18': 'Cerulean Blue',
  'color19': 'Midnight Blue',
  'color20': 'Blue',
  'color21': 'Medium Blue',
  'color22': 'Cobalt Blue',
  'color23': 'Violet Blue',
  'color24': 'Medium Violet',
  'color25': 'Medium Rose',
  'color26': 'Lavender',
  'color27': 'Orchid',
  'color28': 'Thistle',
  'color29': 'Peach',
  'color30': 'Salmon',
  'color31': 'Magenta',
  'color32': 'Red Violet',
  'color33': 'Purple',
  'color34': 'Mahogany',
  'color35': 'Burnt Sienna',
  'color36': 'Brown',
  'color37': 'Black',
  'color38': 'Gray',
  'color39': 'Blue Gray',
  'color40': 'Light Gray',
  'color41': 'Burnt Sienna',
  'color42': 'Chestnut',
};

// ═══════════════════════════════════════════════════════════════════════════════════
// COLOR NAME TO HEX MAPPING
// ═══════════════════════════════════════════════════════════════════════════════════

/**
 * Comprehensive mapping of all Panorama tag colors to hex values
 * Includes both capitalized and lowercase versions for case-insensitive matching
 */
export const PANORAMA_COLOR_MAP: Record<string, string> = {
  // None (no color)
  'none': 'transparent',
  'None': 'transparent',
  
  // Reds & Oranges
  'red': '#EF4444',
  'Red': '#EF4444',
  'maroon': '#800000',
  'Maroon': '#800000',
  'chestnut': '#954535',
  'Chestnut': '#954535',
  'copper': '#B87333',
  'Copper': '#B87333',
  'red-orange': '#FF4500',
  'Red-Orange': '#FF4500',
  'redorange': '#FF4500',
  'RedOrange': '#FF4500',
  'orange': '#F97316',
  'Orange': '#F97316',
  'yellow-orange': '#FFA500',
  'Yellow-Orange': '#FFA500',
  'yelloworange': '#FFA500',
  'YellowOrange': '#FFA500',
  
  // Yellows & Golds
  'gold': '#F59E0B',
  'Gold': '#F59E0B',
  'yellow': '#EAB308',
  'Yellow': '#EAB308',
  
  // Greens
  'lime': '#84CC16',
  'Lime': '#84CC16',
  'olive': '#808000',
  'Olive': '#808000',
  'forest green': '#228B22',
  'Forest Green': '#228B22',
  'forestgreen': '#228B22',
  'ForestGreen': '#228B22',
  'green': '#22C55E',
  'Green': '#22C55E',
  'light green': '#86EFAC',
  'Light Green': '#86EFAC',
  'lightgreen': '#86EFAC',
  'LightGreen': '#86EFAC',
  
  // Cyans & Blues
  'cyan': '#06B6D4',
  'Cyan': '#06B6D4',
  'turquoise blue': '#40E0D0',
  'Turquoise Blue': '#40E0D0',
  'turquoiseblue': '#40E0D0',
  'TurquoiseBlue': '#40E0D0',
  'azure blue': '#007FFF',
  'Azure Blue': '#007FFF',
  'azureblue': '#007FFF',
  'AzureBlue': '#007FFF',
  'cerulean blue': '#007BA7',
  'Cerulean Blue': '#007BA7',
  'ceruleanblue': '#007BA7',
  'CeruleanBlue': '#007BA7',
  'midnight blue': '#191970',
  'Midnight Blue': '#191970',
  'midnightblue': '#191970',
  'MidnightBlue': '#191970',
  'blue': '#3B82F6',
  'Blue': '#3B82F6',
  'medium blue': '#0000CD',
  'Medium Blue': '#0000CD',
  'mediumblue': '#0000CD',
  'MediumBlue': '#0000CD',
  'cobalt blue': '#0047AB',
  'Cobalt Blue': '#0047AB',
  'cobaltblue': '#0047AB',
  'CobaltBlue': '#0047AB',
  
  // Purples & Violets
  'violet blue': '#324AB2',
  'Violet Blue': '#324AB2',
  'violetblue': '#324AB2',
  'VioletBlue': '#324AB2',
  'medium violet': '#9370DB',
  'Medium Violet': '#9370DB',
  'mediumviolet': '#9370DB',
  'MediumViolet': '#9370DB',
  'medium rose': '#C71585',
  'Medium Rose': '#C71585',
  'mediumrose': '#C71585',
  'MediumRose': '#C71585',
  'lavender': '#E6E6FA',
  'Lavender': '#E6E6FA',
  'orchid': '#DA70D6',
  'Orchid': '#DA70D6',
  'thistle': '#D8BFD8',
  'Thistle': '#D8BFD8',
  'purple': '#A855F7',
  'Purple': '#A855F7',
  
  // Pinks & Magentas
  'peach': '#FFCBA4',
  'Peach': '#FFCBA4',
  'salmon': '#FA8072',
  'Salmon': '#FA8072',
  'magenta': '#FF00FF',
  'Magenta': '#FF00FF',
  'red violet': '#C71585',
  'Red Violet': '#C71585',
  'redviolet': '#C71585',
  'RedViolet': '#C71585',
  
  // Browns
  'mahogany': '#C04000',
  'Mahogany': '#C04000',
  'burnt sienna': '#E97451',
  'Burnt Sienna': '#E97451',
  'burntsienna': '#E97451',
  'BurntSienna': '#E97451',
  'brown': '#92400E',
  'Brown': '#92400E',
  
  // Grays
  'black': '#000000',
  'Black': '#000000',
  'gray': '#6B7280',
  'Gray': '#6B7280',
  'grey': '#6B7280',
  'Grey': '#6B7280',
  'blue gray': '#64748B',
  'Blue Gray': '#64748B',
  'bluegray': '#64748B',
  'BlueGray': '#64748B',
  'light gray': '#D1D5DB',
  'Light Gray': '#D1D5DB',
  'lightgray': '#D1D5DB',
  'LightGray': '#D1D5DB',
};

// ═══════════════════════════════════════════════════════════════════════════════════
// STATUS COLORS
// ═══════════════════════════════════════════════════════════════════════════════════

/**
 * Status-based color configuration for health visualization
 */
export const STATUS_COLORS = {
  healthy: {
    primary: '#10b981',
    light: '#34d399',
    dark: '#059669',
    bg: 'rgba(16, 185, 129, 0.1)',
    border: 'rgba(16, 185, 129, 0.3)',
    glow: 'rgba(16, 185, 129, 0.4)',
  },
  warning: {
    primary: '#f59e0b',
    light: '#fbbf24',
    dark: '#d97706',
    bg: 'rgba(245, 158, 11, 0.1)',
    border: 'rgba(245, 158, 11, 0.3)',
    glow: 'rgba(245, 158, 11, 0.4)',
  },
  critical: {
    primary: '#ef4444',
    light: '#f87171',
    dark: '#dc2626',
    bg: 'rgba(239, 68, 68, 0.1)',
    border: 'rgba(239, 68, 68, 0.3)',
    glow: 'rgba(239, 68, 68, 0.4)',
  },
  info: {
    primary: '#06b6d4',
    light: '#22d3ee',
    dark: '#0891b2',
    bg: 'rgba(6, 182, 212, 0.1)',
    border: 'rgba(6, 182, 212, 0.3)',
    glow: 'rgba(6, 182, 212, 0.4)',
  },
  neutral: {
    primary: '#64748b',
    light: '#94a3b8',
    dark: '#475569',
    bg: 'rgba(100, 116, 139, 0.1)',
    border: 'rgba(100, 116, 139, 0.3)',
    glow: 'rgba(100, 116, 139, 0.4)',
  },
};

// ═══════════════════════════════════════════════════════════════════════════════════
// UTILITY FUNCTIONS
// ═══════════════════════════════════════════════════════════════════════════════════

/**
 * Get hex color value for a Panorama color name
 * @param colorName - The color name or code
 * @returns The hex value if found, otherwise null
 */
export function getPanoramaColorHex(colorName: string): string | null {
  if (!colorName || colorName.trim() === '') return null;
  const normalized = colorName.toLowerCase().trim();
  return PANORAMA_COLOR_MAP[normalized] || PANORAMA_COLOR_MAP[colorName] || null;
}

/**
 * Check if a color string is a hex color
 */
export function isHexColor(color: string): boolean {
  return /^#[0-9A-Fa-f]{6}$/.test(color);
}

/**
 * Translate Panorama color code (e.g., "color12") to actual color name
 */
export function translateColorCode(colorCode: string): string {
  if (!colorCode || colorCode.trim() === '') return '';
  
  const normalized = colorCode.toLowerCase().trim();
  
  if (normalized.startsWith('color')) {
    const translated = PANORAMA_COLOR_CODE_MAP[normalized];
    if (translated) return translated;
  }
  
  return colorCode;
}

/**
 * Get the display color value (hex) for a Panorama color
 * Handles both color names and hex values
 * @returns Always returns a hex color value for consistent rendering
 */
export function getColorValue(color: string): string {
  if (!color || color.trim() === '') return 'transparent';
  
  const normalized = color.toLowerCase().trim();
  
  // Handle "none" explicitly
  if (normalized === 'none') return 'transparent';
  
  // If it's already a hex color, normalize and return it
  if (isHexColor(color)) return color.toUpperCase();
  
  // Check if it's a color code and translate it
  let colorToLookup = color;
  if (normalized.startsWith('color')) {
    const translated = PANORAMA_COLOR_CODE_MAP[normalized];
    if (translated) colorToLookup = translated;
  }
  
  // Look up in comprehensive Panorama color map
  const hexValue = PANORAMA_COLOR_MAP[colorToLookup.toLowerCase().trim()] || 
                   PANORAMA_COLOR_MAP[colorToLookup] || 
                   PANORAMA_COLOR_MAP[colorToLookup.trim()];
  if (hexValue) return hexValue;
  
  // If it looks like a hex color but missing #, add it
  if (/^[0-9A-Fa-f]{6}$/.test(normalized)) {
    return `#${normalized.toUpperCase()}`;
  }
  
  // Fallback
  console.warn(`Panorama color "${color}" not found in color map, using transparent`);
  return 'transparent';
}

/**
 * Get status color configuration
 */
export function getStatusColors(status: 'healthy' | 'warning' | 'critical' | 'info' | 'neutral') {
  return STATUS_COLORS[status] || STATUS_COLORS.neutral;
}

/**
 * Get Tailwind background class for a color (if available)
 */
export function getTailwindBgClass(color: string): string | null {
  const normalized = color.toLowerCase().trim();
  
  const tailwindMap: Record<string, string> = {
    'red': 'bg-red-500',
    'green': 'bg-green-500',
    'blue': 'bg-blue-500',
    'yellow': 'bg-yellow-500',
    'orange': 'bg-orange-500',
    'purple': 'bg-purple-500',
    'pink': 'bg-pink-500',
    'cyan': 'bg-cyan-500',
    'indigo': 'bg-indigo-500',
    'teal': 'bg-teal-500',
    'gray': 'bg-gray-500',
    'lime': 'bg-lime-500',
    'emerald': 'bg-emerald-500',
    'amber': 'bg-amber-500',
    'violet': 'bg-violet-500',
    'fuchsia': 'bg-fuchsia-500',
    'rose': 'bg-rose-500',
    'sky': 'bg-sky-500',
    'slate': 'bg-slate-500',
    'zinc': 'bg-zinc-500',
    'neutral': 'bg-neutral-500',
    'stone': 'bg-stone-500',
    'black': 'bg-black',
  };
  
  return tailwindMap[normalized] || null;
}

/**
 * Get Tailwind classes for tag badges with background, border, and text colors
 */
export function getTagBadgeClasses(color: string): string {
  const normalized = color.toLowerCase().trim();
  
  const badgeMap: Record<string, string> = {
    'red': 'bg-red-500/20 border-red-500/30 text-red-400',
    'green': 'bg-green-500/20 border-green-500/30 text-green-400',
    'blue': 'bg-blue-500/20 border-blue-500/30 text-blue-400',
    'yellow': 'bg-yellow-500/20 border-yellow-500/30 text-yellow-400',
    'orange': 'bg-orange-500/20 border-orange-500/30 text-orange-400',
    'purple': 'bg-purple-500/20 border-purple-500/30 text-purple-400',
    'pink': 'bg-pink-500/20 border-pink-500/30 text-pink-400',
    'cyan': 'bg-cyan-500/20 border-cyan-500/30 text-cyan-400',
    'indigo': 'bg-indigo-500/20 border-indigo-500/30 text-indigo-400',
    'teal': 'bg-teal-500/20 border-teal-500/30 text-teal-400',
    'gray': 'bg-gray-500/20 border-gray-500/30 text-gray-400',
    'lime': 'bg-lime-500/20 border-lime-500/30 text-lime-400',
    'emerald': 'bg-emerald-500/20 border-emerald-500/30 text-emerald-400',
    'amber': 'bg-amber-500/20 border-amber-500/30 text-amber-400',
    'violet': 'bg-violet-500/20 border-violet-500/30 text-violet-400',
    'fuchsia': 'bg-fuchsia-500/20 border-fuchsia-500/30 text-fuchsia-400',
    'rose': 'bg-rose-500/20 border-rose-500/30 text-rose-400',
    'sky': 'bg-sky-500/20 border-sky-500/30 text-sky-400',
    'slate': 'bg-slate-500/20 border-slate-500/30 text-slate-400',
  };
  
  return badgeMap[normalized] || 'bg-slate-500/20 border-slate-500/30 text-slate-400';
}

/**
 * Generate CSS custom properties for a color
 */
export function getColorCSSVariables(color: string): Record<string, string> {
  const hex = getColorValue(color);
  
  return {
    '--color-primary': hex,
    '--color-bg': `${hex}1a`,      // 10% opacity
    '--color-border': `${hex}4d`,  // 30% opacity
    '--color-glow': `${hex}66`,    // 40% opacity
  };
}

/**
 * Determine if a color is light or dark for contrast calculations
 */
export function isLightColor(color: string): boolean {
  const hex = getColorValue(color);
  if (!hex || hex === 'transparent') return false;
  
  // Remove # if present
  const cleanHex = hex.replace('#', '');
  
  // Convert to RGB
  const r = parseInt(cleanHex.substring(0, 2), 16);
  const g = parseInt(cleanHex.substring(2, 4), 16);
  const b = parseInt(cleanHex.substring(4, 6), 16);
  
  // Calculate luminance
  const luminance = (0.299 * r + 0.587 * g + 0.114 * b) / 255;
  
  return luminance > 0.5;
}

/**
 * Get contrasting text color for a background
 */
export function getContrastingTextColor(backgroundColor: string): string {
  return isLightColor(backgroundColor) ? '#0f172a' : '#f1f5f9';
}