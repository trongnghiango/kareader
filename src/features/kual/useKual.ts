/**
 * Chọn, đọc và cài KUAL extension lên Kindle.
 *
 * `openFromPath` tách riêng khỏi `openDialog` để luồng kéo-thả file .zip dùng
 * lại được mà không phải mở hộp thoại.
 */

import { useCallback, useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import type { AppSettings, KualInstallResult, KualPackageInfo } from '../../types';
import { installKualExtension, inspectKualZip } from '../../shared/ipc';

type Notify = (msg: string, type?: 'success' | 'error') => void;

export interface KualApi {
  packageInfo: KualPackageInfo | null;
  isOpen: boolean;
  openDialog: () => Promise<void>;
  openFromPath: (zipPath: string) => Promise<void>;
  close: () => void;
  install: (preserveDb: boolean) => Promise<KualInstallResult>;
}

export function useKual({
  settings,
  notify,
}: {
  settings: AppSettings;
  notify: Notify;
}): KualApi {
  const [packageInfo, setPackageInfo] = useState<KualPackageInfo | null>(null);
  const [isOpen, setIsOpen] = useState(false);

  const openFromPath = useCallback(async (zipPath: string) => {
    const info = await inspectKualZip(zipPath);
    setPackageInfo(info);
    setIsOpen(true);
  }, []);

  const openDialog = useCallback(async () => {
    try {
      const selected = await open({
        multiple: false,
        directory: false,
        filters: [{ name: 'KUAL Extension ZIP', extensions: ['zip'] }],
      });
      if (selected && typeof selected === 'string') {
        notify(`Đang phân tích gói: ${selected.split('/').pop()}...`, 'success');
        await openFromPath(selected);
      }
    } catch (err: any) {
      notify(`Lỗi đọc gói KUAL: ${String(err)}`, 'error');
    }
  }, [notify, openFromPath]);

  const close = useCallback(() => setIsOpen(false), []);

  const install = useCallback(
    async (preserveDb: boolean) => {
      if (!packageInfo) {
        throw new Error('Chưa chọn gói KUAL Extension');
      }
      notify(`Đang tải ${packageInfo.name} sang Kindle qua SFTP...`, 'success');
      const result = await installKualExtension({
        ip: settings.kindle_ip,
        port: settings.kindle_port,
        user: settings.kindle_user,
        password: settings.kindle_password,
        zipPath: packageInfo.zip_path,
        preserveDb,
      });
      notify(`Đã cài đặt thành công ${packageInfo.name} vào Kindle!`, 'success');
      return result;
    },
    [packageInfo, settings, notify],
  );

  return { packageInfo, isOpen, openDialog, openFromPath, close, install };
}
