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
  const linkHint = $derived(
    link.state === "starting" && link.message === "waiting"
      ? t("partyWaiting")
      : link.state === "online" && link.message === "unverified"
        ? t("partyUnverified")
        : "",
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

<div class="block">
  <div class="head">
    <span class="caption">{t("party")}</span>
    <span class="state" class:on={link.state === "online"}>{stateLabel}</span>
  </div>
  <p class="hint">{t("partyHint")}</p>
  <Segmented
    options={modes}
    value={mode}
    label={t("party")}
    onchange={(value) => save({ mode: value as GuestMode })}
  />
  <p class="hint">{modeHint}</p>
  <div class="limit">
    <span>{t("partyLimit")}</span>
    <div class="stepper">
      <button type="button" aria-label="-" disabled={limit <= MIN_LIMIT} onclick={() => step(-1)}>−</button>
      <b>{limit}</b>
      <button type="button" aria-label="+" disabled={limit >= MAX_LIMIT} onclick={() => step(1)}>+</button>
    </div>
  </div>
  {#if link.url}
    <div class="link">
      <span class="dot" aria-hidden="true"></span>
      <span class="url" title={link.url}>{link.url}</span>
      <button type="button" class="copy" class:done={copied} onclick={copy}>
        {copied ? t("linkCopied") : t("copyLink")}
      </button>
    </div>
  {/if}
  {#if linkHint}
    <p class="hint" role="status">{linkHint}</p>
  {/if}
  <button type="button" class="primary" class:stop={isOpen} onclick={toggle}>
    {link.state === "online"
      ? t("partyStop")
      : link.state === "starting"
        ? t("partyCancel")
        : t("partyStart")}
  </button>
  {#if link.state === "failed" && link.message}
    <p class="error">{link.message}</p>
  {/if}
  <p class="warning">{t("partyWarning")}</p>
</div>

<style>
  .block {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 10px;
    margin-top: 12px;
    padding: 14px 16px;
    border-radius: 18px;
    background: rgba(255, 255, 255, 0.05);
  }

  .head,
  .limit,
  .link {
    display: flex;
    gap: 10px;
    align-items: center;
    justify-content: space-between;
  }

  .caption {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.5);
  }

  .state {
    padding: 2px 9px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.1);
    font-size: 11px;
    font-weight: 600;
  }

  .state.on {
    background: oklch(from var(--np-accent) 0.7 max(c, 0.14) h / 0.5);
    color: #fff;
  }

  .hint,
  .warning,
  .error {
    margin: 0;
    font-size: 12px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.62);
  }

  .warning {
    font-size: 11px;
    color: rgba(255, 255, 255, 0.48);
  }

  .error {
    color: #ff8a94;
  }

  .limit {
    font-size: 12.5px;
    color: rgba(255, 255, 255, 0.78);
  }

  .stepper {
    display: flex;
    gap: 10px;
    align-items: center;
  }

  .stepper b {
    min-width: 18px;
    text-align: center;
  }

  button {
    border: 0;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  .stepper button {
    width: 28px;
    height: 28px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.1);
  }

  button:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .primary {
    justify-self: start;
    height: 36px;
    padding: 0 22px;
    border-radius: 999px;
    background: #fff;
    color: #111116;
    font-size: 13px;
    font-weight: 700;
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.25);
    transition:
      transform 360ms cubic-bezier(0.34, 1.6, 0.5, 1),
      background 220ms var(--ease-out),
      color 220ms var(--ease-out);
  }

  .primary:not(:disabled):hover {
    transform: translateY(-1px) scale(1.03);
  }

  .primary:not(:disabled):active {
    transform: scale(0.96);
  }

  .primary.stop {
    background: rgba(255, 255, 255, 0.08);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.14);
    color: rgba(255, 255, 255, 0.82);
  }

  .primary.stop:hover {
    background: rgba(255, 90, 100, 0.16);
    box-shadow: inset 0 0 0 1px rgba(255, 120, 130, 0.4);
    color: #ffb3b9;
  }

  .link {
    min-width: 0;
    padding: 6px 6px 6px 14px;
    border-radius: 999px;
    background: rgba(0, 0, 0, 0.28);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.08);
  }

  .dot {
    flex: none;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: oklch(from var(--np-accent) 0.82 max(c, 0.16) h);
    box-shadow: 0 0 10px oklch(from var(--np-accent) 0.82 max(c, 0.16) h);
    animation: pulse 1.8s ease-in-out infinite;
  }

  @keyframes pulse {
    50% {
      opacity: 0.35;
    }
  }

  .url {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-size: 12px;
    color: rgba(255, 255, 255, 0.82);
    white-space: nowrap;
    text-overflow: ellipsis;
    user-select: all;
  }

  .copy {
    flex: none;
    height: 28px;
    padding: 0 14px;
    border-radius: 999px;
    background: #fff;
    color: #111116;
    font-size: 12px;
    font-weight: 700;
    transition: transform 360ms cubic-bezier(0.34, 1.6, 0.5, 1);
  }

  .copy:active {
    transform: scale(0.92);
  }

  .copy.done {
    background: oklch(from var(--np-accent) 0.82 max(c, 0.14) h);
  }
</style>
