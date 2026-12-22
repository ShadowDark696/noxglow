<script lang="ts">
  import type { GuestLink, GuestMode } from "@shared/contract";
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { guestLinkStart, guestLinkStatus, guestLinkStop, listen } from "@/lib/ipc/client";
  import { patchSettings, settingsState } from "@/lib/stores/settings.svelte";
  import Segmented from "@/lib/ui/Segmented.svelte";

  const OFF: GuestLink = { state: "off", url: null, message: null };
  const MIN_LIMIT = 1;
  const MAX_LIMIT = 20;

  let link = $state<GuestLink>(OFF);
  let copied = $state(false);

  const mode = $derived<GuestMode>(settingsState.current?.guests?.mode ?? "queue");
  const limit = $derived(settingsState.current?.guests?.perGuestLimit ?? 5);
  const modes = $derived([
    { value: "queue", label: t("partyModeQueue") },
    { value: "approve", label: t("partyModeApprove") },
    { value: "control", label: t("partyModeControl") },
  ]);
  const modeHint = $derived(
    mode === "approve"
      ? t("partyHintApprove")
      : mode === "control"
        ? t("partyHintControl")
        : t("partyHintQueue"),
  );
  const stateLabel = $derived(
    link.state === "online"
      ? t("partyOnline")
      : link.state === "starting"
        ? t("partyStarting")
        : link.state === "failed"
          ? t("partyFailed")
          : t("partyOff"),
  );
  const isOpen = $derived(link.state === "online" || link.state === "starting");

  onMount(() => {
    guestLinkStatus()
      .then((value) => (link = value))
      .catch(() => undefined);
    const stopping = listen("guest-link", (value) => (link = value));
    return () => {
      stopping.then((stop) => stop());
    };
  });

  function messageOf(error: unknown): string {
    if (error && typeof error === "object" && "message" in error) return String(error.message);
    return String(error);
  }

  async function toggle(): Promise<void> {
    if (isOpen) {
      link = await guestLinkStop().catch(() => OFF);
      return;
    }
    link = { state: "starting", url: null, message: null };
    link = await guestLinkStart().catch((error: unknown): GuestLink => ({
      state: "failed",
      url: null,
      message: messageOf(error),
    }));
  }

  async function copy(): Promise<void> {
    if (!link.url) return;
    await navigator.clipboard.writeText(link.url).catch(() => undefined);
    copied = true;
    setTimeout(() => (copied = false), 1600);
  }

  function save(next: { mode?: GuestMode; perGuestLimit?: number }): void {
    patchSettings("guests", { mode, perGuestLimit: limit, ...next });
  }

  function step(by: number): void {
    save({ perGuestLimit: Math.min(MAX_LIMIT, Math.max(MIN_LIMIT, limit + by)) });
  }
</script>

<div class="set-line apart top">
  <h3 class="set-head">{t("party")}</h3>
  <span class="set-state" class:on={link.state === "online"}>{stateLabel}</span>
</div>
<div class="set-block">
  <p class="set-note">{t("partyHint")}</p>
  <Segmented
    options={modes}
    value={mode}
    label={t("party")}
    onchange={(value) => save({ mode: value as GuestMode })}
  />
  <p class="set-note">{modeHint}</p>
  <div class="set-line apart limit">
    <span>{t("partyLimit")}</span>
    <div class="stepper">
      <button type="button" aria-label="-" disabled={limit <= MIN_LIMIT} onclick={() => step(-1)}>−</button>
      <b>{limit}</b>
      <button type="button" aria-label="+" disabled={limit >= MAX_LIMIT} onclick={() => step(1)}>+</button>
    </div>
  </div>
  {#if link.url}
    <div class="link">
      <span class="url" title={link.url}>{link.url}</span>
      <button type="button" class="set-button strong" onclick={copy}>
        {copied ? t("linkCopied") : t("copyLink")}
      </button>
    </div>
  {/if}
  <button
    type="button"
    class="set-button"
    class:strong={!isOpen}
    disabled={link.state === "starting"}
    onclick={toggle}
  >
    {link.state === "online"
      ? t("partyStop")
      : link.state === "starting"
        ? t("partyStarting")
        : t("partyStart")}
  </button>
  {#if link.state === "failed" && link.message}
    <p class="set-note bad">{link.message}</p>
  {/if}
  <p class="set-note">{t("partyWarning")}</p>
</div>

<style>
  .top {
    margin-top: 30px;
  }

  .top h3 {
    margin: 0;
  }

  .limit {
    font-size: 14px;
    font-weight: 500;
  }

  .stepper {
    display: flex;
    gap: 6px;
    align-items: center;
  }

  .stepper b {
    min-width: 24px;
    font-variant-numeric: tabular-nums;
    font-weight: 500;
    text-align: center;
  }

  .stepper button {
    width: 30px;
    height: 30px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--ink-soft);
    font: inherit;
    font-size: 19px;
    cursor: pointer;
  }

  .stepper button:hover:not(:disabled) {
    color: #fff;
  }

  .stepper button:disabled {
    opacity: 0.35;
    cursor: default;
  }

  .link {
    display: flex;
    gap: 14px;
    align-items: center;
    min-width: 0;
  }

  .url {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    color: var(--moon-lit);
    font-size: 13px;
    text-overflow: ellipsis;
    white-space: nowrap;
    user-select: all;
  }
</style>
