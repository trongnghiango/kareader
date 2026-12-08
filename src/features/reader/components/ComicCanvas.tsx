/**
 * Khung đọc cho định dạng **paged** (CBZ, PDF).
 *
 * Trước đây trang được nhét vào một chuỗi HTML có `<img style="max-height:85vh">`
 * rồi bơm qua `dangerouslySetInnerHTML`: không zoom được, không chọn chế độ
 * vừa khung, và trên truyện tranh 2480 px thì ảnh luôn bị thu nhỏ cưỡng bức.
 *
 * Nay là một `<img>` thật, để trình duyệt tự quyết định lấy mẫu ảnh, và các
 * điều khiển nằm trong React state thay vì chuỗi HTML.
 */

import React, { useEffect, useRef, useState } from 'react';
import { ChevronLeft, ChevronRight, Minus, Plus, Scan } from 'lucide-react';
import {
  type ComicFit,
  type ComicPrefs,
  canStep,
  imageMaxWidth,
  pageLabel,
  stepPage,
} from '../comicView';
import { TextLayer } from './TextLayer';
import type { TextWord } from '../../../types';

interface ComicCanvasProps {
  /** URL ảnh của trang hiện tại, ví dụ `book://localhost/cbz/3`. */
  src: string;
  index: number;
  total: number;
  prefs: ComicPrefs;
  onChangePrefs: (next: ComicPrefs) => void;
  onNavigate: (nextIndex: number) => void;
  /** Đang tải trang: hiện lớp mờ thay vì khung trắng. */
  loading?: boolean;
  /** Lớp chữ (chỉ PDF): cho phép chọn/copy chữ trên trang đã vẽ thành ảnh. */
  words?: TextWord[];
}

const FIT_LABEL: Record<ComicFit, string> = {
  width: 'Vừa rộng',
  height: 'Vừa cao',
  page: 'Toàn trang',
};

