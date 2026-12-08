import { test } from 'node:test';
import assert from 'node:assert/strict';
import { activeAnchorFrom } from '../src/features/reader/toc.ts';

test('mục đang đọc là heading cuối cùng đã đi qua mép trên khung', () => {
  const pos = [
    { id: 'a', top: -900 },
    { id: 'b', top: -400 },
    { id: 'c', top: 20 },
    { id: 'd', top: 300 },
  ];
  assert.equal(activeAnchorFrom(pos), 'b');
});

test('heading đầu vừa chạm mép trên vẫn tính (sai số 1px)', () => {
  assert.equal(activeAnchorFrom([{ id: 'a', top: 1 }, { id: 'b', top: 50 }]), 'a');
  assert.equal(activeAnchorFrom([{ id: 'a', top: 0 }]), 'a');
});

test('chưa cuộn qua heading nào thì không có mục nào sáng', () => {
  assert.equal(activeAnchorFrom([{ id: 'a', top: 10 }, { id: 'b', top: 90 }]), null);
  assert.equal(activeAnchorFrom([]), null);
});

test('đã cuộn qua hết thì mục cuối sáng', () => {
  assert.equal(activeAnchorFrom([{ id: 'a', top: -80 }, { id: 'b', top: -5 }]), 'b');
});
