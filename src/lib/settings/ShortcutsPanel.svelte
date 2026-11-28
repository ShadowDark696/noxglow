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
          .replace(/^MediaPlayPause$/, "Play/Pause")
          .replace(/^MediaTrackNext$/, "Next track")
          .replace(/^MediaTrackPrevious$/, "Previous track")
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

<div class="block">
  <span class="caption">{t("shortcuts")}</span>
  <p class="hint">{t("shortcutsHint")}</p>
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
    <p class="warning">{warning}</p>
  {/if}
  <div class="controls">
    <button type="button" class="action" onclick={reset}>{t("shortcutsReset")}</button>
  </div>
</div>

<style>
  .block {
    display: grid;
    gap: 8px;
    padding: 14px 16px;
    border-radius: 18px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.07), rgba(255, 255, 255, 0.035));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.08),
      inset 0 0 0 1px rgba(255, 255, 255, 0.05);
  }

  .caption {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.5);
  }

  .hint,
  .warning {
    margin: 0;
    font-size: 12px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.62);
  }

  .warning {
    color: #ffb4a8;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .name {
    font-size: 13px;
  }

  .combo {
    min-width: 150px;
    padding: 7px 12px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.06);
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
    border-color: rgba(255, 255, 255, 0.55);
    background: rgba(255, 255, 255, 0.16);
  }

  .controls {
    display: flex;
    gap: 8px;
  }

  .action {
    padding: 8px 14px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.06);
    color: inherit;
    font: inherit;
    font-size: 13px;
    cursor: pointer;
    transition: background 220ms var(--ease-out);
  }

  .action:hover {
    background: rgba(255, 255, 255, 0.14);
  }
</style>
