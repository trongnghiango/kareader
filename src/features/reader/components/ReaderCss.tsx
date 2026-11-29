/**
 * CSS cho nội dung EPUB/Markdown đã render.
 *
 * Nội dung đi qua `dangerouslySetInnerHTML` nên Tailwind không sinh class cho
 * nó; phải khai báo tay ở đây.
 */

import React from 'react';

export const ReaderCss: React.FC = () => (
  <>
      {/* Reader CSS overrides for parsed EPUB & Markdown content */}
      <style>{'\
        .kareader-content, .omawrite-reader-content {\
          word-break: break-word;\
        }\
        .omawrite-reader-content p {\
          margin-bottom: 1.25em;\
          text-align: justify;\
        }\
        .omawrite-reader-content h1, .omawrite-reader-content h2, .omawrite-reader-content h3 {\
          font-weight: 700;\
          line-height: 1.3;\
          margin-top: 1.8em;\
          margin-bottom: 0.6em;\
        }\
        .omawrite-reader-content h1 { font-size: 1.8em; border-bottom: 1px solid currentColor; opacity: 0.9; padding-bottom: 0.3em; }\
        .omawrite-reader-content h2 { font-size: 1.4em; }\
        .omawrite-reader-content h3 { font-size: 1.2em; }\
        .omawrite-reader-content img, .omawrite-reader-content image {\
          max-width: 100%;\
          height: auto;\
          margin: 1.5em auto;\
          display: block;\
          border-radius: 8px;\
        }\
        .omawrite-reader-content blockquote {\
          border-left: 3px solid var(--accent);\
          padding-left: 1.2em;\
          margin: 1.5em 0;\
          font-style: italic;\
          opacity: 0.85;\
        }\
        .omawrite-reader-content ul, .omawrite-reader-content ol {\
          margin: 1em 0;\
          padding-left: 1.6em;\
        }\
        .omawrite-reader-content li {\
          margin-bottom: 0.4em;\
        }\
        .omawrite-reader-content pre {\
          background-color: rgba(0,0,0,0.25);\
          padding: 1em;\
          border-radius: 8px;\
          overflow-x: auto;\
          margin: 1.2em 0;\
          font-size: 0.9em;\
        }\
        .omawrite-reader-content code {\
          background-color: rgba(0,0,0,0.15);\
          padding: 0.2em 0.4em;\
          border-radius: 4px;\
          font-size: 0.9em;\
        }\
        .omawrite-reader-content table {\
          width: 100%;\
          border-collapse: collapse;\
          margin: 1.5em 0;\
        }\
        .omawrite-reader-content th, .omawrite-reader-content td {\
          border: 1px solid rgba(128,128,128,0.3);\
          padding: 8px 12px;\
          text-align: left;\
        }\
      '}</style>
  </>
);
