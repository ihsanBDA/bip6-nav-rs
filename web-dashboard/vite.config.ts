import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  base: '/ui/',
  plugins: [react()],
  server: {
    proxy: {
      '/nav': 'http://127.0.0.1:8765',
      '/map.png': 'http://127.0.0.1:8765',
      '/route-pack': 'http://127.0.0.1:8765',
      '/api': 'http://127.0.0.1:8765',
    },
  },
  build: {
    outDir: 'dist',
    emptyOutDir: true,
  },
});
