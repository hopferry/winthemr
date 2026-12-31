<script lang="ts">
  import type { CompletionContext, CompletionResult } from '@codemirror/autocomplete';
  import { syntaxTree } from '@codemirror/language';
  import type { Diagnostic } from '@codemirror/lint';
  import type { EditorView } from '@codemirror/view';
  import { backend } from '$lib/backend';
  import { completeTheme, schema, type FieldSchema, type Problem, type StyleRule } from '$lib/model';
  import { assets } from '$lib/render/images';
  import { shaders } from '$lib/render/shader';
  import { app } from '$lib/state/app.svelte';
  import { doc } from '$lib/state/doc.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import Editor from './Editor.svelte';
  import { posOf } from './locate';

  // The file as it is, not as it looks from its other side.
  doc.openSide(doc.home);
  const theme = $derived(doc.theme!);
  type Tab = 'theme' | 'shader' | 'script' | 'rules';
  const scene = $derived(theme.wallpapers.map((w) => w.source).find((s) => s.type === 'scene'));
  // Coming from the scene panel means its script was asked for.
  let tab = $state<Tab>(doc.open_?.script || doc.panel === 'scene' ? 'script' : 'theme');
  const TABS: [Tab, string][] = [['theme', 'Theme'], ['shader', 'Shader'], ['script', 'Scripts'], ['rules', 'Style rules']];

  // ------------------------------------------------------------------ theme
  const text = $derived(JSON.stringify(theme, null, 2));
  let mistakes = $state.raw<Problem[]>([]);
  let editor = $state<Editor>();
  function read(next: string) {
    let raw: unknown;
    try { raw = JSON.parse(next); } catch { return; } // The editor underlines it.
    const { value, problems } = completeTheme(raw);
    mistakes = problems;
    if (problems.length) return;
    value.meta.id = theme.meta.id; // Its folder is named after it.
    if (JSON.stringify(value) !== JSON.stringify(theme)) doc.theme = value;
  }
  function checkTheme(t: string, view: EditorView): Diagnostic[] {
    try { return completeTheme(JSON.parse(t)).problems.map((p) => { const at = posOf(syntaxTree(view.state).topNode, t, p.path); return { ...at, severity: 'error', message: `${p.path.split('.').pop()} ${p.message}` }; }); } catch { return []; }
  }
  /** Field names, and values of enums, wherever the cursor is. */
  function suggest(c: CompletionContext): CompletionResult | null {
    const word = c.matchBefore(/"?[\w]*/);
    if (!word || (word.from === word.to && !c.explicit)) return null;
    const names = new Map<string, FieldSchema>();
    for (const s of Object.values(schema.structs)) for (const [k, f] of Object.entries(s)) names.set(k, f);
    return { from: word.from, options: [...names].map(([k, f]) => ({ label: `"${k}"`, info: f.doc, apply: `"${k}": `, type: 'property' })), validFor: /^"?\w*$/ };
  }

  // ----------------------------------------------------------------- shader
  const wall = $derived(doc.wallpaper);
  let version = $state(0);
  $effect(() => assets.onReady(() => version++));
  const source = $derived.by(() => { void version; return wall.type === 'shader' ? assets.text(wall.asset, theme.meta.id) : null; });
  // An edit is saved as a new file; keep the old text until that has loaded.
  let draft = $state<string | null>(null);
  // A new editor for each shader, but not each time this one is saved.
  let ours = '', kept = '';
  const page = $derived.by(() => { const now = wall.type === 'shader' ? wall.asset : ''; return now === ours ? kept : (kept = ours = now); });
  $effect(() => { if (wall.type !== 'shader') draft = null; else if (source !== null) draft = source; });
  const errors = (t: string): Diagnostic[] => {
    const lines = t.split('\n');
    return shaders().check(t).map((e) => { const n = Math.max(1, Math.min(lines.length, e.line)), from = lines.slice(0, n - 1).reduce((a, l) => a + l.length + 1, 0); return { from, to: from + Math.max(1, lines[n - 1].length), severity: 'error', message: e.message }; });
  };
  let saving = 0;
  function writeShader(next: string) {
    clearTimeout(saving);
    saving = window.setTimeout(async () => {
      if (wall.type !== 'shader' || next === source || shaders().check(next).length) return;
      try {
        const own = !wall.asset.startsWith('builtin:'), name = own ? wall.asset.split('/').pop()! : `${wall.asset.split('/').pop()}.hlsl`;
        const ref = await backend.addAsset(theme.meta.id, name, new TextEncoder().encode(next));
        ours = ref;
        if (wall.type === 'shader') wall.asset = ref;
      } catch (e) { app.toast(`Could not save the shader. ${e instanceof Error ? e.message : e}`, 'bad'); }
    }, 400);
  }
  const BLANK = '// @param speed 0.4 0.0 2.0\n// @param scale 3.0 1.0 10.0\n\nfloat4 main(float2 uv : TEXCOORD0) : SV_Target {\n  float2 p = (uv - 0.5) * float2(Resolution.x / Resolution.y, 1.0) * P1;\n  float t = Time * P0;\n  float wave = sin(p.x + sin(p.y * 1.7 + t)) * 0.5 + 0.5;\n  float3 color = lerp(C0.rgb, C1.rgb, wave);\n  color = lerp(color, C2.rgb, smoothstep(0.6, 1.0, sin(p.y * 2.0 - t + wave * 3.0)));\n  return float4(color, 1.0);\n}\n';
  async function newShader() { try { const ref = await backend.addAsset(theme.meta.id, `shader-${Date.now().toString(36)}.hlsl`, new TextEncoder().encode(BLANK)); doc.setWallpaper({ type: 'shader', asset: ref, params: {}, colors: [] }); } catch (e) { app.toast(String(e), 'bad'); } }

  // ----------------------------------------------------------------- script
  const SCENE = '$scene';
  let chosen = $state(doc.panel === 'scene' && doc.theme!.wallpapers.some((w) => w.source.type === 'scene') ? SCENE : (doc.open_?.id ?? doc.selected[0] ?? doc.theme!.widgets[0]?.id ?? SCENE));
  const holder = $derived<{ script: string | null } | undefined>(chosen === SCENE ? scene : doc.widget(chosen));
  const FIRST = $derived(chosen === SCENE
    ? `// Runs when an actor is clicked. Rules can use {state.clicks}.\nfn click(who) {\n    if who == "${scene?.actors[0]?.id ?? 'duck'}" { set("clicks", prop("clicks") + 1); }\n}\n`
    : '// Runs once a second.\nfn tick() {\n}\n');
  /** Rhai only runs in the engine; here we catch the slips a glance can. */
  function brackets(t: string): Diagnostic[] {
    const pairs: Record<string, string> = { ')': '(', ']': '[', '}': '{' }, open: [string, number][] = [];
    for (const m of t.matchAll(/\/\/.*|\/\*[\s\S]*?\*\/|"(?:[^"\\]|\\.)*"|`[^`]*`|[()[\]{}]/g)) {
      const c = m[0]; if (c.length > 1) continue;
      if ('([{'.includes(c)) open.push([c, m.index]); else if (open.at(-1)?.[0] === pairs[c]) open.pop(); else return [{ from: m.index, to: m.index + 1, severity: 'error', message: `This ${c} has no partner` }];
    }
    return open.length ? [{ from: open.at(-1)![1], to: open.at(-1)![1] + 1, severity: 'error', message: `This ${open.at(-1)![0]} is never closed` }] : [];
  }

  // ------------------------------------------------------------------ rules
  let part = $state<'taskbar' | 'start'>('taskbar');
  const rules = $derived(theme[part].rules);
  const TRY: Record<'taskbar' | 'start', [string, StyleRule][]> = {
    taskbar: [['Bold clock', { selector: 'SystemTray.DateTimeIconContent TextBlock#TimeInnerTextBlock', set: { FontWeight: 'Bold' } }], ['Bigger clock', { selector: 'SystemTray.DateTimeIconContent TextBlock#TimeInnerTextBlock', set: { FontSize: '15' } }], ['Round app buttons', { selector: 'Taskbar.TaskListButton > *#IconPanel > Border#BackgroundElement', set: { CornerRadius: '14' } }]],
    start: [['No tint', { selector: 'StartDocked.LauncherFrame Border#AcrylicOverlay', set: { Opacity: '0' } }], ['Square search', { selector: 'StartDocked.SearchBoxToggleButton Border#BorderElement', set: { CornerRadius: '0' } }]],
  };
  const setKey = (r: StyleRule, from: string, to: string) => { r.set = Object.fromEntries(Object.entries(r.set).map(([k, v]) => [k === from ? to : k, v])); };
</script>

<section aria-label="Code">
  <div class="tabs" role="tablist" aria-label="Files">{#each TABS as [id, name] (id)}<button role="tab" aria-selected={tab === id} onclick={() => (tab = id)}>{name}{#if id === 'theme' && mistakes.length}<i>{mistakes.length}</i>{/if}</button>{/each}</div>
  {#if tab === 'theme'}<Editor lang="json" label="Theme" value={text} check={checkTheme} complete={suggest} onchange={read} bind:this={editor} />
    {#if mistakes.length}<p class="foot wrong" role="alert"><span><b>{mistakes[0].path}</b> {mistakes[0].message}</span><button class="btn small" onclick={() => editor?.show((v) => posOf(syntaxTree(v.state).topNode, v.state.doc.toString(), mistakes[0].path))}>Show me</button></p>{/if}
  {:else if tab === 'shader'}
    {#if wall.type === 'shader' && draft !== null}{#key page}<Editor lang="hlsl" label="Shader" value={draft} check={errors} onchange={writeShader} />{/key}<p class="foot">{wall.asset.startsWith('builtin:') ? 'Change anything and it becomes your own copy.' : 'Saved while you type, whenever it compiles.'} <button class="btn small" onclick={newShader}>New shader</button></p>
    {:else}<div class="none"><h2>Paint with maths</h2><p>This wallpaper isn’t a shader yet.</p><button class="btn main" onclick={newShader}><Icon name="plus" size={16} />Start one</button></div>{/if}
  {:else if tab === 'script'}
    {#if theme.widgets.length || scene}
      <div class="row pick"><select class="input" aria-label="Script of" bind:value={chosen}>{#if scene}<option value={SCENE}>The scene{scene.script ? '' : ' (no script)'}</option>{/if}{#each theme.widgets as w (w.id)}<option value={w.id}>{w.name}{w.script ? '' : ' (no script)'}</option>{/each}</select></div>
      {#if holder && holder.script !== null}{#key chosen}<Editor lang="rhai" label="Script" value={holder.script} check={brackets} onchange={(t) => { if (holder) holder.script = t; }} />{/key}<p class="foot">Scripts run on your desktop, not in this preview.</p>
      {:else if holder}<div class="none"><h2>No script here</h2><p class="hint">A few lines can count, react to clicks or fetch something.</p><button class="btn main" onclick={() => { holder.script = FIRST; }}><Icon name="plus" size={16} />Write one</button></div>{/if}
    {:else}<div class="none"><h2>Nothing to script yet</h2><p>Scripts live inside widgets and scenes.</p></div>{/if}
  {:else}
    <div class="rules scroll">
      <div class="row pick"><select class="input" aria-label="Part of Windows" bind:value={part}><option value="taskbar">Taskbar</option><option value="start">Start</option></select><button class="btn main" onclick={() => rules.push({ selector: '', set: { Background: '$accent' } })}><Icon name="plus" size={15} />Rule</button></div>
      {#if (part === 'taskbar' && !theme.taskbar.styled) || (part === 'start' && theme.start.mode !== 'styled')}<p class="note"><Icon name="info" size={16} />Rules only work when this part has a new look.</p>{/if}
      {#each rules as r, i (i)}<div class="rule"><div class="row"><input class="input code" aria-label="Selector" placeholder="Taskbar.TaskListButton > Border" spellcheck="false" bind:value={r.selector} /><button class="btn flat small square" aria-label="Remove rule" onclick={() => rules.splice(i, 1)}><Icon name="close" size={14} /></button></div>
        {#each Object.entries(r.set) as [k, v] (k)}<div class="row set"><input class="input code" aria-label="Property" spellcheck="false" value={k} onchange={(e) => setKey(r, k, e.currentTarget.value.trim() || k)} /><input class="input code" aria-label="Value of {k}" spellcheck="false" value={v} oninput={(e) => (r.set[k] = e.currentTarget.value)} /><button class="btn flat small square" aria-label="Remove {k}" onclick={() => { delete r.set[k]; }}><Icon name="close" size={14} /></button></div>{/each}
        <button class="btn flat small" onclick={() => { let n = 1; while (`Property${n}` in r.set) n++; r.set[`Property${n}`] = ''; }}><Icon name="plus" size={13} />Property</button></div>
      {:else}<p class="hint">Rules change single parts of the real taskbar or Start menu, for people who know their XAML. Start from one of these:</p>
        <div class="tries">{#each TRY[part] as [name, rule] (name)}<button class="btn small" onclick={() => rules.push({ selector: rule.selector, set: { ...rule.set } })}>{name}</button>{/each}</div>{/each}
    </div>
  {/if}
</section>

<style>
  section { display: flex; flex-direction: column; min-height: 0; min-width: 0; background: var(--panel); border-right: 1px solid var(--line); } section > :global(.cm) { flex: 1; }
  .tabs { display: flex; gap: 2px; padding: 7px 10px; border-bottom: 1px solid var(--line); } .tabs button { padding: 6px 12px; border-radius: 9px; font-weight: 650; color: var(--ink-2); } .tabs button:hover { background: var(--hover); } .tabs [aria-selected='true'], .tabs [aria-selected='true']:hover { background: var(--ink); color: var(--panel); } i { margin-left: 6px; padding: 1px 6px; border-radius: 6px; font: 700 11px var(--font); background: #d92d20; color: #fff; }
  .foot { display: flex; align-items: center; justify-content: space-between; gap: 10px; min-height: 44px; padding: 6px 14px; border-top: 1px solid var(--line); color: var(--ink-2); font-size: 12.5px; } .wrong { background: var(--bad-bg); color: var(--bad); } .wrong b { font-family: var(--mono); font-size: 12px; } .wrong .btn { color: var(--ink); flex: none; } .none { flex: 1; display: grid; place-content: center; justify-items: center; gap: 12px; text-align: center; padding: 20px; } .pick { padding: 10px 12px; } .rules { flex: 1; padding: 0 4px 20px; } .rules > .hint, .note { margin: 6px 14px; } .note { display: flex; gap: 8px; font-weight: 600; }
  .tries { display: flex; flex-wrap: wrap; gap: 6px; padding: 8px 14px; } .rule { margin: 0 12px 12px; padding: 10px; border-radius: 12px; background: var(--hover); } .set { margin: 6px 0 0 16px; } .code { font: 12.5px var(--mono); }
</style>