export const ComicCanvas: React.FC<ComicCanvasProps> = ({
  src,
  index,
  total,
  prefs,
  onChangePrefs,
  onNavigate,
  loading = false,
  words,
}) => {
  const frameRef = useRef<HTMLDivElement>(null);
  const [frame, setFrame] = useState({ width: 0, height: 0 });
  const [zoom, setZoom] = useState(1);
  const [aspect, setAspect] = useState(1.4);

  // Đo khung: cần cho chế độ "vừa cao" và để tính zoom tuyệt đối.
  useEffect(() => {
    const el = frameRef.current;
    if (!el) return;
    const measure = () =>
      setFrame({ width: el.clientWidth, height: el.clientHeight });
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  // Khung có padding 16px mỗi bên: trừ ra, nếu không ảnh bằng đúng bề rộng
  // khung sẽ tràn và sinh thanh cuộn ngang vô nghĩa.
  const FRAME_PADDING = 16;
  const usableWidth = Math.max(0, frame.width - FRAME_PADDING * 2);
  const usableHeight = Math.max(0, frame.height - FRAME_PADDING * 2);
  const baseWidth = imageMaxWidth(prefs.fit, usableWidth, usableHeight, aspect);
  const width = baseWidth * zoom;

  const go = (delta: 1 | -1) => {
    // Hướng hiệu dụng sau khi đảo chiều; dùng chung cho cả bật/tắt nút và nhảy.
    const effective: 1 | -1 = prefs.rightToLeft ? (delta === 1 ? -1 : 1) : delta;
    if (!canStep(index, total, effective)) return;
    onNavigate(stepPage(index, total, delta, prefs.rightToLeft));
  };

  return (
    <div className="flex flex-col h-full w-full">
      {/* Thanh điều khiển: chỉ những gì dùng thật, không nhồi thêm. */}
      <div className="flex items-center justify-between gap-2 px-4 py-2 text-xs font-mono border-b border-current/10 select-none">
        <div className="flex items-center gap-1">
          <button
            onClick={() => go(-1)}
            disabled={!canStep(index, total, prefs.rightToLeft ? 1 : -1)}
            className="p-1.5 rounded border border-current/20 disabled:opacity-25 cursor-pointer disabled:cursor-not-allowed"
            title={prefs.rightToLeft ? 'Trang sau (→)' : 'Trang trước (←)'}
          >
            <ChevronLeft className="w-4 h-4" />
          </button>
          <span className="px-2 tabular-nums">{pageLabel(index, total)}</span>
          <button
            onClick={() => go(1)}
            disabled={!canStep(index, total, prefs.rightToLeft ? -1 : 1)}
            className="p-1.5 rounded border border-current/20 disabled:opacity-25 cursor-pointer disabled:cursor-not-allowed"
            title={prefs.rightToLeft ? 'Trang trước (←)' : 'Trang sau (→)'}
          >
            <ChevronRight className="w-4 h-4" />
          </button>
        </div>

        <div className="flex items-center gap-1">
          {(Object.keys(FIT_LABEL) as ComicFit[]).map((fit) => (
            <button
              key={fit}
              onClick={() => {
                setZoom(1);
                onChangePrefs({ ...prefs, fit });
              }}
              className={`px-2 py-1 rounded border text-[11px] cursor-pointer ${
                prefs.fit === fit
                  ? 'bg-accent text-bg-dark border-accent font-semibold'
                  : 'border-current/20 opacity-70 hover:opacity-100'
              }`}
            >
              {FIT_LABEL[fit]}
            </button>
          ))}

          <span className="w-px h-4 bg-current/20 mx-1" />

          <button
            onClick={() => setZoom((z) => Math.max(0.5, Math.round((z - 0.25) * 100) / 100))}
            className="p-1.5 rounded border border-current/20 cursor-pointer"
            title="Thu nhỏ"
          >
            <Minus className="w-3.5 h-3.5" />
          </button>
          <button
            onClick={() => setZoom(1)}
            className="px-1.5 py-1 rounded border border-current/20 text-[11px] tabular-nums cursor-pointer min-w-[3.5rem]"
            title="Đặt lại 100%"
          >
            {Math.round(zoom * 100)}%
          </button>
          <button
            onClick={() => setZoom((z) => Math.min(4, Math.round((z + 0.25) * 100) / 100))}
            className="p-1.5 rounded border border-current/20 cursor-pointer"
            title="Phóng to"
          >
            <Plus className="w-3.5 h-3.5" />
          </button>

          <button
            onClick={() => onChangePrefs({ ...prefs, rightToLeft: !prefs.rightToLeft })}
            className={`ml-1 px-2 py-1 rounded border text-[11px] cursor-pointer ${
              prefs.rightToLeft
                ? 'bg-accent text-bg-dark border-accent font-semibold'
                : 'border-current/20 opacity-70 hover:opacity-100'
            }`}
            title="Đảo chiều đọc (truyện Nhật đọc phải sang trái)"
          >
            {prefs.rightToLeft ? '← P→L' : 'L→R →'}
          </button>

          <button
            onClick={() => {
              setZoom(1);
              onChangePrefs({ ...DEFAULT_FIT });
            }}
            className="ml-1 p-1.5 rounded border border-current/20 cursor-pointer"
            title="Về mặc định"
          >
            <Scan className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      {/* Khung ảnh: cuộn được khi zoom > khung. */}
      <div
        ref={frameRef}
        className="flex-1 min-h-0 overflow-auto flex items-start justify-center p-4"
      >
        <div className="relative shrink-0" style={{ width: `${width}px` }}>
        <img
          key={src}
          src={src}
          alt={`Trang ${index + 1}`}
          draggable={false}
          onLoad={(e) => {
            const img = e.currentTarget;
            if (img.naturalWidth && img.naturalHeight) {
              setAspect(img.naturalWidth / img.naturalHeight);
            }
          }}
          className={`select-none ${loading ? 'opacity-40' : 'opacity-100'} transition-opacity duration-100`}
          style={{ width: '100%', height: 'auto', display: 'block' }}
        />
        {words && words.length > 0 && <TextLayer words={words} />}
        </div>
      </div>
    </div>
  );
};

/** Mặc định khi bấm "về mặc định": vừa rộng, đọc trái sang phải. */
const DEFAULT_FIT: ComicPrefs = { fit: 'width', rightToLeft: false };
