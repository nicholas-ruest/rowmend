import type { View } from './contract';
import { h, download } from './dom';
import { Engine, type Outcome } from './engine';
import { checkList, journal, navigator, progressLine, seam } from './panels';
import { fieldId, recordDiff } from './record';
import { exportDialog, importDialog, rulesDialog } from './dialogs';

const root = document.querySelector<HTMLDivElement>('#app') as HTMLDivElement;

async function main(): Promise<void> {
  const { engine, notice } = await Engine.start();
  let view: View = engine.view();
  let current = view.next?.[0] ?? view.navigator[0]?.key ?? '';
  let filter = '';
  let message = notice ?? '';
  let failed = notice !== null;
  let showSame = false;
  let listOpen = false;
  let menuOpen = false;

  const announce = h('p', { class: 'sr', 'aria-live': 'polite' });
  document.body.append(announce);

  const refresh = (focus?: string) => {
    const active = focus ?? (document.activeElement as HTMLElement | null)?.dataset['focus'];
    view = engine.view();
    if (!view.records.some((r) => r.key === current)) current = view.navigator[0]?.key ?? '';
    render();
    if (active) document.querySelector<HTMLElement>(`[data-focus="${CSS.escape(active)}"]`)?.focus({ preventScroll: true });
  };
  const report = (outcome: Outcome, ok: string) => {
    failed = !outcome.ok;
    message = outcome.ok ? ok : outcome.message;
    announce.textContent = `${message} ${outcome.ok ? progressLine(engine.view()) : ''}`;
  };
  const select = (key: string, focus?: string) => {
    current = key;
    listOpen = false;
    showSame = false;
    refresh(focus);
  };
  const step = (delta: number) => {
    const keys = view.navigator.map((i) => i.key);
    const at = keys.indexOf(current);
    const next = keys[(at + delta + keys.length) % keys.length];
    if (next) select(next);
  };
  const jumpNext = () => {
    const next = view.next;
    if (!next) return;
    current = next[0];
    listOpen = false;
    refresh();
    const node = document.querySelector<HTMLElement>(`[data-field="${CSS.escape(fieldId(next[0], next[1]))}"]`);
    node?.querySelector<HTMLElement>('[role="radio"][tabindex="0"]')?.focus();
    node?.scrollIntoView({ block: 'center' });
  };
  const undo = () => {
    const result = engine.undo();
    if (result.ok && result.key) current = result.key;
    report(result, 'Reopened the last decision.');
    refresh();
  };
  const actions = {
    decide(key: string, column: string | null, choice: number) {
      const result = engine.decide(key, column, choice);
      report(result, 'Decision recorded.');
      refresh();
    },
    revert(key: string, column: string | null) {
      report(engine.revert(key, column), 'Conflict reopened.');
      refresh(`${fieldId(key, column)}::right`);
    },
  };
  const after = (text: string) => {
    message = text;
    failed = false;
    current = '';
    view = engine.view();
    current = view.next?.[0] ?? view.navigator[0]?.key ?? '';
    announce.textContent = `${text} ${progressLine(view)}`;
    render();
  };
  const restoreFile = () => {
    const input = h('input', {
      type: 'file',
      accept: '.json',
      onchange: () => {
        const file = input.files?.[0];
        if (!file) return;
        void file.text().then((text) => {
          const result = engine.restore(text);
          if (result.ok) after('Workspace restored.');
          else {
            report({ ok: false, message: `${result.message}. Your current work is unchanged.` }, '');
            refresh();
          }
        });
      },
    });
    input.click();
  };

  const tool = (label: string, id: string, onclick: () => void, extra = '') =>
    h('button', { type: 'button', class: extra, 'data-focus': id, onclick }, label);

  function render(): void {
    const record = view.records.find((r) => r.key === current);
    const position = view.navigator.findIndex((i) => i.key === current) + 1;
    const settled = view.checks.filter((c) => c.settled).length;
    const list = () => navigator(view, current, filter, (key) => select(key, `nav::${key}`));
    const listHost = h('div', {}, list());
    const search = h('input', {
      type: 'search',
      placeholder: 'Find a record',
      'aria-label': 'Find a record',
      value: filter,
      'data-focus': 'search',
      oninput: () => {
        filter = search.value;
        listHost.replaceChildren(list());
      },
    });
    const wide = window.matchMedia('(min-width: 1100px)').matches;
    root.replaceChildren(
      h(
        'header',
        {},
        h('h1', {}, 'Rowmend'),
        h('p', { class: 'context' }, `${view.navigator.length} records differ · ${view.identical} identical`),
        h(
          'nav',
          { 'aria-label': 'Workspace', class: menuOpen ? 'open' : '' },
          h(
            'div',
            { class: 'secondary' },
            tool('Open exports', 'open', () => importDialog(engine, after)),
            tool('Rules', 'rules', () => void rulesDialog(engine, after)),
            tool('Save', 'save', () => download('rowmend-workspace.json', engine.save())),
            tool('Restore', 'restore', restoreFile),
            tool('Reset sample', 'reset', () => {
              const result = engine.reset();
              if (result.ok) after('Sample reloaded.');
            }),
          ),
          h(
            'button',
            {
              type: 'button',
              class: 'menu',
              'data-focus': 'menu',
              'aria-expanded': String(menuOpen),
              onclick: () => {
                menuOpen = !menuOpen;
                refresh('menu');
              },
            },
            'Menu',
          ),
          tool('Undo', 'undo', undo),
          tool('Export', 'export', () => exportDialog(engine, view.needed), view.needed === 0 ? 'primary' : ''),
        ),
      ),
      h(
        'section',
        { class: view.needed === 0 ? 'status done' : 'status', 'aria-label': 'Progress' },
        h('p', { class: 'headline' }, progressLine(view)),
        seam(view, current, select),
        h('p', { class: failed ? 'message error' : 'message', role: failed ? 'alert' : 'status' }, message),
      ),
      h(
        'main',
        {},
        h('aside', { class: listOpen ? 'navigator open' : 'navigator', 'aria-label': 'Conflicting records' }, search, listHost),
        h(
          'section',
          { id: 'editor', class: 'editor', tabindex: -1, 'aria-label': 'Record editor' },
          record
            ? h(
                'div',
                {},
                h(
                  'div',
                  { class: 'rhead' },
                  h('div', {}, h('h2', {}, record.title), h('p', { class: 'key' }, record.key)),
                  view.next
                    ? tool('Next decision', 'next', jumpNext, 'primary')
                    : view.conflicts > 0 && tool('Export merged data', 'finish', () => exportDialog(engine, view.needed), 'primary'),
                ),
                recordDiff(record, view, actions, showSame, () => {
                  showSame = !showSame;
                  refresh();
                }),
              )
            : h('p', { class: 'empty big' }, 'No record differs between these exports. Open other exports to reconcile them.'),
        ),
        h(
          'aside',
          { class: 'side', 'aria-label': 'Cutover checks and history' },
          h('details', { open: wide, 'data-part': 'checks' }, h('summary', {}, `Cutover checks: ${settled} of ${view.checks.length} settled`), checkList(view)),
          h('details', { 'data-part': 'journal' }, h('summary', {}, `Decision history (${view.journal.length})`), journal(view),
            h('p', { class: 'root' }, 'Journal root ', h('code', {}, view.root.slice(0, 16)))),
        ),
      ),
      h(
        'div',
        { class: 'pager' },
        tool('Previous', 'prev', () => step(-1)),
        h(
          'button',
          {
            type: 'button',
            'data-focus': 'list',
            'aria-expanded': String(listOpen),
            onclick: () => {
              listOpen = !listOpen;
              refresh('list');
            },
          },
          listOpen ? 'Close list' : `Record ${position} of ${view.navigator.length}`,
        ),
        tool('Following', 'follow', () => step(1)),
      ),
      h('footer', {}, h('p', {}, 'Keys: J and K move between records, N jumps to the next decision, 1–3 choose a value, U undoes.'),
        h('p', {}, 'MIT · synthetic sample · runs entirely in this tab · ',
          h('a', { href: 'https://github.com/nicholas-ruest/rowmend-dream-machine-20261229' }, 'source'))),
    );
  }

  document.addEventListener('keydown', (e) => {
    const target = e.target as HTMLElement;
    if (e.ctrlKey || e.metaKey || e.altKey || target.closest('input, textarea, select, dialog')) return;
    if (e.key === 'j') step(1);
    else if (e.key === 'k') step(-1);
    else if (e.key === 'n') jumpNext();
    else if (e.key === 'u') undo();
    else if (e.key === 'Escape' && listOpen) {
      listOpen = false;
      refresh('list');
    }
  });

  render();
}

main().catch((error: unknown) => {
  root.replaceChildren(
    h('p', { class: 'boot error', role: 'alert' },
      `The reconciliation engine did not start: ${error instanceof Error ? error.message : String(error)}. It needs WebAssembly; nothing was changed.`),
  );
});
