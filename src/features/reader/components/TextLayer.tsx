/**
 * Lớp chữ trong suốt phủ lên trang PDF đã render thành ảnh.
 *
 * Vì sao cần: trang PDF là một bitmap, nên mặc định người dùng không chọn, không
 * copy, không tìm được chữ. Rust trả từng từ kèm toạ độ tỉ lệ 0..1; ở đây chỉ
 * đặt chúng đúng chỗ bằng phần trăm, chữ trong suốt nhưng **chọn được**.
 *
 * Hai chi tiết dễ sai:
 *  1. `color: transparent` vẫn cho phép chọn/copy, nhưng nếu đặt
 *     `user-select: none` thì mất luôn — nên không được đặt.
 *  2. Phải `pointer-events: auto` trên từng span để bôi đen trúng, còn lớp
 *     chứa thì `pointer-events: none` để không chặn cuộn/zoom.
 */

import React from 'react';
import type { TextWord } from '../../../types';

interface TextLayerProps {
  words: TextWord[];
  /** Ẩn khi người dùng đang phóng to bằng cử chỉ khác, để tránh lệch. */
  visible?: boolean;
}

export const TextLayer: React.FC<TextLayerProps> = ({ words, visible = true }) => {
  if (!visible || words.length === 0) return null;

  return (
    <div
      aria-hidden="false"
      data-text-layer=""
      className="absolute inset-0 overflow-hidden"
      style={{ pointerEvents: 'none' }}
    >
      {words.map((word, i) => (
        <span
          key={`${i}-${word.x.toFixed(4)}-${word.y.toFixed(4)}`}
          style={{
            position: 'absolute',
            left: `${word.x * 100}%`,
            top: `${word.y * 100}%`,
            width: `${word.w * 100}%`,
            height: `${word.h * 100}%`,
            // Chữ trong suốt nhưng vẫn chiếm chỗ => bôi đen và copy được.
            color: 'transparent',
            // Không đặt user-select: none ở đây — đó chính là thứ làm mất khả
            // năng chọn chữ mà lớp này tồn tại để mang lại.
            pointerEvents: 'auto',
            cursor: 'text',
            whiteSpace: 'pre',
            // Căn chữ vào giữa hộp để vùng bôi đen khớp với chữ đã vẽ trên ảnh.
            display: 'flex',
            alignItems: 'center',
            overflow: 'hidden',
          }}
        >
          {word.text}
        </span>
      ))}
    </div>
  );
};
