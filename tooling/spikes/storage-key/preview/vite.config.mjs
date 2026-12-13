import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';

const publicDir = process.env.HARU_S06_PREVIEWS;

if (!publicDir) {
  throw new Error('HARU_S06_PREVIEWS에 s06 verify의 미리보기 출력 경로를 지정하세요.');
}

export default defineConfig({
  root: fileURLToPath(new URL('.', import.meta.url)),
  publicDir,
  server: { host: '127.0.0.1', port: 1420, strictPort: true },
});
