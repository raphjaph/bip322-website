import path from "path";
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  root: "src",
  build: {
    outDir: '../dist',
    emptyOutDir: true
  },
  plugins: [
    react()
  ],
  optimizeDeps: {
    exclude: ['@omnisat/lasereyes']
  },
  server: {
    headers: {
      'Cross-Origin-Opener-Policy': 'same-origin',
      'Cross-Origin-Embedder-Policy': 'require-corp'
    }
  },
  resolve: {
    alias: {
      "@": path.resolve(__dirname, "./src"),
    },
  },
});
