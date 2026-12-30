import * as monaco from 'monaco-editor/editor/editor.api.js';
import 'monaco-editor/languages/definitions/python/register.js';
import EditorWorker from 'monaco-editor/editor/editor.worker.js?worker';

self.MonacoEnvironment = { getWorker: () => new EditorWorker() };

/** Microsoft's editor, highlighting Starlark with its Python grammar. */
export function editor(host: HTMLElement, value: string, changed: (v: string) => void) {
  const instance = monaco.editor.create(host, {
    value,
    language: 'python',
    minimap: { enabled: false },
    fontSize: 14,
    scrollBeyondLastLine: false,
    automaticLayout: true,
    tabFocusMode: true,
    ariaLabel: 'Starlark resolution rules',
  });
  instance.onDidChangeModelContent(() => changed(instance.getValue()));
  // Point at the line Starlark reported.
  const mark = (message: string | null) => {
    const model = instance.getModel();
    if (!model) return;
    const at = message?.match(/rules\.star:(\d+):(\d+)/);
    const line = Number(at?.[1]);
    monaco.editor.setModelMarkers(model, 'starlark', at && line <= model.getLineCount()
      ? [{ message: message ?? '', severity: monaco.MarkerSeverity.Error, startLineNumber: line, startColumn: Number(at[2]), endLineNumber: line, endColumn: model.getLineMaxColumn(line) }]
      : []);
    if (at) instance.revealLine(line);
  };
  return { value: instance.getValue(), mark, dispose: () => instance.dispose() };
}
