<script>
  import { asset } from "$app/paths";
  import { onMount } from "svelte";
  import { convertText, MAX_TEXT_CODE_POINTS, textLength } from "#lib/api.js";
  import { registerWebMcpTool } from "#lib/webmcp.js";
  import ReportGroup from "#lib/ReportGroup.svelte";

  let source = $state("");
  let converted = $state(/** @type {import('#lib/types.d.ts').ConversionResponse | null} */ (null));
  let isWorking = $state(false);
  let status = $state("文章を入力すると變換結果と確認候補を表示します。");
  let error = $state("");
  let copied = $state(false);
  let isComposing = $state(false);
  let debounceTimer = /** @type {ReturnType<typeof setTimeout> | undefined} */ (undefined);
  let requestVersion = 0;
  let characterCount = $derived(textLength(source));
  let canConvert = $derived(
    !isWorking && !isComposing && source.trim().length > 0 && characterCount <= MAX_TEXT_CODE_POINTS,
  );
  let reportCount = $derived(
    converted
      ? [
          ...converted.report.unresolved_ambiguous_characters,
          ...converted.report.boundary_skipped_compound_replacements,
          ...converted.report.unresolved_bunka_replacements,
        ].reduce((count, item) => count + item.count, 0)
      : 0,
  );

  onMount(() => {
    try {
      registerWebMcpTool();
    } catch (cause) {
      console.warn("WebMCP tool registration failed", cause);
    }
  });

  async function convert() {
    clearTimeout(debounceTimer);
    if (!canConvert) return;

    const version = ++requestVersion;
    const text = source;
    isWorking = true;
    error = "";
    copied = false;
    status = "變換しています…";
    try {
      const result = await convertText(text);
      if (version !== requestVersion) return;
      converted = result;
      status = "變換が完了しました。原文と照らし合はせて確認してください。";
    } catch (cause) {
      if (version !== requestVersion) return;
      error = cause instanceof Error ? cause.message : "變換に失敗しました。";
      status = "變換できませんでした。入力を確認して、もう一度お試しください。";
    } finally {
      if (version === requestVersion) isWorking = false;
    }
  }

  async function copyResult() {
    if (!converted) return;
    try {
      await navigator.clipboard.writeText(converted.result);
      copied = true;
      status = "變換結果をclipboardへcopyしました。";
    } catch {
      status = "clipboardへcopyできませんでした。browserのpermissionを確認してください。";
    }
  }

  function clearText() {
    clearTimeout(debounceTimer);
    requestVersion += 1;
    isWorking = false;
    source = "";
    converted = null;
    error = "";
    copied = false;
    status = "入力を消去しました。";
  }

  function inputChanged() {
    clearTimeout(debounceTimer);
    requestVersion += 1;
    isWorking = false;
    converted = null;
    error = "";
    copied = false;
    status = "入力が變はりました。";
    if (!isComposing && source.trim() && characterCount <= MAX_TEXT_CODE_POINTS) {
      debounceTimer = setTimeout(convert, 500);
    }
  }

  function compositionStarted() {
    isComposing = true;
    clearTimeout(debounceTimer);
    requestVersion += 1;
    isWorking = false;
  }

  function compositionEnded() {
    isComposing = false;
    inputChanged();
  }
</script>

<svelte:head>
  <title>segzify — 正字・正かなづかひ變換</title>
  <meta
    name="description"
    content="日本語文を正字・正かなづかひに變換します。"
  />
</svelte:head>

