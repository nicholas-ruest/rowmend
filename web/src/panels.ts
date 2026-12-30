import type { NavItem, View } from './contract';
import { h } from './dom';

export function progressLine(view: View): string {
  if (view.conflicts === 0) return 'These exports agree. There is nothing to decide.';
  if (view.needed === 0) return 'Every check now has one possible answer. You can export.';
  return `${view.needed} of ${view.conflicts} conflicts can still change a check`;
}

/** One mark per conflict, grouped by record: the whole job at a glance. */
export function seam(view: View, current: string, select: (key: string) => void): HTMLElement {
  return h(
    'div',
    { class: 'seam', 'aria-hidden': true },
    ...view.navigator.map((item) =>
      h(
        'span',
        { class: item.key === current ? 'group on' : 'group', title: item.key, onclick: () => select(item.key) },
        ...item.stitches.map((s) => h('i', { class: s })),
      ),
    ),
  );
}

export function navigator(view: View, current: string, filter: string, select: (key: string) => void): HTMLElement {
  const title = (key: string) => view.records.find((r) => r.key === key)?.title ?? key;
  const query = filter.trim().toLowerCase();
  const items = view.navigator.filter((i) => !query || `${i.key} ${title(i.key)}`.toLowerCase().includes(query));
  const entry = (item: NavItem) =>
    h(
      'li',
      {},
      h(
        'button',
        {
          type: 'button',
          class: 'nav-item',
          'aria-current': item.key === current ? 'true' : 'false',
          'data-focus': `nav::${item.key}`,
          onclick: () => select(item.key),
        },
        h('span', { class: 'name' }, title(item.key)),
        h('span', { class: 'key' }, item.key),
        h(
          'span',
          { class: 'count' },
          item.needed > 0 ? `${item.needed} to decide` : item.stitches.includes('decided') ? 'done' : 'optional',
        ),
      ),
    );
  const group = (label: string, list: NavItem[]) =>
    list.length > 0 && h('div', {}, h('h2', {}, label), h('ul', {}, ...list.map(entry)));
  return h(
    'div',
    { class: 'navlist' },
    group('Needs you', items.filter((i) => i.needed > 0)),
    group('Settled or optional', items.filter((i) => i.needed === 0)),
    items.length === 0 && h('p', { class: 'empty' }, query ? 'No record matches that search.' : 'No records differ.'),
  );
}

export function checkList(view: View): HTMLElement {
  return h(
    'ol',
    { class: 'checks' },
    ...view.checks.map((check) =>
      h(
        'li',
        { class: check.settled ? 'settled' : 'open' },
        h('code', {}, check.text),
        h('p', { class: 'status' }, check.settled ? 'One possible answer' : `${check.needed} conflicts can still change it`),
        check.settled &&
          h(
            'table',
            {},
            h('tbody', {}, ...check.answer.map(([k, v]) => h('tr', {}, h('th', { scope: 'row' }, k), h('td', {}, v)))),
          ),
        check.settled && check.answer.length === 0 && h('p', { class: 'status' }, 'No rows match.'),
      ),
    ),
  );
}

export function journal(view: View): HTMLElement {
  if (view.journal.length === 0) return h('p', { class: 'empty' }, 'No decisions yet. Reverting never erases an entry.');
  return h(
    'ol',
    { class: 'journal', reversed: true },
    ...[...view.journal].reverse().slice(0, 40).map((e) => h('li', {}, e.text, ' ', h('code', {}, e.link))),
  );
}
