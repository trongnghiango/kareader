/**
 * Mọi đường vào để mở một tệp: palette `Ctrl+P`, kéo-thả, tham số dòng lệnh.
 *
 * Gom về một hook vì cả ba đều cần đúng một quyết định: *tệp này mở ở editor
 * hay reader?* Trước đây quyết định đó (và ba bản sao của nó) nằm trong
 * `App.tsx`, làm file đó phình lên và khiến mỗi lối vào có thể lệch nhau.
 */

import { useCallback, useEffect } from 'react';
import { isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { OpenTarget } from '../../types';
import { initialDocumentPath, openDocument } from '../../shared/ipc';

type Notify = (msg: string, type?: 'success' | 'error') => void;
type Tab = 'editor' | 'local' | 'kindle' | 'reader';

export interface UseOpenTargetOptions {
  notify: Notify;
  setCurrentTab: (tab: Tab) => void;
  onOpenInEditor: (path: string, filename: string, content: string) => void;
  onOpenInReader: (target: OpenTarget) => void;
  onDroppedMany: (paths: string[]) => Promise<void>;
  onDroppedZip: (path: string) => Promise<void>;
}

export interface OpenTargetApi {
  /** Mở một `OpenTarget` đã phân loại: editor hay reader. */
  openTarget: (target: OpenTarget) => void;
  /** Phân loại rồi mở một đường dẫn. Lỗi được báo qua `notify`. */
  openPath: (path: string) => Promise<boolean>;
  /** Kéo-thả: 1 tệp là mở, nhiều tệp là nạp vào thư viện. */
  handleDrop: (paths: string[]) => Promise<void>;
}

export function useOpenTarget({
  notify,
  setCurrentTab,
  onOpenInEditor,
  onOpenInReader,
  onDroppedMany,
  onDroppedZip,
}: UseOpenTargetOptions): OpenTargetApi {
  const openTarget = useCallback(
    (target: OpenTarget) => {
      // Định dạng paged (pdf/cbz), hoặc flow nhưng không sửa được (epub) -> reader.
      // Còn lại là tài liệu sửa được -> editor.
      if (target.viewer === 'paged' || (target.viewer === 'flow' && !target.can_edit)) {
        onOpenInReader(target);
        return;
      }
      if (target.content == null) {
        notify(`Không đọc được nội dung tệp: ${target.filename}`, 'error');
        return;
      }
      onOpenInEditor(target.path, target.filename, target.content);
      setCurrentTab('editor');
    },
    [notify, onOpenInEditor, onOpenInReader, setCurrentTab],
  );

  const openPath = useCallback(
    async (path: string) => {
      try {
        const target = await openDocument(path);
        openTarget(target);
        notify(`Đã mở: ${target.filename}`, 'success');
        return true;
      } catch (e: any) {
        notify(`Không mở được: ${String(e)}`, 'error');
        return false;
      }
    },
    [notify, openTarget],
  );

  const handleDrop = useCallback(
    async (paths: string[]) => {
      if (paths.length === 0) return;

      // Một tệp .zip: có thể là gói KUAL; thử trước, thất bại thì coi là tệp thường.
      if (paths.length === 1 && paths[0].toLowerCase().endsWith('.zip')) {
        try {
          await onDroppedZip(paths[0]);
          return;
        } catch {
          // Không phải gói KUAL: rơi xuống nhánh mở tệp bình thường.
        }
      }

      // Một tệp = mở, không chép vào thư viện.
      if (paths.length === 1) {
        await openPath(paths[0]);
        return;
      }

      // Nhiều tệp = nạp cả loạt vào thư viện.
      await onDroppedMany(paths);
    },
    [onDroppedMany, onDroppedZip, openPath],
  );

  // Tệp được chỉ định lúc khởi động (`kareader file.md`, "Open with").
  useEffect(() => {
    initialDocumentPath()
      .then((path) => {
        if (!path) return;
        return openDocument(path).then(openTarget);
      })
      .catch((e: any) => notify(`Không mở được tệp khởi động: ${String(e)}`, 'error'));
  }, [notify, openTarget]);

  return { openTarget, openPath, handleDrop };
}

/**
 * Gắn listener kéo-thả của cửa sổ, dọn dẹp khi unmount.
 *
 * Tách khỏi `useOpenTarget` vì đây là side effect của Tauri window, không phải
 * policy mở tệp; nơi gọi truyền `onDrop` đã có sẵn.
 */
export function useWindowDrop(onDrop: (paths: string[]) => void, onDragState: (dragging: boolean) => void) {
  useEffect(() => {
    if (!isTauri()) return;
    let unlisten: (() => void) | undefined;
    try {
      getCurrentWindow()
        .onDragDropEvent((event) => {
          if (event.payload.type === 'enter' || event.payload.type === 'over') {
            onDragState(true);
          } else if (event.payload.type === 'leave') {
            onDragState(false);
          } else if (event.payload.type === 'drop') {
            onDragState(false);
            void onDrop(event.payload.paths ?? []);
          }
        })
        .then((fn) => {
          unlisten = fn;
        })
        .catch(() => {});
    } catch {
      // Không phải Tauri (dev trong trình duyệt): bỏ qua.
    }
    return () => {
      if (unlisten) unlisten();
    };
  }, [onDrop, onDragState]);
}
