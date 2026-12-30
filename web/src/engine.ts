import init, { App } from './wasm/rm_wasm.js';
import type { View } from './contract';

const STORE = 'rowmend.workspace.v1';

export type Outcome = { ok: true } | { ok: false; message: string };

/** Thin transport to the Rust application service, with durable local state. */
export class Engine {
  private constructor(private readonly app: App) {}

  static async start(): Promise<{ engine: Engine; notice: string | null }> {
    await init();
    const engine = new Engine(new App());
    let notice: string | null = null;
    const saved = readStore();
    if (saved !== null) {
      const result = engine.run(() => engine.app.restore(saved), false);
      notice = result.ok ? null : `Saved work could not be restored (${result.message}). Showing the sample.`;
    }
    return { engine, notice };
  }

  view(): View {
    return JSON.parse(this.app.view()) as View;
  }

  private run(command: () => unknown, persist = true): Outcome {
    try {
      command();
    } catch (error) {
      return { ok: false, message: error instanceof Error ? error.message : String(error) };
    }
    if (persist) writeStore(this.app.save());
    return { ok: true };
  }

  decide(key: string, column: string | null, choice: number): Outcome {
    return this.run(() => this.app.decide(key, column ?? undefined, choice));
  }
  revert(key: string, column: string | null): Outcome {
    return this.run(() => this.app.revert(key, column ?? undefined));
  }
  undo(): Outcome & { key?: string } {
    let key: string | undefined;
    const outcome = this.run(() => (key = this.app.undo()));
    return { ...outcome, key };
  }
  applyRules(source: string): Outcome & { count: number } {
    let count = 0;
    const outcome = this.run(() => (count = this.app.apply_rules(source)));
    return { ...outcome, count };
  }
  open(inputsJson: string): Outcome {
    return this.run(() => this.app.open(inputsJson));
  }
  restore(text: string): Outcome {
    return this.run(() => this.app.restore(text));
  }
  export(kind: string): Outcome & { text: string } {
    let text = '';
    const outcome = this.run(() => (text = this.app.export(kind)), false);
    return { ...outcome, text };
  }
  save(): string {
    return this.app.save();
  }
  reset(): Outcome {
    return this.run(() => this.app.open(App.sample_inputs()));
  }
  static sampleInputs(): string {
    return App.sample_inputs();
  }
  static sampleRules(): string {
    return App.sample_rules();
  }
}

function readStore(): string | null {
  try {
    return localStorage.getItem(STORE);
  } catch {
    return null;
  }
}

function writeStore(value: string): void {
  try {
    localStorage.setItem(STORE, value);
  } catch {
    // Private mode or quota: the workspace still works, it just will not survive a reload.
  }
}
