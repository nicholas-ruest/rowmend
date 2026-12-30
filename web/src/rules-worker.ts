import init, { App } from './wasm/rm_wasm.js';

export interface RulesJob { saved: string; source: string }
export type RulesResult = { ok: true; count: number; saved: string } | { ok: false; message: string };

// Rules run here so that a runaway rule can be stopped without freezing the page.
self.onmessage = async (event: MessageEvent<RulesJob>) => {
  try {
    await init();
    const app = new App();
    app.restore(event.data.saved);
    const count = app.apply_rules(event.data.source);
    self.postMessage({ ok: true, count, saved: app.save() } satisfies RulesResult);
  } catch (error) {
    self.postMessage({ ok: false, message: error instanceof Error ? error.message : String(error) } satisfies RulesResult);
  }
};
