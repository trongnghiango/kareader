/** Góc dưới-phải: lưu, đổi tên/tác giả, toàn màn hình, settings. */
import React from 'react';
import { Save, AlertCircle, Maximize2, Minimize2, Settings } from 'lucide-react';
import type { EditorDocument } from '../../types';
import { cornerButtonClass } from './chrome';

export interface BottomRightMenuProps {
  doc: EditorDocument;
  saving?: boolean;
  saveStatus?: string;
  editingTitle: string;
  setEditingTitle: (v: string) => void;
  editingAuthor: string;
  setEditingAuthor: (v: string) => void;
  onApplyRename: () => void;
  onSaveDoc: () => void;
  isFullscreen: boolean;
  onToggleFullscreen: () => void;
  onOpenSettings: () => void;
  active: boolean;
  onToggle: () => void;
}

export const BottomRightMenu: React.FC<BottomRightMenuProps> = ({
  doc,
  saving = false,
  saveStatus = 'Đã lưu',
  editingTitle,
  setEditingTitle,
  editingAuthor,
  setEditingAuthor,
  onApplyRename,
  onSaveDoc,
  isFullscreen,
  onToggleFullscreen,
  onOpenSettings,
  active,
  onToggle,
}) => (
  <>
      {/* =========================================================================
          4. BOTTOM-RIGHT CORNER: Save & App Settings
      ========================================================================= */}
      <div className="fixed bottom-3 right-3 pointer-events-auto">
        <button
          onClick={onToggle}
          title="Lưu trữ & Cài đặt (Ctrl+S)"
          className={cornerButtonClass(active)}
        >
          {doc.isDirty ? (
            <AlertCircle className="w-4 h-4 text-amber-400" />
          ) : (
            <Save className="w-4 h-4" />
          )}
        </button>

        {/* Bottom-Right Dropdown Menu */}
        {active && (
          <div className="absolute bottom-11 right-0 w-72 rounded-2xl bg-[#0c1512]/95 border border-[#509475]/40 shadow-2xl  p-3 animate-in fade-in zoom-in-95 duration-150 text-xs font-mono">
            {/* Save Action */}
            <button
              onClick={() => {
                onSaveDoc();
                onToggle();
              }}
              disabled={saving}
              className={`w-full flex items-center justify-center gap-2 py-2 px-3 rounded-xl transition-all cursor-pointer font-semibold shadow-md active:scale-95 mb-2 ${
                doc.isDirty
                  ? 'bg-amber-400 text-[#0c1512] hover:bg-amber-300'
                  : 'bg-[#509475] text-[#0c1512] hover:bg-[#63b07a]'
              }`}
            >
              <Save className="w-3.5 h-3.5" />
              <span>{saving ? 'Đang lưu...' : doc.isDirty ? 'Lưu ngay (Ctrl+S)' : 'Đã lưu an toàn'}</span>
            </button>

            {/* Status indicator */}
            <div className="text-[10px] text-[#53685B] text-center mb-2.5 truncate" title={doc.path || 'Chưa lưu'}>
              {saveStatus}
            </div>

            {/* Title & Author Quick Edit */}
            <div className="p-2 rounded-xl bg-[#111c18] border border-[#509475]/20 space-y-2 mb-2.5">
              <div>
                <span className="text-[10px] text-[#53685B] block mb-0.5">Tên tệp:</span>
                <input
                  type="text"
                  value={editingTitle}
                  onChange={(e) => setEditingTitle(e.target.value)}
                  onBlur={onApplyRename}
                  className="w-full bg-[#0c1512] border border-[#509475]/30 focus:border-[#509475] text-[#F7E8B2] text-[11px] rounded px-2 py-1 font-mono focus:outline-none"
                />
              </div>

              <div>
                <span className="text-[10px] text-[#53685B] block mb-0.5">Tác giả:</span>
                <input
                  type="text"
                  value={editingAuthor}
                  onChange={(e) => setEditingAuthor(e.target.value)}
                  onBlur={onApplyRename}
                  className="w-full bg-[#0c1512] border border-[#509475]/30 focus:border-[#509475] text-[#81B8A8] text-[11px] rounded px-2 py-1 font-mono focus:outline-none"
                />
              </div>
            </div>

            <div className="my-1.5 border-t border-[#509475]/20" />

            {/* Fullscreen Toggle */}
            <button
              onClick={onToggleFullscreen}
              className="w-full flex items-center justify-between py-1.5 px-2 rounded-lg text-[#81B8A8] hover:text-[#F7E8B2] hover:bg-[#509475]/15 transition-all cursor-pointer"
            >
              <span className="flex items-center gap-2">
                {isFullscreen ? <Minimize2 className="w-3.5 h-3.5" /> : <Maximize2 className="w-3.5 h-3.5" />}
                <span>{isFullscreen ? 'Thoát toàn màn hình' : 'Toàn màn hình (F11)'}</span>
              </span>
            </button>

            {/* Open Settings Modal */}
            <button
              onClick={() => {
                onOpenSettings();
                onToggle();
              }}
              className="w-full flex items-center gap-2 py-1.5 px-2 rounded-lg text-[#81B8A8] hover:text-[#F7E8B2] hover:bg-[#509475]/15 transition-all cursor-pointer mt-0.5"
            >
              <Settings className="w-3.5 h-3.5 shrink-0" />
              <span>Cài đặt hệ thống (KOReader & Thư mục)...</span>
            </button>
          </div>
        )}
      </div>
  </>
);
