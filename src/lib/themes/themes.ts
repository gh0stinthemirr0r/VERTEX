/**
 * VERTEX Theme System
 *
 * 20 beautiful, unique themes for the application.
 * Each theme defines colors for all UI elements including:
 * - Primary and secondary accent colors
 * - Border racing lights
 * - Section title colors
 * - Button colors
 * - Background colors
 * - Glows and effects
 */

export interface Theme {
	id: string;
	name: string;
	description: string;
	category: 'dark' | 'vibrant' | 'elegant' | 'nature' | 'retro';
	colors: {
		// Primary neon colors
		primary: string;
		secondary: string;
		accent: string;

		// Glow variants (with alpha)
		primaryGlow: string;
		secondaryGlow: string;

		// Background colors
		bgPrimary: string;
		bgSecondary: string;
		bgTertiary: string;
		bgElevated: string;

		// Glass effects
		glassBg: string;
		glassBorder: string;
		glassBorderHover: string;

		// Text colors
		textPrimary: string;
		textSecondary: string;
		textTertiary: string;

		// Border colors
		borderPrimary: string;
		borderSecondary: string;

		// Semantic colors
		success: string;
		warning: string;
		error: string;
		info: string;

		// Racing light colors
		racingPrimary: string;
		racingSecondary: string;

		// Title animation colors (for VERTEX title)
		titleStart: string;
		titleEnd: string;

		// Section header streaming color
		sectionStream: string;

		// Scrollbar colors
		scrollbarThumb: string;
		scrollbarTrack: string;
	};
}

