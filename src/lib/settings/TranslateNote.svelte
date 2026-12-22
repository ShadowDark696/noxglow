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
  <div class="set-block">
    <label class="set-field">
      <span>{t("translateEndpoint")}</span>
      <input
        type="url"
        value={endpoint}
        placeholder="https://libretranslate.example/translate"
        onchange={(event) => saveEndpoint(event.currentTarget.value)}
      />
    </label>
    <form onsubmit={(event) => (event.preventDefault(), saveKey())}>
      <label class="set-field">
        <span>{t("translateKey")}</span>
        <input type="password" bind:value={key} autocomplete="off" placeholder={t("translateKeyHint")} />
      </label>
      <button type="submit" class="set-button" disabled={!key.trim()}>{t("save")}</button>
    </form>
    {#if saved}
      <p class="set-note good">{t("translateKeySaved")}</p>
    {/if}
    {#if !ready}
      <p class="set-note bad">{t("translateNeedsService")}</p>
    {:else}
      <p class="set-note good">{t("translateReady")}</p>
    {/if}
  </div>
{/if}

<style>
  form {
    display: flex;
    gap: 8px;
    align-items: end;
  }
</style>
