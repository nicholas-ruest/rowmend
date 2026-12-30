import { Engine } from './engine';
import { h, download } from './dom';

interface Source { format: string; text: string }
interface Inputs { left: Source; right: Source; base: Source | null; key: string; mapping: string; checks: string }

function dialog(title: string, ...body: Node[]): HTMLDialogElement {
  const node = h(
    'dialog',
    { 'aria-label': title },
    h('div', { class: 'dhead' }, h('h2', {}, title), h('button', { type: 'button', class: 'link', onclick: () => node.close() }, 'Close')),
    ...body,
  );
  const opener = document.activeElement as HTMLElement | null;
  // Menu items disappear when the menu closes, so focus returns to the menu button.
  const id = opener?.closest('.menu-items') ? 'files' : opener?.dataset['focus'];
  node.addEventListener('close', () => {
    node.remove();
    if (id) document.querySelector<HTMLElement>(`[data-focus="${CSS.escape(id)}"]`)?.focus();
  });
  document.body.append(node);
  node.showModal();
  return node;
}

const formatOf = (name: string): string => (name.endsWith('.json') ? 'json' : name.endsWith('.ion') ? 'ion' : 'csv');

export function importDialog(engine: Engine, done: (message: string) => void): void {
  const sample = JSON.parse(Engine.sampleInputs()) as Inputs;
  const error = h('p', { class: 'error', role: 'alert' });
  const source = (id: string, label: string, value: Source | null) => {
    const format = h('select', { id: `${id}-format`, 'aria-label': `${label} format` },
      ...['csv', 'json', 'ion'].map((f) => h('option', { value: f }, f.toUpperCase())));
    format.value = value?.format ?? 'csv';
    const text = h('textarea', { id, rows: 5, spellcheck: 'false' });
    text.value = value?.text ?? '';
    const file = h('input', {
      type: 'file', accept: '.csv,.json,.ion', 'aria-label': `${label} file`,
      onchange: () => {
        const chosen = file.files?.[0];
        if (!chosen) return;
        if (chosen.size > 2_000_000) {
          error.textContent = `${label}: files are limited to 2 MB.`;
          return;
        }
        format.value = formatOf(chosen.name);
        void chosen.text().then((t) => (text.value = t));
      },
    });
    return {
      node: h('fieldset', {}, h('legend', {}, label), h('div', { class: 'row' }, format, file), text),
      read: (): Source | null => (text.value.trim() ? { format: format.value, text: text.value } : null),
    };
  };
  const left = source('left', 'Legacy export', sample.left);
  const right = source('right', 'New platform export', sample.right);
  const base = source('base', 'Snapshot before the split (optional)', sample.base);
  const area = (id: string, label: string, value: string) => {
    const text = h('textarea', { id, rows: 4, spellcheck: 'false' });
    text.value = value;
    return { node: h('label', { for: id }, label, text), text };
  };
  const key = h('input', { id: 'key', value: sample.key });
  const mapping = area('mapping', 'Column mapping', sample.mapping);
  const checks = area('checks', 'Cutover checks', sample.checks);
  const node = dialog(
    'Open exports',
    h('p', { class: 'hint' }, 'Files stay in this browser. The sample below is synthetic; replace it with your own.'),
    left.node, right.node, base.node,
    h('label', { for: 'key' }, 'Key column (after renaming)', key),
    mapping.node, checks.node, error,
    h('div', { class: 'actions' },
      h('button', {
        type: 'button', class: 'primary',
        onclick: () => {
          const l = left.read();
          const r = right.read();
          if (!l || !r) {
            error.textContent = 'Both a legacy and a new export are required.';
            return;
          }
          const result = engine.open(JSON.stringify({
            left: l, right: r, base: base.read(), key: key.value.trim(), mapping: mapping.text.value, checks: checks.text.value,
          }));
          if (!result.ok) {
            error.textContent = `${result.message}. Your current work is unchanged.`;
            return;
          }
          node.close();
          done('Exports merged.');
        },
      }, 'Merge these exports')),
  );
}

export async function rulesDialog(engine: Engine, done: (message: string) => void): Promise<void> {
  const columns = engine.view().records[0]?.fields.map((f) => f.column).filter((c): c is string => c !== null) ?? [];
  const { editor } = await import('./monaco');
  const host = h('div', { class: 'code' });
  const error = h('p', { class: 'error', role: 'alert' });
  let code = '';
  const node = dialog(
    'Resolution rules',
    h('p', { class: 'hint' }, 'Starlark, run in your browser with step and memory limits. Rules only choose among values the exports already hold, and every choice can be reopened.'),
    host, error,
    h('div', { class: 'actions' },
      h('button', {
        type: 'button', class: 'primary',
        onclick: (event: Event) => {
          const apply = event.target as HTMLButtonElement;
          apply.disabled = true;
          error.textContent = '';
          instance.mark(null);
          void engine.applyRules(code).then((result) => {
            apply.disabled = false;
            if (!node.isConnected) return;
            if (!result.ok) {
              error.textContent = `${result.message}. Nothing was applied.`;
              instance.mark(result.message);
              return;
            }
            node.close();
            done(`Rules decided ${result.count} conflicts.`);
          });
        },
      }, 'Apply rules')),
  );
  const instance = editor(host, Engine.sampleRules(), columns, (value) => (code = value));
  code = instance.value;
  node.addEventListener('close', instance.dispose);
}

