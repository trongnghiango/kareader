/** Góc trên-phải: đồng bộ KOReader + xuất file + cài KUAL. */
import React from 'react';
import { Send, Wifi, WifiOff, RefreshCw, Download, FileText, BookOpen, Package } from 'lucide-react';
import type { AppSettings } from '../../types';
import { cornerButtonClass } from './chrome';

export interface TopRightMenuProps {
  settings: AppSettings;
  kindleConnected: boolean | null;
  checkingConnection: boolean;
  onCheckConnection: () => void;
  syncing: boolean;
  syncAsEpub: boolean;
  setSyncAsEpub: (asEpub: boolean) => void;
  onSyncCurrentToKindle: (asEpub: boolean) => Promise<void>;
  onSyncAll: () => void;
  onExportFile: () => void;
  onInstallKualExtension?: () => void;
  active: boolean;
  onToggle: () => void;
}

export const TopRightMenu: React.FC<TopRightMenuProps> = ({
  settings,
  kindleConnected,
  checkingConnection,
  onCheckConnection,
  syncing,
  syncAsEpub,
  setSyncAsEpub,
  onSyncCurrentToKindle,
  onSyncAll,
  onExportFile,
  onInstallKualExtension,
  active,
  onToggle,
}) => (
  <>
      {/* =========================================================================
          2. TOP-RIGHT CORNER: KOReader Sync & Export
      ========================================================================= */}
      <div className="fixed top-3 right-3 pointer-events-auto">
        <button
          onClick={onToggle}
          title="Đồng bộ KOReader (Kindle) & Xuất bản"
          className={cornerButtonClass(active)}
        >
          {syncing ? (
            <RefreshCw className="w-4 h-4 animate-spin text-amber-400" />
          ) : (
            <Send className="w-4 h-4" />
          )}

          {/* Connection state dot */}
          <span
            className={`absolute top-1.5 right-1.5 w-2 h-2 rounded-full border border-[#0c1512] ${
              kindleConnected === true
                ? 'bg-emerald-400'
                : kindleConnected === false
                ? 'bg-rose-500'
                : 'bg-neutral-500'
            }`}
          />
        </button>

        {/* Top-Right Dropdown Menu */}
        {active && (
          <div className="absolute top-11 right-0 w-72 rounded-2xl bg-[#0c1512]/95 border border-[#509475]/40 shadow-2xl  p-3 animate-in fade-in zoom-in-95 duration-150 text-xs font-mono">
            {/* Connection Status Box */}
            <div className="flex items-center justify-between p-2 rounded-xl bg-[#111c18] border border-[#509475]/25 mb-2.5">
              <div className="flex items-center gap-2">
                {kindleConnected === true ? (
                  <Wifi className="w-4 h-4 text-emerald-400" />
                ) : (
                  <WifiOff className="w-4 h-4 text-rose-400" />
                )}
                <div>
                  <div className="font-semibold text-[#F7E8B2]">
                    {kindleConnected === true ? 'KOReader Đã kết nối' : 'KOReader Ngoại tuyến'}
                  </div>
                  <div className="text-[10px] text-[#53685B]">
                    {settings.kindle_ip}:{settings.kindle_port}
                  </div>
                </div>
              </div>

              <button
                onClick={onCheckConnection}
                disabled={checkingConnection}
                title="Kiểm tra lại kết nối SFTP"
                className="p-1 rounded-lg text-[#81B8A8] hover:text-[#F7E8B2] hover:bg-[#509475]/20 transition-all cursor-pointer"
              >
                <RefreshCw className={`w-3.5 h-3.5 ${checkingConnection ? 'animate-spin' : ''}`} />
              </button>
            </div>

            {/* Sync Format Selector */}
            <div className="mb-2">
              <span className="text-[10px] uppercase text-[#53685B] block mb-1">Định dạng gửi</span>
              <div className="grid grid-cols-2 gap-1.5 p-1 bg-[#111c18] rounded-xl border border-[#509475]/20">
                <button
                  onClick={() => setSyncAsEpub(false)}
                  className={`flex items-center justify-center gap-1.5 py-1.5 rounded-lg transition-all cursor-pointer ${
                    !syncAsEpub
                      ? 'bg-[#509475] text-[#0c1512] font-semibold shadow-sm'
                      : 'text-[#81B8A8] hover:text-[#C1C497]'
                  }`}
                >
                  <FileText className="w-3 h-3" />
                  <span>.md thô</span>
                </button>
                <button
                  onClick={() => setSyncAsEpub(true)}
                  className={`flex items-center justify-center gap-1.5 py-1.5 rounded-lg transition-all cursor-pointer ${
                    syncAsEpub
                      ? 'bg-[#509475] text-[#0c1512] font-semibold shadow-sm'
                      : 'text-[#81B8A8] hover:text-[#C1C497]'
                  }`}
                >
                  <BookOpen className="w-3 h-3" />
                  <span>.epub sách</span>
                </button>
              </div>
            </div>

            {/* Send Current Document */}
            <button
              onClick={async () => {
                await onSyncCurrentToKindle(syncAsEpub);
                onToggle();
              }}
              disabled={syncing}
              className="w-full flex items-center justify-center gap-2 py-2 px-3 rounded-xl bg-[#509475] hover:bg-[#63b07a] text-[#0c1512] font-semibold transition-all cursor-pointer shadow-md active:scale-95 disabled:opacity-50"
            >
              <Send className={`w-3.5 h-3.5 ${syncing ? 'animate-bounce' : ''}`} />
              <span>{syncing ? 'Đang truyền SFTP...' : 'Gửi tài liệu này sang Kindle'}</span>
            </button>

            <div className="my-2 border-t border-[#509475]/20" />

            {/* Sync All Library */}
            <button
              onClick={() => {
                onSyncAll();
                onToggle();
              }}
              disabled={syncing}
              className="w-full flex items-center gap-2 py-1.5 px-2 rounded-lg text-[#81B8A8] hover:text-[#F7E8B2] hover:bg-[#509475]/15 transition-all cursor-pointer"
            >
              <RefreshCw className="w-3.5 h-3.5 shrink-0" />
              <span>Đồng bộ nhanh Thư viện (1-Click)</span>
            </button>

            {/* Export File to Disk */}
            <button
              onClick={() => {
                onExportFile();
                onToggle();
              }}
              className="w-full flex items-center gap-2 py-1.5 px-2 rounded-lg text-[#81B8A8] hover:text-[#F7E8B2] hover:bg-[#509475]/15 transition-all cursor-pointer mt-0.5"
            >
              <Download className="w-3.5 h-3.5 shrink-0" />
              <span>Xuất ra tệp (.md / .epub)...</span>
            </button>

            {/* Install KUAL Extension (.zip) */}
            {onInstallKualExtension && (
              <button
                onClick={() => {
                  onInstallKualExtension();
                  onToggle();
                }}
                className="w-full flex items-center gap-2 py-1.5 px-2 rounded-lg text-[#81B8A8] hover:text-[#F7E8B2] hover:bg-[#509475]/15 transition-all cursor-pointer mt-0.5"
              >
                <Package className="w-3.5 h-3.5 shrink-0 text-amber-400" />
                <span>Cài đặt KUAL Extension (.zip)...</span>
              </button>
            )}
          </div>
        )}
      </div>
  </>
);
