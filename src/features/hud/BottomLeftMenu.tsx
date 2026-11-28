/** Góc dưới-trái: font, cỡ chữ, thống kê tài liệu. */
import React from 'react';
import { Type } from 'lucide-react';
import { cornerButtonClass } from './chrome';

export interface BottomLeftMenuProps {
  fonts: string[];
  currentFont: string;
  onSelectFont: (font: string) => void;
  fontSize: number;
  onChangeFontSize: (size: number) => void;
  stats: { wordCount: number; charCount: number; readingTimeMinutes: number };
  active: boolean;
  onToggle: () => void;
}

export const BottomLeftMenu: React.FC<BottomLeftMenuProps> = ({
  fonts,
  currentFont,
  onSelectFont,
  fontSize,
  onChangeFontSize,
  stats,
  active,
  onToggle,
}) => (
  <>
      {/* =========================================================================
          3. BOTTOM-LEFT CORNER: Typography & Statistics
      ========================================================================= */}
      <div className="fixed bottom-3 left-3 pointer-events-auto">
        <button
          onClick={onToggle}
          title="Kiểu chữ & Thống kê"
          className={cornerButtonClass(active)}
        >
          <Type className="w-4 h-4" />
        </button>

        {/* Bottom-Left Dropdown Menu */}
        {active && (
          <div className="absolute bottom-11 left-0 w-72 rounded-2xl bg-[#0c1512]/95 border border-[#509475]/40 shadow-2xl  p-3 animate-in fade-in zoom-in-95 duration-150 text-xs font-mono">
            <div className="px-1 text-[10px] uppercase font-bold text-[#509475] tracking-wider mb-2 flex items-center justify-between">
              <span>Kiểu chữ & Giao diện</span>
            </div>

            {/* Font Selector */}
            <div className="mb-2.5">
              <span className="text-[10px] text-[#53685B] block mb-1">Font chữ:</span>
              <div className="max-h-28 overflow-y-auto space-y-0.5 pr-1">
                {fonts.map((f) => (
                  <button
                    key={f}
                    onClick={() => onSelectFont(f)}
                    className={`w-full text-left px-2 py-1 rounded text-[11px] truncate transition-all cursor-pointer ${
                      currentFont === f
                        ? 'bg-[#509475] text-[#0c1512] font-semibold'
                        : 'text-[#C1C497] hover:bg-[#509475]/15 hover:text-[#F7E8B2]'
                    }`}
                    style={{ fontFamily: f }}
                  >
                    {f}
                  </button>
                ))}
              </div>
            </div>

            {/* Font Size Slider */}
            <div className="mb-3">
              <div className="flex items-center justify-between text-[11px] text-[#81B8A8] mb-1">
                <span>Cỡ chữ:</span>
                <span className="text-[#F7E8B2] font-semibold">{fontSize}px</span>
              </div>
              <input
                type="range"
                min="14"
                max="28"
                step="1"
                value={fontSize}
                onChange={(e) => onChangeFontSize(Number(e.target.value))}
                className="w-full accent-[#509475] cursor-pointer"
              />
            </div>

            <div className="my-2 border-t border-[#509475]/20" />

            {/* Real-time Statistics */}
            <div className="p-2 rounded-xl bg-[#111c18] border border-[#509475]/20 space-y-1 text-[11px]">
              <div className="text-[10px] uppercase text-[#509475] font-bold mb-1">Thống kê tài liệu</div>
              <div className="flex justify-between text-[#81B8A8]">
                <span>Số từ:</span>
                <strong className="text-[#F7E8B2]">{stats.wordCount.toLocaleString()}</strong>
              </div>
              <div className="flex justify-between text-[#81B8A8]">
                <span>Số ký tự:</span>
                <strong className="text-[#F7E8B2]">{stats.charCount.toLocaleString()}</strong>
              </div>
              <div className="flex justify-between text-[#81B8A8]">
                <span>Thời gian đọc:</span>
                <strong className="text-[#F7E8B2]">~{stats.readingTimeMinutes} phút</strong>
              </div>
            </div>
          </div>
        )}
      </div>
  </>
);
