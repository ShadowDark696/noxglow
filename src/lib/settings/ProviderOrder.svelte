<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { LYRIC_PROVIDERS, providerName } from "@/lib/lyrics/providers";
  import { patchSettings, settingsState } from "@/lib/stores/settings.svelte";
  import Icon from "@/lib/ui/Icon.svelte";
  import Switch from "@/lib/ui/Switch.svelte";

  const active = $derived(settingsState.current?.lyrics.providers ?? [...LYRIC_PROVIDERS]);
  const rows = $derived([
    ...active.filter((id) => LYRIC_PROVIDERS.includes(id as (typeof LYRIC_PROVIDERS)[number])),
    ...LYRIC_PROVIDERS.filter((id) => !active.includes(id)),
  ]);

  function save(next: string[]): void {
    patchSettings("lyrics", { providers: next });
  }

  function move(id: string, step: number): void {
    const next = active.filter((item) => item !== id);
    const from = active.indexOf(id);
    const to = from + step;
    if (from < 0 || to < 0 || to >= active.length) return;
    next.splice(to, 0, id);
    save(next);
  }

  function toggle(id: string, on: boolean): void {
    if (on) save([...active, id]);
    else if (active.length > 1) save(active.filter((item) => item !== id));
  }
</script>

<h3 class="set-head">{t("lyricProviders")}</h3>
<div class="set-block">
  <p class="set-note">{t("lyricProvidersHint")}</p>
  <ol>
    {#each rows as id (id)}
      {@const on = active.includes(id)}
      {@const place = active.indexOf(id)}
      <li class:off={!on}>
        <span class="place">{on ? place + 1 : ""}</span>
        <span class="name">{providerName(id)}</span>
        <button
          type="button"
          class="up"
          aria-label={t("lyricProviderUp")}
          disabled={!on || place === 0}
          onclick={() => move(id, -1)}
        >
          <Icon name="chevron" size={13} />
        </button>
        <button
          type="button"
          aria-label={t("lyricProviderDown")}
          disabled={!on || place === active.length - 1}
          onclick={() => move(id, 1)}
        >
          <Icon name="chevron" size={13} />
        </button>
        <Switch checked={on} label={providerName(id)} onchange={(value) => toggle(id, value)} />
      </li>
    {/each}
  </ol>
</div>

<style>
  ol {
    display: grid;
    gap: 4px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    gap: 8px;
    align-items: center;
    padding: 4px 0;
    font-size: 14px;
    font-weight: 500;
    transition: opacity 160ms ease;
  }

  li.off {
    opacity: 0.5;
  }

  .place {
    width: 20px;
    color: var(--moon-lit);
    font-family: var(--serif);
    font-size: 16px;
  }

  .name {
    flex: 1;
  }

  button {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--ink-soft);
    cursor: pointer;
  }

  button :global(svg) {
    transform: rotate(90deg);
  }

  .up :global(svg) {
    transform: rotate(-90deg);
  }

  button:hover:not(:disabled) {
    color: #fff;
  }

  button:disabled {
    opacity: 0.3;
    cursor: default;
  }
</style>
