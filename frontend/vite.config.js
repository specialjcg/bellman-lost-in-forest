import { defineConfig } from 'vite'
import elmPlugin from 'vite-plugin-elm'

// Tauri drives this dev server: fixed port, terminal output kept.
// The Elm time-travel debugger does not open inside a Tauri webview.
export default defineConfig({
  plugins: [elmPlugin({ debug: false })],
  clearScreen: false,
  server: {
    port: 1421,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**'] },
  },
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    target: 'es2021',
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
  },
})
