<script lang="ts">
  // CodeMirror in a shadow root: there it uses constructed style sheets, so
  // the page needs no inline styles and the CSP can stay strict.
  import { autocompletion, closeBrackets, closeBracketsKeymap, completionKeymap, type CompletionSource } from '@codemirror/autocomplete';
  import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
  import { json, jsonParseLinter } from '@codemirror/lang-json';
  import { bracketMatching, foldGutter, foldKeymap, HighlightStyle, indentOnInput, StreamLanguage, syntaxHighlighting } from '@codemirror/language';
  import { linter, lintGutter, lintKeymap, type Diagnostic } from '@codemirror/lint';
  import { EditorState } from '@codemirror/state';
  import { drawSelection, EditorView, highlightActiveLine, highlightActiveLineGutter, keymap, lineNumbers } from '@codemirror/view';
  import { tags as t } from '@lezer/highlight';
  import { onMount, untrack } from 'svelte';

  let { value, lang, label, check, complete, onchange }: { value: string; lang: 'json' | 'hlsl' | 'rhai'; label: string; check?: (text: string, view: EditorView) => Diagnostic[]; complete?: CompletionSource; onchange: (text: string) => void } = $props();
  let host: HTMLDivElement;
  let view: EditorView | undefined;

  const WORDS = {
    hlsl: /^(?:float[234]?|int[23]?|half|bool|void|return|if|else|for|while|break|continue|static|const|true|false|in|out|inout)\b/,
    rhai: /^(?:let|const|fn|if|else|for|in|while|loop|return|break|continue|true|false|this|switch|throw|try|catch)\b/,
  };
  const simple = (words: RegExp) => StreamLanguage.define<{ block: boolean }>({
    startState: () => ({ block: false }),
    token(s, st) {
      if (st.block) { if (s.match(/.*?\*\//)) st.block = false; else s.skipToEnd(); return 'comment'; }
      if (s.match('//')) { s.skipToEnd(); return 'comment'; }
      if (s.match('/*')) { st.block = true; return 'comment'; }
      if (s.match(/^"(?:[^"\\]|\\.)*"?/) || s.match(/^`[^`]*`?/)) return 'string';
      if (s.match(/^\d+(?:\.\d*)?|^\.\d+/)) return 'number';
      if (s.match(words)) return 'keyword';
      if (s.match(/^(?:Time|Audio|Mouse|Resolution|C[0-3]|P[0-7])\b/)) return 'atom';
      if (s.match(/^\w+(?=\s*\()/)) return 'propertyName';
      if (s.match(/^\w+/)) return null;
      s.next(); return null;
    },
    languageData: { commentTokens: { line: '//' } },
  });
  const look = EditorView.theme({
    '&': { height: '100%', fontSize: '13px', color: 'var(--ink)', background: 'var(--panel)' }, '&.cm-focused': { outline: 'none' }, '.cm-scroller': { fontFamily: 'var(--mono)', lineHeight: '1.6' }, '.cm-content': { caretColor: 'var(--ink)', padding: '10px 0' }, '.cm-cursor': { borderLeft: '2px solid var(--ink)' },
    '.cm-gutters': { background: 'var(--panel)', color: 'var(--ink-3)', border: '0' }, '.cm-activeLine, .cm-activeLineGutter': { background: 'var(--hover)' }, '&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground': { background: 'color-mix(in srgb, var(--sun) 38%, transparent)' },
    '.cm-tooltip': { background: 'var(--raise)', color: 'var(--ink)', border: '1px solid var(--line-2)', borderRadius: '10px', overflow: 'hidden' }, '.cm-tooltip-autocomplete > ul > li': { padding: '3px 10px', fontFamily: 'var(--mono)' }, '.cm-tooltip-autocomplete ul li[aria-selected]': { background: 'var(--sun)', color: 'var(--on-sun)' }, '.cm-diagnostic': { padding: '6px 10px', fontFamily: 'var(--font)' }, '.cm-foldPlaceholder': { background: 'var(--sink)', color: 'var(--ink-2)', border: '0', padding: '0 6px' },
  });
  const colors = HighlightStyle.define([
    { tag: [t.propertyName, t.function(t.variableName)], color: 'var(--code-name)' }, { tag: [t.string], color: 'var(--code-text)' }, { tag: [t.number, t.bool, t.null, t.atom], color: 'var(--code-number)' }, { tag: t.keyword, color: 'var(--code-word)', fontWeight: '600' }, { tag: t.comment, color: 'var(--ink-2)', fontStyle: 'italic' },
  ]);

  /** Selects a place and scrolls to it. */
  export function show(find: (view: EditorView) => { from: number; to: number }) { if (!view) return; const { from, to } = find(view); view.dispatch({ selection: { anchor: from, head: to }, effects: EditorView.scrollIntoView(from, { y: 'center' }) }); view.focus(); }

  onMount(() => {
    const root = host.attachShadow({ mode: 'open' });
    const sources = [lang === 'json' ? jsonParseLinter() : null, check ? (v: EditorView) => check(v.state.doc.toString(), v) : null].filter(Boolean) as ((v: EditorView) => Diagnostic[])[];
    view = new EditorView({
      parent: root, root,
      state: EditorState.create({ doc: value, extensions: [
        lineNumbers(), foldGutter(), highlightActiveLine(), highlightActiveLineGutter(), history(), drawSelection(), indentOnInput(), bracketMatching(), closeBrackets(), autocompletion(complete ? { override: [complete] } : {}), lintGutter(),
        linter((v) => { for (const s of sources) { const d = s(v); if (d.length) return d; } return []; }, { delay: 350 }),
        lang === 'json' ? json() : simple(WORDS[lang]), syntaxHighlighting(colors), look, EditorView.lineWrapping, EditorView.contentAttributes.of({ 'aria-label': label, tabindex: '0' }), EditorState.tabSize.of(2),
        keymap.of([...closeBracketsKeymap, ...defaultKeymap, ...historyKeymap, ...foldKeymap, ...completionKeymap, ...lintKeymap, indentWithTab]),
        EditorView.updateListener.of((u) => { if (u.docChanged) onchange(u.state.doc.toString()); }),
      ] }),
    });
    return () => view?.destroy();
  });
  // Changes from elsewhere (a slider, undo) flow in unless someone is typing here.
  $effect(() => { const text = value; untrack(() => { if (view && !view.hasFocus && text !== view.state.doc.toString()) view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text } }); }); });
</script>

<div class="cm" bind:this={host}></div>

<style>
  .cm { height: 100%; min-height: 0; overflow: hidden; --code-name: #0b57b0; --code-text: #11694a; --code-number: #a33a00; --code-word: #7b2f8f; }
  :global([data-mode='dark']) .cm { --code-name: #8cc4ff; --code-text: #8fe0b4; --code-number: #ffb27a; --code-word: #e7a3f5; }
</style>
