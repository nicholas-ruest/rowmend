import type { FieldView, RecordView, View } from './contract';
import { h } from './dom';

export interface Actions {
  decide(key: string, column: string | null, choice: number): void;
  revert(key: string, column: string | null): void;
  compare(title: string, legacy: string, fresh: string): void;
}

const isLong = (f: FieldView): boolean => Math.max(f.left?.length ?? 0, f.right?.length ?? 0) > 20;

export const SIDES = [
  ['left', 'Legacy'],
  ['right', 'New platform'],
  ['base', 'Snapshot'],
] as const;

export const fieldId = (key: string, column: string | null): string => `${key}::${column ?? '__row__'}`;

const STATE_WORDS: Record<string, string> = {
  needed: 'Changes a check',
  optional: 'No check depends on it',
  decided: 'Decided',
  auto: 'Merged automatically',
};

function shown(value: string | null): Node {
  if (value === null) return h('span', { class: 'none' }, 'not in export');
  return value === '' ? h('span', { class: 'none' }, 'empty') : h('span', { class: 'v' }, value);
}

function conflictRow(record: RecordView, field: FieldView, view: View, actions: Actions): HTMLElement {
  const id = fieldId(record.key, field.column);
  const groupLabel = `${field.label} for ${record.title}`;
  const radios: HTMLButtonElement[] = [];
  const cells = SIDES.map(([side, name]) => {
    const choice = field.choices.find((c) => c.sides.includes(side));
    if (!choice) {
      const value = side === 'left' ? field.left : side === 'right' ? field.right : field.base;
      return h('div', { class: `cell static ${side}` }, h('span', { class: 'src' }, name), shown(value));
    }
    const checked = field.chosen === choice.index;
    const button = h(
      'button',
      {
        type: 'button',
        role: 'radio',
        class: `cell pick ${side}`,
        'aria-checked': String(checked),
        tabindex: checked || (field.chosen === null && radios.length === 0) ? 0 : -1,
        'data-focus': `${id}::${side}`,
        onclick: () => actions.decide(record.key, field.column, choice.index),
      },
      h('span', { class: 'src' }, name),
      field.column === null ? h('span', { class: 'v' }, choice.value) : shown(choice.value),
      field.chosen !== null && h('span', { class: 'verdict' }, checked ? '✓ Kept' : 'Not used'),
    );
    radios.push(button);
    return button;
  });
  const checks = field.checks.map((i) => view.checks[i]?.text).filter(Boolean);
  const group = h(
    'div',
    {
      class: 'choices',
      role: 'radiogroup',
      'aria-label': groupLabel,
      onkeydown: (event: Event) => {
        const e = event as KeyboardEvent;
        const at = radios.indexOf(document.activeElement as HTMLButtonElement);
        const step = e.key === 'ArrowRight' || e.key === 'ArrowDown' ? 1 : e.key === 'ArrowLeft' || e.key === 'ArrowUp' ? -1 : 0;
        if (step && at >= 0) {
          e.preventDefault();
          radios[(at + step + radios.length) % radios.length]?.focus();
        }
        const number = Number(e.key);
        if (number >= 1 && number <= radios.length) {
          radios[number - 1]?.focus();
          radios[number - 1]?.click();
        }
      },
    },
    ...cells,
  );
  return h(
    'li',
    { class: `field ${field.state}`, 'data-field': id },
    h(
      'div',
      { class: 'fhead' },
      h('h3', {}, field.label),
      h('p', { class: 'why' }, STATE_WORDS[field.state] ?? '', field.actor === 'rules' ? ' by rule' : ''),
      field.state === 'decided' &&
        h(
          'button',
          {
            type: 'button',
            class: 'link',
            'data-focus': `${id}::undo`,
            'aria-label': `Reopen ${groupLabel}`,
            onclick: () => actions.revert(record.key, field.column),
          },
          'Reopen',
        ),
    ),
    group,
    isLong(field) &&
      h(
        'button',
        { type: 'button', class: 'link', 'data-focus': `${id}::compare`, onclick: () => actions.compare(`${field.label} · ${record.key}`, field.left ?? '', field.right ?? '') },
        'Compare legacy and new side by side',
      ),
    field.merged !== null &&
      h('p', { class: 'after' }, 'After merge: ', h('strong', {}, field.column === null ? (field.merged === 'true' ? 'record kept' : 'record dropped') : field.merged || 'empty')),
    checks.length > 0 && h('p', { class: 'affects' }, 'Affects ', h('code', {}, checks.join('  ·  '))),
  );
}

function plainRow(field: FieldView): HTMLElement {
  return h(
    'li',
    { class: `plain ${field.state}` },
    h('span', { class: 'pname' }, field.label),
    h('span', { class: 'pval' }, shown(field.merged)),
    h('span', { class: 'why' }, field.state === 'auto' ? 'one side changed' : 'identical'),
  );
}

export function recordDiff(record: RecordView, view: View, actions: Actions, showSame: boolean, toggle: () => void): HTMLElement {
  const conflicts = record.fields.filter((f) => f.choices.length > 0);
  const auto = record.fields.filter((f) => f.state === 'auto');
  const same = record.fields.filter((f) => f.state === 'same');
  return h(
    'div',
    { class: 'record' },
    h('div', { class: 'columns', 'aria-hidden': true }, ...SIDES.map(([side, name]) => h('span', { class: side }, name))),
    h('ul', { class: 'fields' }, ...conflicts.map((f) => conflictRow(record, f, view, actions))),
    auto.length > 0 && h('h3', { class: 'subhead' }, 'Merged without you'),
    auto.length > 0 && h('ul', { class: 'plains' }, ...auto.map(plainRow)),
    same.length > 0 &&
      h(
        'button',
        { type: 'button', class: 'link more', 'aria-expanded': String(showSame), 'data-focus': 'same', onclick: toggle },
        showSame ? 'Hide matching fields' : `Show ${same.length} matching fields`,
      ),
    showSame && h('ul', { class: 'plains' }, ...same.map(plainRow)),
  );
}
