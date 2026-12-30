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
  return { value: instance.getValue(), dispose: () => instance.dispose() };
}
