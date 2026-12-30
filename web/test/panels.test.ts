// @vitest-environment jsdom
import { describe, expect, it, vi } from 'vitest';
import type { RecordView, View } from '../src/contract';
import { progressLine } from '../src/panels';
import { recordDiff } from '../src/record';

const view: View = {
  navigator: [], records: [], checks: [], conflicts: 3, needed: 1, decided: 0, identical: 0, next: null, journal: [], patterns: [], signoff: { state: 'locked', detail: '' }, activity: [], root: '', report: [],
};
const record: RecordView = {
  key: 'K1',
  title: '<img src=x>',
  fields: [{
    column: 'mrr', label: 'MRR', left: '1', right: '2', base: null, merged: null, state: 'needed', checks: [],
    choices: [{ index: 0, value: '1', sides: ['left'] }, { index: 1, value: '2', sides: ['right'] }], chosen: null, actor: null,
  }],
};

describe('presentation', () => {
  it('states progress in words', () => {
    expect(progressLine(view)).toBe('1 of 3 conflicts can still change a check');
    expect(progressLine({ ...view, needed: 0 })).toContain('You can export');
    expect(progressLine({ ...view, conflicts: 0 })).toContain('agree');
  });

  it('renders untrusted text as text and sends the chosen index to Rust', () => {
    const decide = vi.fn();
    const node = recordDiff(record, view, { decide, revert: vi.fn(), compare: vi.fn() }, false, vi.fn());
    expect(node.querySelector('img')).toBeNull();
    const radios = node.querySelectorAll<HTMLButtonElement>('[role="radio"]');
    expect(radios).toHaveLength(2);
    radios[1]?.click();
    expect(decide).toHaveBeenCalledWith('K1', 'mrr', 1);
    expect(node.querySelector('[role="radiogroup"]')?.getAttribute('aria-label')).toContain('<img src=x>');
  });
});
