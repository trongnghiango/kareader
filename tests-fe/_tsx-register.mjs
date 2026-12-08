/**
 * Đăng ký harness render trước khi chạy test. Dùng `registerHooks` (đồng bộ,
 * không deprecated) thay cho `module.register()`.
 */
import { registerHooks } from 'node:module';
import { resolve, load } from './_tsx-loader.mjs';

registerHooks({ resolve, load });