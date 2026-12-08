import React, { useState, useEffect, useRef } from 'react';
import { AppSettings, EditorDocument } from '../../types';
import { TopLeftMenu } from './TopLeftMenu';
import { TopRightMenu } from './TopRightMenu';
import { BottomLeftMenu } from './BottomLeftMenu';
import { BottomRightMenu } from './BottomRightMenu';

export interface CornerHUDProps {
  currentTab: 'editor' | 'local' | 'kindle' | 'reader';
  onTabChange: (tab: 'editor' | 'local' | 'kindle' | 'reader') => void;
  doc: EditorDocument;
  onNewDoc: () => void;
  onOpenFile: () => void;
  onQuickOpen: () => void;
  onImportFile: () => void;
  onSaveDoc: () => void;
  saving?: boolean;
  saveStatus?: string;
  onRenameDoc?: (filename: string, author: string) => void;
  settings: AppSettings;
  onOpenSettings: () => void;
  kindleConnected: boolean | null;
  checkingConnection: boolean;
  onCheckConnection: () => void;
  onSyncCurrentToKindle: (asEpub: boolean) => Promise<void>;
  onSyncAll: () => void;
  syncing?: boolean;
  onExportFile: () => void;
  onInstallKualExtension?: () => void;
  readingBookTitle?: string | null;
  fonts: string[];
  currentFont: string;
  onSelectFont: (font: string) => void;
  fontSize: number;
  onChangeFontSize: (size: number) => void;
  stats: {
    wordCount: number;
    charCount: number;
    readingTimeMinutes: number;
  };
}

export const CornerHUD: React.FC<CornerHUDProps> = ({
  currentTab,
  onTabChange,
  doc,
  onNewDoc,
  onOpenFile,
  onQuickOpen,
  onImportFile,
  onSaveDoc,
  saving = false,
  saveStatus = 'Đã lưu',
  onRenameDoc,
  settings,
  onOpenSettings,
  kindleConnected,
  checkingConnection,
  onCheckConnection,
  onSyncCurrentToKindle,
  onSyncAll,
  syncing = false,
  onExportFile,
  onInstallKualExtension,
  readingBookTitle,
  fonts,
  currentFont,
  onSelectFont,
  fontSize,
  onChangeFontSize,
  stats,
}) => {
  // Popover state for each of the 4 corners: null | 'topLeft' | 'topRight' | 'bottomLeft' | 'bottomRight'
  const [activeCorner, setActiveCorner] = useState<string | null>(null);

  // Rename inputs state inside Bottom-Right popover
  const [editingTitle, setEditingTitle] = useState(doc.filename);
  const [editingAuthor, setEditingAuthor] = useState(doc.author || 'Ka');
  const [isFullscreen, setIsFullscreen] = useState(false);

  // Sync mode choice state inside Top-Right popover
  const [syncAsEpub, setSyncAsEpub] = useState(false);

  const containerRef = useRef<HTMLDivElement>(null);

  // Close popup on outside click: ONLY active when a corner menu is open
  useEffect(() => {
    if (!activeCorner) return;

    const handleOutsideClick = (e: MouseEvent) => {
      if (containerRef.current && !containerRef.current.contains(e.target as Node)) {
        setActiveCorner(null);
      }
    };
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        setActiveCorner(null);
      }
    };

    document.addEventListener('mousedown', handleOutsideClick);
    document.addEventListener('keydown', handleKeyDown);
    return () => {
      document.removeEventListener('mousedown', handleOutsideClick);
      document.removeEventListener('keydown', handleKeyDown);
    };
  }, [activeCorner]);

  // Sync title and author when doc changes
  useEffect(() => {
    setEditingTitle(doc.filename);
    setEditingAuthor(doc.author || 'Ka');
  }, [doc.filename, doc.author]);

  const toggleCorner = (corner: string) => {
    setActiveCorner((prev) => (prev === corner ? null : corner));
  };

  const handleToggleFullscreen = () => {
    if (!document.fullscreenElement) {
      document.documentElement.requestFullscreen().then(() => setIsFullscreen(true)).catch(() => {});
    } else {
      document.exitFullscreen().then(() => setIsFullscreen(false)).catch(() => {});
    }
  };

  const handleApplyRename = () => {
    if (onRenameDoc) {
      onRenameDoc(editingTitle.trim() || 'tai-lieu.md', editingAuthor.trim() || 'Ka');
    }
  };

  return (
    <div ref={containerRef} className="pointer-events-none select-none z-50">

      <TopLeftMenu
        currentTab={currentTab}
        onTabChange={onTabChange}
        onNewDoc={onNewDoc}
        onOpenFile={onOpenFile}
        onQuickOpen={onQuickOpen}
        onImportFile={onImportFile}
        onOpenSettings={onOpenSettings}
        readingBookTitle={readingBookTitle}
        settings={settings}
        active={activeCorner === 'topLeft'}
        onToggle={() => toggleCorner('topLeft')}
      />

      <TopRightMenu
        settings={settings}
        kindleConnected={kindleConnected}
        checkingConnection={checkingConnection}
        onCheckConnection={onCheckConnection}
        syncing={syncing}
        syncAsEpub={syncAsEpub}
        setSyncAsEpub={setSyncAsEpub}
        onSyncCurrentToKindle={onSyncCurrentToKindle}
        onSyncAll={onSyncAll}
        onExportFile={onExportFile}
        onInstallKualExtension={onInstallKualExtension}
        active={activeCorner === 'topRight'}
        onToggle={() => toggleCorner('topRight')}
      />

      <BottomLeftMenu
        fonts={fonts}
        currentFont={currentFont}
        onSelectFont={onSelectFont}
        fontSize={fontSize}
        onChangeFontSize={onChangeFontSize}
        stats={stats}
        active={activeCorner === 'bottomLeft'}
        onToggle={() => toggleCorner('bottomLeft')}
      />

      <BottomRightMenu
        doc={doc}
        saving={saving}
        saveStatus={saveStatus}
        editingTitle={editingTitle}
        setEditingTitle={setEditingTitle}
        editingAuthor={editingAuthor}
        setEditingAuthor={setEditingAuthor}
        onApplyRename={handleApplyRename}
        onSaveDoc={onSaveDoc}
        isFullscreen={isFullscreen}
        onToggleFullscreen={handleToggleFullscreen}
        onOpenSettings={onOpenSettings}
        active={activeCorner === 'bottomRight'}
        onToggle={() => toggleCorner('bottomRight')}
      />
    </div>
  );
};