export function exportDialog(engine: Engine, needed: number): void {
  const error = h('p', { class: 'error', role: 'alert' });
  const button = (label: string, kind: string, file: string) =>
    h('button', {
      type: 'button',
      onclick: () => {
        const result = engine.export(kind);
        if (!result.ok) {
          error.textContent = result.message;
          return;
        }
        error.textContent = '';
        download(file, result.text);
      },
    }, label);
  dialog(
    'Export',
    h('p', { class: 'hint' }, needed > 0
      ? `${needed} conflicts can still change a check, so merged files are locked. The decision journal is available now.`
      : 'Conflicts no check depends on are filled from the new platform and listed in each reverse patch.'),
    h('div', { class: 'actions stack' },
      button('Merged CSV', 'csv', 'rowmend-merged.csv'),
      button('Merged JSON', 'json', 'rowmend-merged.json'),
      button('Merged Amazon Ion', 'ion', 'rowmend-merged.ion'),
      button('Reverse patch to legacy', 'reverse-left', 'rowmend-reverse-legacy.json'),
      button('Reverse patch to new platform', 'reverse-right', 'rowmend-reverse-new.json'),
      button('Decision journal with inclusion proofs', 'journal', 'rowmend-journal.json'),
      button('Change plan for the new platform (JSON)', 'plan', 'rowmend-plan.json'),
      button('Change plan as SQL', 'plan-sql', 'rowmend-plan.sql'),
      button('Sign-off record', 'signoff', 'rowmend-signoff.json'),
      h('button', {
        type: 'button',
        onclick: () => {
          const result = engine.receipt();
          if (!result.ok) {
            error.textContent = result.message;
            return;
          }
          error.textContent = '';
          download('rowmend-receipt.json', result.text);
        },
      }, 'Signed receipt for all of the above')),
    error,
  );
}

export function preflightDialog(engine: Engine): void {
  const verdict = h('p', { class: 'verdict-line', role: 'status' });
  const format = h('select', { id: 'fresh-format', 'aria-label': 'Fresh export format' },
    ...['json', 'csv', 'ion'].map((f) => h('option', { value: f }, f.toUpperCase())));
  const text = h('textarea', { id: 'fresh', rows: 8, spellcheck: 'false' });
  text.value = (JSON.parse(Engine.sampleInputs()) as Inputs).right.text;
  const file = h('input', {
    type: 'file', accept: '.csv,.json,.ion', 'aria-label': 'Fresh export file',
    onchange: () => {
      const chosen = file.files?.[0];
      if (!chosen || chosen.size > 2_000_000) return;
      format.value = formatOf(chosen.name);
      void chosen.text().then((t) => (text.value = t));
    },
  });
  dialog(
    'Preflight a fresh export',
    h('p', { class: 'hint' }, 'Paste a new export of the target platform, taken just before cutover. Every planned change is checked against what the target holds now.'),
    h('div', { class: 'row' }, format, file),
    h('label', { for: 'fresh' }, 'Fresh target export', text),
    verdict,
    h('div', { class: 'actions' },
      h('button', {
        type: 'button', class: 'primary',
        onclick: () => {
          const result = engine.preflight(format.value, text.value);
          verdict.textContent = result.ok ? result.text : result.message;
          verdict.className = result.ok && result.text.startsWith('Preflight clean') ? 'verdict-line ok' : 'verdict-line error';
        },
      }, 'Run preflight')),
  );
}

export function verifyDialog(): void {
  const verdict = h('p', { class: 'verdict-line', role: 'status' });
  const receipt = h('input', { type: 'file', id: 'receipt-file', accept: '.json' });
  const file = h('input', { type: 'file', id: 'checked-file' });
  dialog(
    'Verify a receipt',
    h('p', { class: 'hint' }, 'Checks the Ed25519 signature, then whether the file is byte-for-byte one that was signed. It does not prove who holds the key.'),
    h('label', { for: 'receipt-file' }, 'Receipt', receipt),
    h('label', { for: 'checked-file' }, 'File to check', file),
    verdict,
    h('div', { class: 'actions' },
      h('button', {
        type: 'button', class: 'primary',
        onclick: () => {
          const r = receipt.files?.[0];
          const f = file.files?.[0];
          if (!r || !f || r.size > 200_000 || f.size > 12_000_000) {
            verdict.textContent = 'Choose a receipt and a file of reasonable size.';
            verdict.className = 'verdict-line error';
            return;
          }
          void Promise.all([r.text(), f.arrayBuffer()]).then(([text, bytes]) => {
            const result = Engine.verifyReceipt(text, new Uint8Array(bytes));
            verdict.textContent = result.message;
            verdict.className = result.ok ? 'verdict-line ok' : 'verdict-line error';
          });
        },
      }, 'Verify')),
  );
}

export async function compareDialog(title: string, legacy: string, fresh: string): Promise<void> {
  const { difference } = await import('./monaco');
  const host = h('div', { class: 'code compare' });
  const node = dialog(
    `Compare ${title}`,
    h('p', { class: 'hint' }, 'Legacy on one side, new platform on the other; changed characters are highlighted.'),
    host,
  );
  node.addEventListener('close', difference(host, legacy, fresh));
}
