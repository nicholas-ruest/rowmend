import type { View } from './contract';
import { h, download } from './dom';
import { Engine, type Outcome } from './engine';
import { checkList, importReport, journal, navigator, progress, progressLine } from './panels';
import { fieldId, recordDiff } from './record';
import { exportDialog, compareDialog, importDialog, preflightDialog, rulesDialog, verifyDialog } from './dialogs';
import { patternList, signoffPanel, type ReviewActions } from './review';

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
  let signer = '';
  // Which side panels the reviewer opened; survives re-rendering.
  const opened = new Map<string, boolean>();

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
    if (outcome.ok && !engine.saved) {
      failed = true;
      message = `${ok} This browser could not store it: use Files, Save workspace before leaving.`;
    }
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
    compare(title: string, legacy: string, fresh: string) {
      void compareDialog(title, legacy, fresh);
    },
    decide(key: string, column: string | null, choice: number) {
      const result = engine.decide(key, column, choice);
      report(result, result.settled.length ? `Decision recorded. Now settled: ${result.settled.join('; ')}` : 'Decision recorded.');
      refresh();
    },
    revert(key: string, column: string | null) {
      report(engine.revert(key, column), 'Conflict reopened.');
      refresh(`${fieldId(key, column)}::right`);
    },
  };
  const review: ReviewActions = {
    accept(pattern, side) {
      report(engine.acceptPattern(pattern.id, side), `Decided ${pattern.undecided} ${pattern.label} conflicts together. Reopen any of them individually.`);
      refresh();
    },
    submit(name) {
      report(engine.submit(name), 'Submitted for approval.');
      signer = '';
      refresh();
    },
    approve(name) {
      report(engine.approve(name), 'Approved.');
      refresh();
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
  // Runs while the item still has focus, then closes the menu.
  const item = (label: string, id: string, run: () => void) =>
    tool(label, id, () => {
      run();
      menuOpen = false;
      const menu = document.getElementById('files-menu');
      if (menu) menu.hidden = true;
      document.querySelector('[data-focus="files"]')?.setAttribute('aria-expanded', 'false');
    });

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
    const panel = (part: string, title: string, open: boolean, body: Node) =>
      h(
        'details',
        { open: opened.get(part) ?? open, 'data-part': part, ontoggle: (e: Event) => opened.set(part, (e.target as HTMLDetailsElement).open) },
        h('summary', {}, title),
        body,
      );
    const waiting = view.patterns.filter((p) => p.undecided > 0).length;
    root.replaceChildren(
      h(
        'header',
        {},
        h('h1', {}, 'Rowmend'),
        h('p', { class: 'context' }, `${view.navigator.length} records differ · ${view.identical} identical`),
        h(
          'nav',
          { 'aria-label': 'Workspace' },
          tool('Undo', 'undo', undo),
          tool('Export', 'export', () => exportDialog(engine, view.needed), view.needed === 0 ? 'primary' : ''),
          h(
            'div',
            { class: 'menu' },
            h(
              'button',
              {
                type: 'button',
                'data-focus': 'files',
                'aria-expanded': String(menuOpen),
                'aria-controls': 'files-menu',
                onclick: () => {
                  menuOpen = !menuOpen;
                  refresh('files');
                },
              },
              'Files ▾',
            ),
            h(
              'div',
              { id: 'files-menu', class: 'menu-items', hidden: !menuOpen },
              item('Open exports', 'open', () => importDialog(engine, after)),
              item('Resolution rules', 'rules', () => void rulesDialog(engine, after)),
              item('Save workspace', 'save', () => download('rowmend-workspace.json', engine.save())),
              item('Restore workspace', 'restore', restoreFile),
              Engine.unreadable() !== null &&
                item('Download unreadable saved work', 'unreadable', () => download('rowmend-unreadable.json', Engine.unreadable() ?? '')),
              item('Preflight a fresh export', 'preflight', () => preflightDialog(engine)),
              item('Verify a receipt', 'verify', verifyDialog),
              item('Reset sample', 'reset', () => {
                const result = engine.reset();
                if (result.ok) after('Sample reloaded.');
              }),
            ),
          ),
        ),
      ),
      h(
        'section',
        { class: view.needed === 0 ? 'status done' : 'status', 'aria-label': 'Progress' },
        h('p', { class: 'headline' }, progressLine(view)),
        view.conflicts > 0 && progress(view),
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
          view.patterns.length > 0 && panel('patterns', `Systematic differences (${waiting} open)`, wide, patternList(view, review)),
          panel('checks', `Cutover checks: ${settled} of ${view.checks.length} settled`, wide, checkList(view)),
          panel('signoff', `Sign-off: ${view.signoff.state}`, view.signoff.state !== 'locked', signoffPanel(view, signer, (v) => (signer = v), review)),
          panel('report', 'What the import did', false, importReport(view)),
          panel(
            'journal',
            `Decision history (${view.journal.length})`,
            false,
            h('div', {}, journal(view), h('ul', { class: 'report' }, ...view.activity.map((line) => h('li', {}, line))),
              h('p', { class: 'root' }, 'Journal root ', h('code', {}, view.root.slice(0, 16)))),
          ),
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
    else if (e.key === 'Escape' && menuOpen) {
      menuOpen = false;
      refresh('files');
    } else if (e.key === 'Escape' && listOpen) {
      listOpen = false;
      refresh('list');
    }
  });

  document.addEventListener('click', (e) => {
    const target = e.target as Node;
    if (!menuOpen || !(target instanceof Element) || !target.isConnected || target.closest('.menu')) return;
    menuOpen = false;
    refresh();
  });

  render();
}

main().catch((error: unknown) => {
  root.replaceChildren(
    h('p', { class: 'boot error', role: 'alert' },
      `The reconciliation engine did not start: ${error instanceof Error ? error.message : String(error)}. It needs WebAssembly; nothing was changed.`),
  );
});
