<script lang="ts">
  import type { ShortcutSettings } from "@shared/contract";
  import { t } from "@/lib/i18n/index.svelte";
  import { patchSettings, settingsState } from "@/lib/stores/settings.svelte";

  type Action = keyof ShortcutSettings;

  const DEFAULTS: ShortcutSettings = {
    playPause: "MediaPlayPause",
    next: "MediaTrackNext",
    previous: "MediaTrackPrevious",
    toggleLyrics: "Control+Alt+L",
  };

  const rows: {
    action: Action;
    key: "shortcutPlayPause" | "shortcutNext" | "shortcutPrevious" | "shortcutLyrics";
  }[] = [
    { action: "playPause", key: "shortcutPlayPause" },
    { action: "next", key: "shortcutNext" },
    { action: "previous", key: "shortcutPrevious" },
    { action: "toggleLyrics", key: "shortcutLyrics" },
  ];

  const LONE_KEYS = /^(F\d{1,2}|Media\w+|AudioVolume\w+)$/;
  const MODIFIER_CODES = /^(Control|Alt|Shift|Meta|OS)(Left|Right)?$/;

  let listening = $state<Action | null>(null);
  let warning = $state("");

  const current = $derived(settingsState.current?.shortcuts ?? DEFAULTS);

  function save(action: Action, value: string): void {
    const settings = settingsState.current;
    if (!settings) return;
    settings.shortcuts ??= { ...DEFAULTS };
    patchSettings("shortcuts", { [action]: value });
  }

  function accelerator(event: KeyboardEvent): string | null {
    if (MODIFIER_CODES.test(event.code)) return null;
    const parts: string[] = [];
    if (event.ctrlKey) parts.push("Control");
    if (event.altKey) parts.push("Alt");
    if (event.shiftKey) parts.push("Shift");
    if (event.metaKey) parts.push("Super");
    if (!parts.length && !LONE_KEYS.test(event.code)) return "";
    return [...parts, event.code].join("+");
  }

  function capture(event: KeyboardEvent, action: Action): void {
    if (listening !== action) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.code === "Escape" && !event.ctrlKey && !event.altKey && !event.shiftKey) {
      listening = null;
      warning = "";
      return;
    }
    const combo = accelerator(event);
    if (combo === null) return;
    if (combo === "") {
      warning = t("shortcutNeedsModifier");
      return;
    }
    const taken = rows.find((row) => row.action !== action && current[row.action] === combo);
    if (taken) {
      warning = t("shortcutTaken", { action: t(taken.key) });
      return;
    }
    save(action, combo);
    listening = null;
    warning = "";
  }

  function pretty(combo: string): string {
    return combo
      .split("+")
      .map((part) =>
        part
          .replace(/^Key(\w)$/, "$1")
          .replace(/^Digit(\d)$/, "$1")
          .replace(/^MediaPlayPause$/, t("keyPlayPause"))
          .replace(/^MediaTrackNext$/, t("keyNext"))
          .replace(/^MediaTrackPrevious$/, t("keyPrevious"))
          .replace(/^Control$/, "Ctrl")
          .replace(/^Super$/, "Win"),
      )
      .join(" + ");
  }

  function reset(): void {
    for (const row of rows) save(row.action, DEFAULTS[row.action]);
    listening = null;
    warning = "";
  }
</script>

<h3 class="set-head">{t("shortcuts")}</h3>
<div class="set-block">
  <p class="set-note">{t("shortcutsHint")}</p>
  {#each rows as row (row.action)}
    <div class="row">
      <span class="name">{t(row.key)}</span>
      <button
        type="button"
        class="combo"
        class:listening={listening === row.action}
        onclick={() => {
          listening = row.action;
          warning = "";
        }}
        onkeydown={(event) => capture(event, row.action)}
        onblur={() => {
          if (listening === row.action) listening = null;
        }}
      >
        {listening === row.action ? t("shortcutPress") : pretty(current[row.action])}
      </button>
    </div>
  {/each}
  {#if warning}
    <p class="set-note bad">{warning}</p>
  {/if}
  <button type="button" class="set-button" onclick={reset}>{t("shortcutsReset")}</button>
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .name {
    font-size: 13.5px;
  }

  .combo {
    min-width: 150px;
    padding: 7px 12px;
    border: 0;
    border-bottom: 2px solid rgba(232, 228, 242, 0.24);
    border-radius: 5px;
    background: rgba(232, 228, 242, 0.08);
    color: inherit;
    font: inherit;
    font-size: 12px;
    font-variant-numeric: tabular-nums;
    cursor: pointer;
    transition:
      background 220ms var(--ease-out),
      border-color 220ms var(--ease-out);
  }

  .combo:hover {
    background: rgba(255, 255, 255, 0.12);
  }

  .combo.listening {
    border-color: var(--moon-lit);
  }
</style>
