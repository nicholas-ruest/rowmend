import * as monaco from 'monaco-editor/editor/editor.api.js';
import 'monaco-editor/editor/contrib/suggest/browser/suggestController.js';
import 'monaco-editor/editor/contrib/snippet/browser/snippetController2.js';
import 'monaco-editor/editor/contrib/hover/browser/hoverContribution.js';
import EditorWorker from 'monaco-editor/editor/editor.worker.js?worker';
import { Engine } from './engine';

self.MonacoEnvironment = { getWorker: () => new EditorWorker() };

const LANGUAGE = 'rowmend-rules';
const HELP: Record<string, string> = {
  resolve: '**resolve(key, column, sides)** is called once per conflict. Return "left", "right", "base" or None.',
  key: 'The row key of the conflicting record.',
  column: 'The conflicting column, or "__row__" when the question is whether the record exists.',
  sides: 'A dict of side name to value: "left" legacy, "right" new platform, "base" snapshot.',
};

let columns: readonly string[] = [];

monaco.languages.register({ id: LANGUAGE });
monaco.languages.setLanguageConfiguration(LANGUAGE, {
  comments: { lineComment: '#' },
  brackets: [['(', ')'], ['[', ']'], ['{', '}']],
  autoClosingPairs: [{ open: '(', close: ')' }, { open: '[', close: ']' }, { open: '{', close: '}' }, { open: '"', close: '"' }],
  onEnterRules: [{ beforeText: /:\s*$/, action: { indentAction: monaco.languages.IndentAction.Indent } }],
});
monaco.languages.setMonarchTokensProvider(LANGUAGE, {
  keywords: ['def', 'return', 'if', 'elif', 'else', 'for', 'in', 'and', 'or', 'not', 'pass', 'lambda', 'None', 'True', 'False'],
  tokenizer: {
    root: [
      [/#.*$/, 'comment'],
      [/"([^"\\]|\\.)*"|'([^'\\]|\\.)*'/, 'string'],
      [/\d+(\.\d+)?/, 'number'],
      [/[A-Za-z_]\w*/, { cases: { '@keywords': 'keyword', '@default': 'identifier' } }],
    ],
  },
});
// Column names of the open workspace, side names and the entry point.
monaco.languages.registerCompletionItemProvider(LANGUAGE, {
  triggerCharacters: ['"'],
  provideCompletionItems(model, position) {
    const word = model.getWordUntilPosition(position);
    const range = new monaco.Range(position.lineNumber, word.startColumn, position.lineNumber, word.endColumn);
    const quoted = model.getLineContent(position.lineNumber)[word.startColumn - 2] === '"';
    const literal = (value: string, detail: string) => ({
      label: value, detail, range, kind: monaco.languages.CompletionItemKind.Value, insertText: quoted ? value : `"${value}"`,
    });
    return {
      suggestions: [
        ...columns.map((c) => literal(c, 'column')),
        ...['left', 'right', 'base', '__row__'].map((s) => literal(s, 'side or row')),
        {
          label: 'def resolve', range, kind: monaco.languages.CompletionItemKind.Snippet,
          insertText: 'def resolve(key, column, sides):\n    if column == "${1:column}":\n        return "${2:right}"\n    return None',
          insertTextRules: monaco.languages.CompletionItemInsertTextRule.InsertAsSnippet,
        },
      ],
    };
  },
});
monaco.languages.registerHoverProvider(LANGUAGE, {
  provideHover(model, position) {
    const help = HELP[model.getWordAtPosition(position)?.word ?? ''];
    return help ? { contents: [{ value: help }] } : null;
  },
});

/** Microsoft's editor for resolution rules, with diagnostics from the Rust Starlark checker. */
export function editor(host: HTMLElement, value: string, known: readonly string[], changed: (v: string) => void) {
  columns = known;
  const instance = monaco.editor.create(host, {
    value,
    language: LANGUAGE,
    minimap: { enabled: false },
    fontSize: 14,
    scrollBeyondLastLine: false,
    automaticLayout: true,
    tabFocusMode: true,
    fixedOverflowWidgets: true,
    ariaLabel: 'Starlark resolution rules',
  });
  let timer: ReturnType<typeof setTimeout> | undefined;
  const lint = () => {
    const model = instance.getModel();
    if (!model) return;
    monaco.editor.setModelMarkers(model, 'lint', Engine.lintRules(instance.getValue()).map((d) => ({
      message: d.message,
      severity: d.error ? monaco.MarkerSeverity.Error : monaco.MarkerSeverity.Warning,
      startLineNumber: d.line, startColumn: d.column, endLineNumber: d.end_line, endColumn: d.end_column,
    })));
  };
  instance.onDidChangeModelContent(() => {
    changed(instance.getValue());
    clearTimeout(timer);
    timer = setTimeout(lint, 250);
  });
  lint();
  // Point at the line a failed run reported.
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
  return {
    value: instance.getValue(),
    mark,
    dispose: () => {
      clearTimeout(timer);
      instance.getModel()?.dispose();
      instance.dispose();
    },
  };
}

/** Character-level comparison of two long values; returns the disposer. */
export function difference(host: HTMLElement, legacy: string, fresh: string): () => void {
  const original = monaco.editor.createModel(legacy, 'plaintext');
  const modified = monaco.editor.createModel(fresh, 'plaintext');
  const instance = monaco.editor.createDiffEditor(host, {
    readOnly: true,
    automaticLayout: true,
    minimap: { enabled: false },
    wordWrap: 'on',
    diffWordWrap: 'on',
    renderSideBySide: host.clientWidth > 560,
    useInlineViewWhenSpaceIsLimited: true,
    scrollBeyondLastLine: false,
    originalAriaLabel: 'Legacy value',
    modifiedAriaLabel: 'New platform value',
  });
  instance.setModel({ original, modified });
  return () => {
    instance.dispose();
    original.dispose();
    modified.dispose();
  };
}
