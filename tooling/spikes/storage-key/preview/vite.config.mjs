import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';

export default defineConfig(({ command }) => {
  const publicDir = (command === 'serve' && process.env.HARU_S06_PREVIEWS) || false;

  return {
    root: fileURLToPath(new URL('.', import.meta.url)),
    publicDir,
    define: {
      __S06_CLI_REPORT__: Boolean(publicDir),
      __VUE_OPTIONS_API__: false,
      __VUE_PROD_DEVTOOLS__: false,
      __VUE_PROD_HYDRATION_MISMATCH_DETAILS__: false,
    },
    server: {
      host: '127.0.0.1',
      port: 1421,
      strictPort: true,
      headers: {
        'Content-Security-Policy': [
          "default-src 'self'",
          "connect-src 'self' ws://127.0.0.1:1421 ipc: http://ipc.localhost",
          'worker-src blob:',
          "img-src 'self' blob:",
        ].join('; '),
      },
    },
  };
});
