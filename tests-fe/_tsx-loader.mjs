/**
 * Harness render component cho test: node không đọc được .tsx.
 *
 * Dùng esbuild đã có sẵn trong store của pnpm (transitive của vite) nên không
 * phải `pnpm add` gì — store là read-only trong môi trường này.
 *
 * Giới hạn có chủ ý: chỉ render ra markup (react-dom/server). Không có DOM, nên
 * test kiểu này trả lời được "component vẽ ra gì", không trả lời được "cuộn có
 * đúng không" — phần sau phải kiểm tay trong webview thật.
 */
import { readFileSync, existsSync } from 'node:fs';
import { readdirSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { createRequire } from 'node:module';
import path from 'node:path';

const require = createRequire(import.meta.url);
const HERE = path.dirname(fileURLToPath(import.meta.url));

/**
 * Tìm esbuild trong store của pnpm mà không pin version.
 *
 * Pin cứng thì lần vite nâng esbuild là test gãy vì lý do không liên quan gì
 * tới code đang được test.
 */
function findEsbuild() {
  const store = path.resolve(HERE, '../node_modules/.pnpm');
  const dirs = readdirSync(store)
    .filter((d) => d.startsWith('esbuild@'))
    .sort()
    .reverse();
  for (const d of dirs) {
    const entry = path.join(store, d, 'node_modules/esbuild/lib/main.js');
    if (existsSync(entry)) return entry;
  }
  throw new Error('Không tìm thấy esbuild trong node_modules/.pnpm — test component cần nó (đi kèm vite).');
}

const esbuild = require(findEsbuild());

/** Thêm đuôi khi import không ghi đuôi (`.ts`/`.tsx`/`index`). */
function tryExtensions(file) {
  for (const ext of ['.ts', '.tsx', '/index.ts', '/index.tsx']) {
    if (existsSync(file + ext)) return file + ext;
  }
  return null;
}

export function resolve(specifier, context, nextResolve) {
  if (specifier.startsWith('.') || specifier.startsWith('/')) {
    const base = context.parentURL
      ? path.dirname(fileURLToPath(context.parentURL))
      : process.cwd();
    const resolved = tryExtensions(path.resolve(base, specifier));
    if (resolved) return nextResolve(pathToFileURL(resolved).href, context);
  }
  return nextResolve(specifier, context);
}

export function load(url, context, nextLoad) {
  if (url.endsWith('.tsx')) {
    const source = readFileSync(fileURLToPath(url), 'utf8');
    const out = esbuild.transformSync(source, {
      loader: 'tsx',
      format: 'esm',
      jsx: 'automatic',
      target: 'node22',
    });
    return { format: 'module', source: out.code, shortCircuit: true };
  }
  return nextLoad(url, context);
}