<div class="page-shell">
  <header class="top-bar">
    <a class="brand" href="/" aria-label="segzify home">
      <img src={asset("favicon.svg")} alt="" width="32" height="32" />
      <span>segzify</span>
    </a>
  </header>

  <main>
    <section class="intro" aria-labelledby="page-title">
      <h1 id="page-title">文章を正字・正かなづかひに變換</h1>
      <p class="intro-copy">
        入力した文章を變換します。迷ひやすい箇所も確認できます。變換結果は必ずしも正確ではありません。原文と照らし合はせて御確認ください。
      </p>
    </section>

    <section class="converter-card" aria-label="文章の變換">
      <div class="editor-grid">
        <div class="editor-panel">
          <div class="field-heading">
            <label for="source">原文</label>
            <span class={{ "character-count": true, "over-limit": characterCount > MAX_TEXT_CODE_POINTS }}>
              {characterCount.toLocaleString("ja-JP")} / {MAX_TEXT_CODE_POINTS.toLocaleString("ja-JP")}
            </span>
          </div>
          <textarea
            id="source"
            bind:value={source}
            oninput={inputChanged}
            oncompositionstart={compositionStarted}
            oncompositionend={compositionEnded}
            placeholder="ここに日本語の文章を入力してください"
            aria-describedby="input-help status-message"
            spellcheck="false"
          ></textarea>
          <p id="input-help" class="field-help">最大10,000文字。入力文は變換のため一時的に處理し、保存しません。</p>
        </div>

        <div class="editor-panel result-panel">
          <div class="field-heading">
            <h2>變換結果</h2>
            {#if converted}
              <button class="text-button" type="button" onclick={copyResult}>
                {copied ? "copyしました" : "結果をcopy"}
              </button>
            {/if}
          </div>
          <div class={{ "result-box": true, empty: !converted }} aria-label="變換結果" aria-live="polite">
            {#if converted}
              <pre>{converted.result}</pre>
            {:else}
              <p>變換結果がここに表示されます。</p>
            {/if}
          </div>
        </div>
      </div>

      <div class="action-row">
        <p id="status-message" class="status-message" role="status" aria-live="polite">{status}</p>
        <div class="actions">
          <button
            class="text-button clear-button"
            type="button"
            onclick={clearText}
            disabled={!source && !converted}
          >
            消去
          </button>
          <button class="primary-button" type="button" onclick={convert} disabled={!canConvert}>
            {isWorking ? "變換中…" : "變換する"}
            <span aria-hidden="true">→</span>
          </button>
        </div>
      </div>

      {#if error}
        <p class="error-message" role="alert">{error}</p>
      {/if}
    </section>

    {#if converted}
      <section class="report-card" aria-labelledby="report-title">
        <div class="report-heading">
          <div>
            <p class="eyebrow">確認の手がかり</p>
            <h2 id="report-title">變換時に見つかった候補</h2>
          </div>
          <span class="report-count">{reportCount}件</span>
        </div>
        <p class="report-help">候補は誤變換や未變換を網羅するものではありません。文章全體を確認してください。</p>
        <div class="report-grid">
          <ReportGroup
            title="曖昧な字"
            items={converted.report.unresolved_ambiguous_characters.map(
              (item) => `${item.character}（${item.count}件）: ${item.candidates.join("、")}`,
            )}
          />
          <ReportGroup
            title="語境界のため見送った熟語"
            items={converted.report.boundary_skipped_compound_replacements.map(
              (item) => `${item.source} → ${item.target}（${item.count}件）`,
            )}
          />
          <ReportGroup
            title="自動置換しない候補"
            items={converted.report.unresolved_bunka_replacements.map(
              (item) => `${item.source} → ${item.target}（${item.count}件）`,
            )}
          />
        </div>
      </section>
    {/if}

    <section class="report-card mcp-card" aria-labelledby="mcp-title">
      <div class="report-heading">
        <div>
          <p class="eyebrow">外部 clientとの連攜</p>
          <h2 id="mcp-title">MCP clientへの登錄</h2>
        </div>
      </div>
      <p class="mcp-help">clientのMCP設定でserverを追加して接續方式にStreamable HTTPを選び次のURLを登錄してください。</p>
      <code class="mcp-endpoint">https://segzify.c4se.jp/mcp</code>
      <p class="mcp-details">
        表示名は「segzify」。認證・認可は不要です。登錄後は <code>convert_japanese_orthography</code> toolに文章を渡して變換できます。
      </p>
    </section>

  </main>
</div>
