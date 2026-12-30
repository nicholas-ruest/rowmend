import type { PatternView, View } from './contract';
import { h } from './dom';

export interface ReviewActions {
  accept(pattern: PatternView, side: 'left' | 'right'): void;
  submit(name: string): void;
  approve(name: string): void;
}

/** Conflicts that share one explanation, each acceptable as a single step. */
export function patternList(view: View, actions: ReviewActions): HTMLElement {
  return h(
    'ul',
    { class: 'patterns' },
    ...view.patterns.map((p) => {
      const what = `${p.undecided} ${p.label} conflicts`;
      const pick = (side: 'left' | 'right', words: string) =>
        h('button', { type: 'button', 'data-focus': `pattern::${p.id}::${side}`, 'aria-label': `${words} for ${what}`, onclick: () => actions.accept(p, side) }, words);
      return h(
        'li',
        {},
        h('p', {}, h('strong', {}, p.label), `: ${p.relation} in ${p.records} records`),
        h('code', {}, `e.g. ${p.example}`),
        p.undecided > 0
          ? h('div', { class: 'row' }, pick('left', 'Keep legacy'), pick('right', 'Keep new'))
          : h('p', { class: 'why' }, 'All decided'),
      );
    }),
  );
}

export function signoffPanel(view: View, name: string, typed: (v: string) => void, actions: ReviewActions): HTMLElement {
  const { state, detail } = view.signoff;
  const approving = state === 'submitted';
  const acting = state === 'open' || state === 'stale' || approving;
  const input = h('input', { id: 'signer', value: name, maxlength: 64, autocomplete: 'off', 'data-focus': 'signer', oninput: () => typed(input.value) });
  return h(
    'form',
    {
      class: `signoff ${state}`,
      onsubmit: (e: Event) => {
        e.preventDefault();
        if (approving) actions.approve(input.value);
        else actions.submit(input.value);
      },
    },
    h('p', {}, detail),
    acting && h('label', { for: 'signer' }, approving ? 'Approver name (someone else)' : 'Your name', input),
    acting && h('button', { type: 'submit', 'data-focus': 'sign' }, approving ? 'Approve' : 'Submit for approval'),
    h('p', { class: 'why' }, 'Names are recorded as typed, not authenticated.'),
  );
}
