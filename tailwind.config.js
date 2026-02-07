/** @type {import('tailwindcss').Config} */
export default {
  content: [
    './src/**/*.{html,js,svelte,ts}',
  ],
  theme: {
    extend: {
      colors: {
        // Custom colors for PA-TACENG / CNTRL theme
        'surface': {
          50: '#f8fafc',
          100: '#f1f5f9',
          200: '#e2e8f0',
          300: '#cbd5e1',
          400: '#94a3b8',
          500: '#64748b',
          600: '#475569',
          700: '#334155',
          800: '#1e293b',
          900: '#0f172a',
          950: '#020617',
        },
        // Ghost theme colors for CNTRL pages
        'ghost': {
          'background': '#0a0e1a',
          'bg': '#0f1424',
          'surface': '#141a2e',
          'card': '#1a2138',
          'border': 'rgba(0, 245, 255, 0.2)',
          'muted': '#64748b',
          'text': '#f0f4ff',
        },
        // Neon accent colors
        'neon': {
          'cyan': '#00f5ff',
          'violet': '#bf00ff',
          'magenta': '#ff00aa',
          'electric': '#00ffaa',
          'gold': '#ffd700',
        },
      },
      animation: {
        'pulse-slow': 'pulse 3s cubic-bezier(0.4, 0, 0.6, 1) infinite',
        'glow': 'glow 2s ease-in-out infinite alternate',
      },
      keyframes: {
        glow: {
          '0%': { boxShadow: '0 0 5px rgba(56, 189, 248, 0.5)' },
          '100%': { boxShadow: '0 0 20px rgba(56, 189, 248, 0.8)' },
        },
      },
      backdropBlur: {
        xs: '2px',
      },
    },
  },
  plugins: [],
  corePlugins: {
    preflight: false,
  },
}