export const themes: Theme[] = [
	// ═══════════════════════════════════════════════════════════════════════════
	// 1. GHOST (Default) - Cyan & Violet
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'ghost',
		name: 'Ghost',
		description: 'The original VERTEX theme - Cyan and violet neon',
		category: 'dark',
		colors: {
			primary: '#00f5ff',
			secondary: '#bf00ff',
			accent: '#00ffaa',
			primaryGlow: 'rgba(0, 245, 255, 0.4)',
			secondaryGlow: 'rgba(191, 0, 255, 0.4)',
			bgPrimary: '#0a0e1a',
			bgSecondary: '#0f1424',
			bgTertiary: '#141a2e',
			bgElevated: '#1a2138',
			glassBg: 'rgba(10, 15, 30, 0.65)',
			glassBorder: 'rgba(0, 245, 255, 0.15)',
			glassBorderHover: 'rgba(0, 245, 255, 0.35)',
			textPrimary: '#f0f4ff',
			textSecondary: '#a0aec0',
			textTertiary: '#64748b',
			borderPrimary: 'rgba(0, 245, 255, 0.2)',
			borderSecondary: 'rgba(255, 255, 255, 0.08)',
			success: '#00ffaa',
			warning: '#ffaa00',
			error: '#ff3366',
			info: '#00d4ff',
			racingPrimary: '#00f5ff',
			racingSecondary: '#bf00ff',
			titleStart: '#bf00ff',
			titleEnd: '#00f5ff',
			sectionStream: '#00f5ff',
			scrollbarThumb: 'linear-gradient(180deg, #00f5ff, #bf00ff)',
			scrollbarTrack: '#0f1424'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 2. MIDNIGHT AURORA - Deep blue & Pink
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'midnight-aurora',
		name: 'Midnight Aurora',
		description: 'Northern lights dancing in the night sky',
		category: 'elegant',
		colors: {
			primary: '#60a5fa',
			secondary: '#f472b6',
			accent: '#a78bfa',
			primaryGlow: 'rgba(96, 165, 250, 0.4)',
			secondaryGlow: 'rgba(244, 114, 182, 0.4)',
			bgPrimary: '#0c0a1a',
			bgSecondary: '#12101f',
			bgTertiary: '#1a1730',
			bgElevated: '#221e3d',
			glassBg: 'rgba(12, 10, 26, 0.65)',
			glassBorder: 'rgba(96, 165, 250, 0.15)',
			glassBorderHover: 'rgba(96, 165, 250, 0.35)',
			textPrimary: '#f0f4ff',
			textSecondary: '#a0aec0',
			textTertiary: '#64748b',
			borderPrimary: 'rgba(96, 165, 250, 0.2)',
			borderSecondary: 'rgba(255, 255, 255, 0.08)',
			success: '#34d399',
			warning: '#fbbf24',
			error: '#f87171',
			info: '#60a5fa',
			racingPrimary: '#60a5fa',
			racingSecondary: '#f472b6',
			titleStart: '#f472b6',
			titleEnd: '#60a5fa',
			sectionStream: '#a78bfa',
			scrollbarThumb: 'linear-gradient(180deg, #60a5fa, #f472b6)',
			scrollbarTrack: '#12101f'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 3. CYBER SUNSET - Orange & Pink
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'cyber-sunset',
		name: 'Cyber Sunset',
		description: 'Blazing sunset over a neon cityscape',
		category: 'vibrant',
		colors: {
			primary: '#fb923c',
			secondary: '#ec4899',
			accent: '#fbbf24',
			primaryGlow: 'rgba(251, 146, 60, 0.4)',
			secondaryGlow: 'rgba(236, 72, 153, 0.4)',
			bgPrimary: '#1a0a0a',
			bgSecondary: '#1f0f0f',
			bgTertiary: '#2a1515',
			bgElevated: '#351c1c',
			glassBg: 'rgba(26, 10, 10, 0.65)',
			glassBorder: 'rgba(251, 146, 60, 0.15)',
			glassBorderHover: 'rgba(251, 146, 60, 0.35)',
			textPrimary: '#fff5f0',
			textSecondary: '#c0a8a0',
			textTertiary: '#8b6b64',
			borderPrimary: 'rgba(251, 146, 60, 0.2)',
			borderSecondary: 'rgba(255, 255, 255, 0.08)',
			success: '#4ade80',
			warning: '#fbbf24',
			error: '#ef4444',
			info: '#fb923c',
			racingPrimary: '#fb923c',
			racingSecondary: '#ec4899',
			titleStart: '#ec4899',
			titleEnd: '#fb923c',
			sectionStream: '#fbbf24',
			scrollbarThumb: 'linear-gradient(180deg, #fb923c, #ec4899)',
			scrollbarTrack: '#1f0f0f'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 4. NEON MATRIX - Green & Lime
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'neon-matrix',
		name: 'Neon Matrix',
		description: 'Digital rain in the machine world',
		category: 'dark',
		colors: {
			primary: '#22c55e',
			secondary: '#84cc16',
			accent: '#10b981',
			primaryGlow: 'rgba(34, 197, 94, 0.4)',
			secondaryGlow: 'rgba(132, 204, 22, 0.4)',
			bgPrimary: '#040a04',
			bgSecondary: '#081008',
			bgTertiary: '#0f180f',
			bgElevated: '#162016',
			glassBg: 'rgba(4, 10, 4, 0.65)',
			glassBorder: 'rgba(34, 197, 94, 0.15)',
			glassBorderHover: 'rgba(34, 197, 94, 0.35)',
			textPrimary: '#e8ffe8',
			textSecondary: '#90c090',
			textTertiary: '#5a8a5a',
			borderPrimary: 'rgba(34, 197, 94, 0.2)',
			borderSecondary: 'rgba(132, 204, 22, 0.08)',
			success: '#22c55e',
			warning: '#eab308',
			error: '#ef4444',
			info: '#22d3ee',
			racingPrimary: '#22c55e',
			racingSecondary: '#84cc16',
			titleStart: '#84cc16',
			titleEnd: '#22c55e',
			sectionStream: '#10b981',
			scrollbarThumb: 'linear-gradient(180deg, #22c55e, #84cc16)',
			scrollbarTrack: '#081008'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 5. ARCTIC FROST - Ice Blue & White
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'arctic-frost',
		name: 'Arctic Frost',
		description: 'Frozen beauty of the polar ice caps',
		category: 'elegant',
		colors: {
			primary: '#7dd3fc',
			secondary: '#e0f2fe',
			accent: '#38bdf8',
			primaryGlow: 'rgba(125, 211, 252, 0.4)',
			secondaryGlow: 'rgba(224, 242, 254, 0.3)',
			bgPrimary: '#0a1520',
			bgSecondary: '#0f1a28',
			bgTertiary: '#152030',
			bgElevated: '#1c2838',
			glassBg: 'rgba(10, 21, 32, 0.65)',
			glassBorder: 'rgba(125, 211, 252, 0.15)',
			glassBorderHover: 'rgba(125, 211, 252, 0.35)',
			textPrimary: '#f0f9ff',
			textSecondary: '#94a3b8',
			textTertiary: '#64748b',
			borderPrimary: 'rgba(125, 211, 252, 0.2)',
			borderSecondary: 'rgba(255, 255, 255, 0.1)',
			success: '#34d399',
			warning: '#fbbf24',
			error: '#f87171',
			info: '#7dd3fc',
			racingPrimary: '#7dd3fc',
			racingSecondary: '#e0f2fe',
			titleStart: '#e0f2fe',
			titleEnd: '#38bdf8',
			sectionStream: '#7dd3fc',
			scrollbarThumb: 'linear-gradient(180deg, #7dd3fc, #38bdf8)',
			scrollbarTrack: '#0f1a28'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 6. BLOOD MOON - Deep Red & Crimson
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'blood-moon',
		name: 'Blood Moon',
		description: 'Ominous lunar eclipse in crimson',
		category: 'dark',
		colors: {
			primary: '#ef4444',
			secondary: '#dc2626',
			accent: '#f87171',
			primaryGlow: 'rgba(239, 68, 68, 0.4)',
			secondaryGlow: 'rgba(220, 38, 38, 0.4)',
			bgPrimary: '#1a0808',
			bgSecondary: '#200a0a',
			bgTertiary: '#2a1010',
			bgElevated: '#351515',
			glassBg: 'rgba(26, 8, 8, 0.65)',
			glassBorder: 'rgba(239, 68, 68, 0.15)',
			glassBorderHover: 'rgba(239, 68, 68, 0.35)',
			textPrimary: '#fff0f0',
			textSecondary: '#c8a0a0',
			textTertiary: '#8a6464',
			borderPrimary: 'rgba(239, 68, 68, 0.2)',
			borderSecondary: 'rgba(255, 200, 200, 0.08)',
			success: '#4ade80',
			warning: '#fbbf24',
			error: '#ef4444',
			info: '#f87171',
			racingPrimary: '#ef4444',
			racingSecondary: '#dc2626',
			titleStart: '#dc2626',
			titleEnd: '#ef4444',
			sectionStream: '#f87171',
			scrollbarThumb: 'linear-gradient(180deg, #ef4444, #dc2626)',
			scrollbarTrack: '#200a0a'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 7. ELECTRIC DREAM - Purple & Blue Electric
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'electric-dream',
		name: 'Electric Dream',
		description: 'Surreal electric currents in motion',
		category: 'vibrant',
		colors: {
			primary: '#8b5cf6',
			secondary: '#3b82f6',
			accent: '#a78bfa',
			primaryGlow: 'rgba(139, 92, 246, 0.4)',
			secondaryGlow: 'rgba(59, 130, 246, 0.4)',
			bgPrimary: '#0c0818',
			bgSecondary: '#100c20',
			bgTertiary: '#181430',
			bgElevated: '#201c40',
			glassBg: 'rgba(12, 8, 24, 0.65)',
			glassBorder: 'rgba(139, 92, 246, 0.15)',
			glassBorderHover: 'rgba(139, 92, 246, 0.35)',
			textPrimary: '#f5f0ff',
			textSecondary: '#b0a0c8',
			textTertiary: '#7a6a98',
			borderPrimary: 'rgba(139, 92, 246, 0.2)',
			borderSecondary: 'rgba(255, 255, 255, 0.08)',
			success: '#34d399',
			warning: '#fbbf24',
			error: '#f87171',
			info: '#8b5cf6',
			racingPrimary: '#8b5cf6',
			racingSecondary: '#3b82f6',
			titleStart: '#3b82f6',
			titleEnd: '#8b5cf6',
			sectionStream: '#a78bfa',
			scrollbarThumb: 'linear-gradient(180deg, #8b5cf6, #3b82f6)',
			scrollbarTrack: '#100c20'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 8. GOLDEN HOUR - Gold & Amber
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'golden-hour',
		name: 'Golden Hour',
		description: 'Warm luxury of golden sunlight',
		category: 'elegant',
		colors: {
			primary: '#fbbf24',
			secondary: '#f59e0b',
			accent: '#fcd34d',
			primaryGlow: 'rgba(251, 191, 36, 0.4)',
			secondaryGlow: 'rgba(245, 158, 11, 0.4)',
			bgPrimary: '#1a1408',
			bgSecondary: '#201a0c',
			bgTertiary: '#282010',
			bgElevated: '#322815',
			glassBg: 'rgba(26, 20, 8, 0.65)',
			glassBorder: 'rgba(251, 191, 36, 0.15)',
			glassBorderHover: 'rgba(251, 191, 36, 0.35)',
			textPrimary: '#fffbf0',
			textSecondary: '#c8b890',
			textTertiary: '#8a7a58',
			borderPrimary: 'rgba(251, 191, 36, 0.2)',
			borderSecondary: 'rgba(255, 230, 180, 0.08)',
			success: '#4ade80',
			warning: '#fbbf24',
			error: '#ef4444',
			info: '#fcd34d',
			racingPrimary: '#fbbf24',
			racingSecondary: '#f59e0b',
			titleStart: '#f59e0b',
			titleEnd: '#fbbf24',
			sectionStream: '#fcd34d',
			scrollbarThumb: 'linear-gradient(180deg, #fbbf24, #f59e0b)',
			scrollbarTrack: '#201a0c'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 9. OCEAN ABYSS - Deep Teal & Aqua
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'ocean-abyss',
		name: 'Ocean Abyss',
		description: 'Mysteries of the deep sea',
		category: 'nature',
		colors: {
			primary: '#14b8a6',
			secondary: '#06b6d4',
			accent: '#2dd4bf',
			primaryGlow: 'rgba(20, 184, 166, 0.4)',
			secondaryGlow: 'rgba(6, 182, 212, 0.4)',
			bgPrimary: '#041210',
			bgSecondary: '#081815',
			bgTertiary: '#0c201c',
			bgElevated: '#102824',
			glassBg: 'rgba(4, 18, 16, 0.65)',
			glassBorder: 'rgba(20, 184, 166, 0.15)',
			glassBorderHover: 'rgba(20, 184, 166, 0.35)',
			textPrimary: '#f0fffc',
			textSecondary: '#90c8c0',
			textTertiary: '#5a8a82',
			borderPrimary: 'rgba(20, 184, 166, 0.2)',
			borderSecondary: 'rgba(180, 255, 245, 0.08)',
			success: '#2dd4bf',
			warning: '#fbbf24',
			error: '#f87171',
			info: '#06b6d4',
			racingPrimary: '#14b8a6',
			racingSecondary: '#06b6d4',
			titleStart: '#06b6d4',
			titleEnd: '#14b8a6',
			sectionStream: '#2dd4bf',
			scrollbarThumb: 'linear-gradient(180deg, #14b8a6, #06b6d4)',
			scrollbarTrack: '#081815'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 10. TOXIC WASTE - Green & Yellow Radioactive
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'toxic-waste',
		name: 'Toxic Waste',
		description: 'Glowing radioactive energy',
		category: 'vibrant',
		colors: {
			primary: '#a3e635',
			secondary: '#facc15',
			accent: '#bef264',
			primaryGlow: 'rgba(163, 230, 53, 0.4)',
			secondaryGlow: 'rgba(250, 204, 21, 0.4)',
			bgPrimary: '#0a0f04',
			bgSecondary: '#0f1508',
			bgTertiary: '#151f0c',
			bgElevated: '#1c2810',
			glassBg: 'rgba(10, 15, 4, 0.65)',
			glassBorder: 'rgba(163, 230, 53, 0.15)',
			glassBorderHover: 'rgba(163, 230, 53, 0.35)',
			textPrimary: '#f8fff0',
			textSecondary: '#b0c890',
			textTertiary: '#7a8a58',
			borderPrimary: 'rgba(163, 230, 53, 0.2)',
			borderSecondary: 'rgba(200, 255, 150, 0.08)',
			success: '#a3e635',
			warning: '#facc15',
			error: '#ef4444',
			info: '#bef264',
			racingPrimary: '#a3e635',
			racingSecondary: '#facc15',
			titleStart: '#facc15',
			titleEnd: '#a3e635',
			sectionStream: '#bef264',
			scrollbarThumb: 'linear-gradient(180deg, #a3e635, #facc15)',
			scrollbarTrack: '#0f1508'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 11. ROSE GOLD - Pink & Gold Luxury
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'rose-gold',
		name: 'Rose Gold',
		description: 'Elegant luxury of rose and gold',
		category: 'elegant',
		colors: {
			primary: '#f472b6',
			secondary: '#fbbf24',
			accent: '#fb7185',
			primaryGlow: 'rgba(244, 114, 182, 0.4)',
			secondaryGlow: 'rgba(251, 191, 36, 0.4)',
			bgPrimary: '#1a0c14',
			bgSecondary: '#20101a',
			bgTertiary: '#281520',
			bgElevated: '#321a28',
			glassBg: 'rgba(26, 12, 20, 0.65)',
			glassBorder: 'rgba(244, 114, 182, 0.15)',
			glassBorderHover: 'rgba(244, 114, 182, 0.35)',
			textPrimary: '#fff0f8',
			textSecondary: '#c8a0b0',
			textTertiary: '#8a6478',
			borderPrimary: 'rgba(244, 114, 182, 0.2)',
			borderSecondary: 'rgba(255, 200, 220, 0.08)',
			success: '#34d399',
			warning: '#fbbf24',
			error: '#f87171',
			info: '#f472b6',
			racingPrimary: '#f472b6',
			racingSecondary: '#fbbf24',
			titleStart: '#fbbf24',
			titleEnd: '#f472b6',
			sectionStream: '#fb7185',
			scrollbarThumb: 'linear-gradient(180deg, #f472b6, #fbbf24)',
			scrollbarTrack: '#20101a'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 12. ULTRAVIOLET - Deep Purple & Violet
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'ultraviolet',
		name: 'Ultraviolet',
		description: 'Beyond the visible spectrum',
		category: 'dark',
		colors: {
			primary: '#a855f7',
			secondary: '#7c3aed',
			accent: '#c084fc',
			primaryGlow: 'rgba(168, 85, 247, 0.4)',
			secondaryGlow: 'rgba(124, 58, 237, 0.4)',
			bgPrimary: '#0c0610',
			bgSecondary: '#100a18',
			bgTertiary: '#180f22',
			bgElevated: '#20142c',
			glassBg: 'rgba(12, 6, 16, 0.65)',
			glassBorder: 'rgba(168, 85, 247, 0.15)',
			glassBorderHover: 'rgba(168, 85, 247, 0.35)',
			textPrimary: '#faf5ff',
			textSecondary: '#b8a0c8',
			textTertiary: '#7a6490',
			borderPrimary: 'rgba(168, 85, 247, 0.2)',
			borderSecondary: 'rgba(220, 180, 255, 0.08)',
			success: '#34d399',
			warning: '#fbbf24',
			error: '#f87171',
			info: '#c084fc',
			racingPrimary: '#a855f7',
			racingSecondary: '#7c3aed',
			titleStart: '#7c3aed',
			titleEnd: '#a855f7',
			sectionStream: '#c084fc',
			scrollbarThumb: 'linear-gradient(180deg, #a855f7, #7c3aed)',
			scrollbarTrack: '#100a18'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 13. SYNTHWAVE - Pink & Blue Retro
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'synthwave',
		name: 'Synthwave',
		description: 'Retro-futuristic 80s vibes',
		category: 'retro',
		colors: {
			primary: '#f0abfc',
			secondary: '#38bdf8',
			accent: '#e879f9',
			primaryGlow: 'rgba(240, 171, 252, 0.4)',
			secondaryGlow: 'rgba(56, 189, 248, 0.4)',
			bgPrimary: '#120818',
			bgSecondary: '#180c20',
			bgTertiary: '#201028',
			bgElevated: '#281432',
			glassBg: 'rgba(18, 8, 24, 0.65)',
			glassBorder: 'rgba(240, 171, 252, 0.15)',
			glassBorderHover: 'rgba(240, 171, 252, 0.35)',
			textPrimary: '#fff5fc',
			textSecondary: '#c8a8c0',
			textTertiary: '#8a6882',
			borderPrimary: 'rgba(240, 171, 252, 0.2)',
			borderSecondary: 'rgba(255, 200, 240, 0.08)',
			success: '#34d399',
			warning: '#fbbf24',
			error: '#fb7185',
			info: '#38bdf8',
			racingPrimary: '#f0abfc',
			racingSecondary: '#38bdf8',
			titleStart: '#38bdf8',
			titleEnd: '#f0abfc',
			sectionStream: '#e879f9',
			scrollbarThumb: 'linear-gradient(180deg, #f0abfc, #38bdf8)',
			scrollbarTrack: '#180c20'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 14. FOREST GLOW - Green & Brown Natural
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'forest-glow',
		name: 'Forest Glow',
		description: 'Bioluminescent forest at night',
		category: 'nature',
		colors: {
			primary: '#4ade80',
			secondary: '#a3a380',
			accent: '#86efac',
			primaryGlow: 'rgba(74, 222, 128, 0.4)',
			secondaryGlow: 'rgba(163, 163, 128, 0.4)',
			bgPrimary: '#0a100a',
			bgSecondary: '#0f150f',
			bgTertiary: '#141c14',
			bgElevated: '#1a241a',
			glassBg: 'rgba(10, 16, 10, 0.65)',
			glassBorder: 'rgba(74, 222, 128, 0.15)',
			glassBorderHover: 'rgba(74, 222, 128, 0.35)',
			textPrimary: '#f0fff0',
			textSecondary: '#a0c0a0',
			textTertiary: '#608060',
			borderPrimary: 'rgba(74, 222, 128, 0.2)',
			borderSecondary: 'rgba(180, 220, 180, 0.08)',
			success: '#4ade80',
			warning: '#fbbf24',
			error: '#f87171',
			info: '#86efac',
			racingPrimary: '#4ade80',
			racingSecondary: '#a3a380',
			titleStart: '#a3a380',
			titleEnd: '#4ade80',
			sectionStream: '#86efac',
			scrollbarThumb: 'linear-gradient(180deg, #4ade80, #a3a380)',
			scrollbarTrack: '#0f150f'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 15. CRIMSON NIGHT - Red & Black Dark
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'crimson-night',
		name: 'Crimson Night',
		description: 'Dark elegance with crimson accents',
		category: 'dark',
		colors: {
			primary: '#f43f5e',
			secondary: '#be123c',
			accent: '#fb7185',
			primaryGlow: 'rgba(244, 63, 94, 0.4)',
			secondaryGlow: 'rgba(190, 18, 60, 0.4)',
			bgPrimary: '#0f0505',
			bgSecondary: '#140808',
			bgTertiary: '#1a0c0c',
			bgElevated: '#221010',
			glassBg: 'rgba(15, 5, 5, 0.65)',
			glassBorder: 'rgba(244, 63, 94, 0.15)',
			glassBorderHover: 'rgba(244, 63, 94, 0.35)',
			textPrimary: '#fff5f5',
			textSecondary: '#c8a0a0',
			textTertiary: '#8a6060',
			borderPrimary: 'rgba(244, 63, 94, 0.2)',
			borderSecondary: 'rgba(255, 180, 180, 0.08)',
			success: '#34d399',
			warning: '#fbbf24',
			error: '#f43f5e',
			info: '#fb7185',
			racingPrimary: '#f43f5e',
			racingSecondary: '#be123c',
			titleStart: '#be123c',
			titleEnd: '#f43f5e',
			sectionStream: '#fb7185',
			scrollbarThumb: 'linear-gradient(180deg, #f43f5e, #be123c)',
			scrollbarTrack: '#140808'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 16. AZURE STORM - Blue & Cyan Storm
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'azure-storm',
		name: 'Azure Storm',
		description: 'Electric blue lightning storm',
		category: 'vibrant',
		colors: {
			primary: '#3b82f6',
			secondary: '#06b6d4',
			accent: '#60a5fa',
			primaryGlow: 'rgba(59, 130, 246, 0.4)',
			secondaryGlow: 'rgba(6, 182, 212, 0.4)',
			bgPrimary: '#050a14',
			bgSecondary: '#080f1a',
			bgTertiary: '#0c1422',
			bgElevated: '#10182a',
			glassBg: 'rgba(5, 10, 20, 0.65)',
			glassBorder: 'rgba(59, 130, 246, 0.15)',
			glassBorderHover: 'rgba(59, 130, 246, 0.35)',
			textPrimary: '#f0f8ff',
			textSecondary: '#90b0c8',
			textTertiary: '#5878a0',
			borderPrimary: 'rgba(59, 130, 246, 0.2)',
			borderSecondary: 'rgba(180, 210, 255, 0.08)',
			success: '#34d399',
			warning: '#fbbf24',
			error: '#f87171',
			info: '#3b82f6',
			racingPrimary: '#3b82f6',
			racingSecondary: '#06b6d4',
			titleStart: '#06b6d4',
			titleEnd: '#3b82f6',
			sectionStream: '#60a5fa',
			scrollbarThumb: 'linear-gradient(180deg, #3b82f6, #06b6d4)',
			scrollbarTrack: '#080f1a'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 17. SAKURA - Pink & White Japanese
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'sakura',
		name: 'Sakura',
		description: 'Delicate cherry blossom petals',
		category: 'elegant',
		colors: {
			primary: '#f9a8d4',
			secondary: '#fce7f3',
			accent: '#f472b6',
			primaryGlow: 'rgba(249, 168, 212, 0.4)',
			secondaryGlow: 'rgba(252, 231, 243, 0.3)',
			bgPrimary: '#140a10',
			bgSecondary: '#1a0f15',
			bgTertiary: '#20141a',
			bgElevated: '#281820',
			glassBg: 'rgba(20, 10, 16, 0.65)',
			glassBorder: 'rgba(249, 168, 212, 0.15)',
			glassBorderHover: 'rgba(249, 168, 212, 0.35)',
			textPrimary: '#fff8fc',
			textSecondary: '#c8b0bc',
			textTertiary: '#8a7080',
			borderPrimary: 'rgba(249, 168, 212, 0.2)',
			borderSecondary: 'rgba(255, 220, 240, 0.1)',
			success: '#34d399',
			warning: '#fbbf24',
			error: '#fb7185',
			info: '#f9a8d4',
			racingPrimary: '#f9a8d4',
			racingSecondary: '#fce7f3',
			titleStart: '#fce7f3',
			titleEnd: '#f472b6',
			sectionStream: '#f9a8d4',
			scrollbarThumb: 'linear-gradient(180deg, #f9a8d4, #f472b6)',
			scrollbarTrack: '#1a0f15'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 18. CARBON FIBER - Gray & Silver Industrial
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'carbon-fiber',
		name: 'Carbon Fiber',
		description: 'Industrial precision and strength',
		category: 'dark',
		colors: {
			primary: '#94a3b8',
			secondary: '#64748b',
			accent: '#cbd5e1',
			primaryGlow: 'rgba(148, 163, 184, 0.4)',
			secondaryGlow: 'rgba(100, 116, 139, 0.4)',
			bgPrimary: '#0a0a0c',
			bgSecondary: '#0f0f12',
			bgTertiary: '#151518',
			bgElevated: '#1a1a1e',
			glassBg: 'rgba(10, 10, 12, 0.65)',
			glassBorder: 'rgba(148, 163, 184, 0.15)',
			glassBorderHover: 'rgba(148, 163, 184, 0.35)',
			textPrimary: '#f8fafc',
			textSecondary: '#94a3b8',
			textTertiary: '#64748b',
			borderPrimary: 'rgba(148, 163, 184, 0.2)',
			borderSecondary: 'rgba(200, 210, 220, 0.08)',
			success: '#34d399',
			warning: '#fbbf24',
			error: '#f87171',
			info: '#94a3b8',
			racingPrimary: '#94a3b8',
			racingSecondary: '#64748b',
			titleStart: '#64748b',
			titleEnd: '#cbd5e1',
			sectionStream: '#94a3b8',
			scrollbarThumb: 'linear-gradient(180deg, #94a3b8, #64748b)',
			scrollbarTrack: '#0f0f12'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 19. SOLAR FLARE - Yellow & Orange Fiery
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'solar-flare',
		name: 'Solar Flare',
		description: 'Intense energy of the sun',
		category: 'vibrant',
		colors: {
			primary: '#facc15',
			secondary: '#f97316',
			accent: '#fde047',
			primaryGlow: 'rgba(250, 204, 21, 0.4)',
			secondaryGlow: 'rgba(249, 115, 22, 0.4)',
			bgPrimary: '#140f04',
			bgSecondary: '#1a1408',
			bgTertiary: '#22180c',
			bgElevated: '#2a2010',
			glassBg: 'rgba(20, 15, 4, 0.65)',
			glassBorder: 'rgba(250, 204, 21, 0.15)',
			glassBorderHover: 'rgba(250, 204, 21, 0.35)',
			textPrimary: '#fffdf5',
			textSecondary: '#c8b890',
			textTertiary: '#8a7858',
			borderPrimary: 'rgba(250, 204, 21, 0.2)',
			borderSecondary: 'rgba(255, 230, 150, 0.08)',
			success: '#4ade80',
			warning: '#facc15',
			error: '#ef4444',
			info: '#fde047',
			racingPrimary: '#facc15',
			racingSecondary: '#f97316',
			titleStart: '#f97316',
			titleEnd: '#facc15',
			sectionStream: '#fde047',
			scrollbarThumb: 'linear-gradient(180deg, #facc15, #f97316)',
			scrollbarTrack: '#1a1408'
		}
	},

	// ═══════════════════════════════════════════════════════════════════════════
	// 20. DEEP SPACE - Purple & Blue Cosmic
	// ═══════════════════════════════════════════════════════════════════════════
	{
		id: 'deep-space',
		name: 'Deep Space',
		description: 'Infinite cosmic expanse',
		category: 'dark',
		colors: {
			primary: '#818cf8',
			secondary: '#6366f1',
			accent: '#a5b4fc',
			primaryGlow: 'rgba(129, 140, 248, 0.4)',
			secondaryGlow: 'rgba(99, 102, 241, 0.4)',
			bgPrimary: '#06050c',
			bgSecondary: '#0a0912',
			bgTertiary: '#0f0e18',
			bgElevated: '#14121f',
			glassBg: 'rgba(6, 5, 12, 0.65)',
			glassBorder: 'rgba(129, 140, 248, 0.15)',
			glassBorderHover: 'rgba(129, 140, 248, 0.35)',
			textPrimary: '#f5f5ff',
			textSecondary: '#a0a0c8',
			textTertiary: '#6868a0',
			borderPrimary: 'rgba(129, 140, 248, 0.2)',
			borderSecondary: 'rgba(180, 180, 255, 0.08)',
			success: '#34d399',
			warning: '#fbbf24',
			error: '#f87171',
			info: '#818cf8',
			racingPrimary: '#818cf8',
			racingSecondary: '#6366f1',
			titleStart: '#6366f1',
			titleEnd: '#a5b4fc',
			sectionStream: '#818cf8',
			scrollbarThumb: 'linear-gradient(180deg, #818cf8, #6366f1)',
			scrollbarTrack: '#0a0912'
		}
	}
];

// Helper to get theme by ID
export function getThemeById(id: string): Theme | undefined {
	return themes.find(t => t.id === id);
}

// Get default theme
export function getDefaultTheme(): Theme {
	return themes[0]; // Ghost theme
}

// Get themes by category
export function getThemesByCategory(category: Theme['category']): Theme[] {
	return themes.filter(t => t.category === category);
}

// Category labels
export const categoryLabels: Record<Theme['category'], string> = {
	dark: 'Dark',
	vibrant: 'Vibrant',
	elegant: 'Elegant',
	nature: 'Nature',
	retro: 'Retro'
};
