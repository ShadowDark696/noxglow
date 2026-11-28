<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { lyricsTranslateReady } from "@/lib/ipc/client";
  import { patchSettings, settingsState } from "@/lib/stores/settings.svelte";

  let ready = $state(true);
  let key = $state("");
  let saved = $state(false);

  const chosen = $derived(settingsState.current?.lyrics.translate ?? null);
  const endpoint = $derived(settingsState.current?.translation?.endpoint ?? "");

  async function refresh(): Promise<void> {
    ready = await lyricsTranslateReady().catch(() => false);
  }

  function ensureGroup(): void {
    const current = settingsState.current;
    if (current && !current.translation) current.translation = { endpoint: "", apiKey: "" };
  }

  function saveEndpoint(value: string): void {
    ensureGroup();
    patchSettings("translation", { endpoint: value.trim() });
    setTimeout(refresh, 300);
  }

  function saveKey(): void {
    if (!key.trim()) return;
    ensureGroup();
    patchSettings("translation", { apiKey: key.trim() });
    const group = settingsState.current?.translation;
    if (group) group.apiKey = "";
    key = "";
    saved = true;
    setTimeout(refresh, 300);
  }

  onMount(refresh);
</script>

{#if chosen}
  <div class="service">
    <label>
      <span>{t("translateEndpoint")}</span>
      <input
        type="url"
        value={endpoint}
        placeholder="https://libretranslate.example/translate"
        onchange={(event) => saveEndpoint(event.currentTarget.value)}
      />
    </label>
    <form onsubmit={(event) => (event.preventDefault(), saveKey())}>
      <label>
        <span>{t("translateKey")}</span>
        <input type="password" bind:value={key} autocomplete="off" placeholder={t("translateKeyHint")} />
      </label>
      <button type="submit" disabled={!key.trim()}>{t("save")}</button>
    </form>
    {#if saved}
      <p class="ok">{t("translateKeySaved")}</p>
    {/if}
    {#if !ready}
      <p class="note">{t("translateNeedsService")}</p>
    {:else}
      <p class="ok">{t("translateReady")}</p>
    {/if}
  </div>
{/if}

<style>
  .service {
    display: grid;
    gap: 8px;
    margin: 4px 0 0;
  }

  label {
    display: grid;
    flex: 1;
    gap: 4px;
    font-size: 12px;
    color: rgba(255, 255, 255, 0.7);
  }

  form {
    display: flex;
    gap: 8px;
    align-items: end;
  }

  input {
    padding: 8px 12px;
    border: 0;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.08);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.12);
    color: #fff;
    font: inherit;
    font-size: 13px;
  }

  button {
    padding: 8px 14px;
    border: 0;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.14);
    color: inherit;
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }

  button:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .note,
  .ok {
    margin: 0;
    padding: 10px 14px;
    border-radius: 14px;
    font-size: 12px;
    line-height: 1.5;
  }

  .note {
    background: rgba(255, 200, 120, 0.1);
    box-shadow: inset 0 0 0 1px rgba(255, 200, 120, 0.18);
    color: rgba(255, 232, 200, 0.85);
  }

  .ok {
    background: rgba(120, 255, 180, 0.08);
    box-shadow: inset 0 0 0 1px rgba(120, 255, 180, 0.16);
    color: rgba(210, 255, 225, 0.85);
  }
</style>
