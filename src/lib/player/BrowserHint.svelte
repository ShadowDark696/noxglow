<script lang="ts">
  import { onMount } from "svelte";
  import Glass from "@/lib/glass/Glass.svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { listen } from "@/lib/ipc/client";
  import { recording } from "@/lib/lyrics/recorder.svelte";
  import ExtensionNotice from "@/lib/settings/ExtensionNotice.svelte";

  const OFF_KEY = "noxglow.browserHintOff";

  let browser = $state<string | null>(null);

  function never(): void {
    localStorage.setItem(OFF_KEY, "1");
    browser = null;
  }

  onMount(() => {
    const stopping = listen("browser-hint", (payload) => {
      if (localStorage.getItem(OFF_KEY)) return;
      browser = payload;
    });
    return () => {
      stopping.then((stop) => stop());
    };
  });
</script>

{#if browser && !recording.isActive}
  <div class="hint" role="dialog" aria-label={t("browserHintTitle", { name: browser })}>
    <Glass radius={22}>
      <div class="body">
        <div class="head">
          <p class="title">{t("browserHintTitle", { name: browser })}</p>
          <button type="button" class="close" aria-label={t("close")} onclick={() => (browser = null)}>
            ×
          </button>
        </div>
        <p class="detail">{t("browserHintDetail")}</p>
        <ExtensionNotice />
        <button type="button" class="never" onclick={never}>{t("browserHintNever")}</button>
      </div>
    </Glass>
  </div>
{/if}

<style>
  .hint {
    position: absolute;
    top: calc(28 * var(--u, 1px));
    left: 50%;
    z-index: 39;
    width: min(460px, 92vw);
    max-height: 80vh;
    overflow-y: auto;
    transform: translateX(-50%);
    animation: drop 420ms cubic-bezier(0.34, 1.32, 0.5, 1);
  }

  .body {
    display: grid;
    gap: 10px;
    padding: 18px 20px;
    color: #fff;
  }

  .head {
    display: flex;
    align-items: start;
    justify-content: space-between;
    gap: 12px;
  }

  .title {
    margin: 0;
    font-size: 16px;
    font-weight: 700;
  }

  .detail {
    margin: 0;
    font-size: 13px;
    opacity: 0.75;
  }

  .close {
    flex: none;
    width: 28px;
    height: 28px;
    border: 0;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.12);
    color: inherit;
    font: inherit;
    font-size: 16px;
    line-height: 1;
    cursor: pointer;
  }

  .never {
    justify-self: start;
    padding: 4px 0;
    border: 0;
    background: transparent;
    color: rgba(255, 255, 255, 0.55);
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }

  .never:hover {
    color: #fff;
  }

  .close:hover {
    background: rgba(255, 255, 255, 0.24);
  }

  @keyframes drop {
    from {
      opacity: 0;
      transform: translate(-50%, -16px) scale(0.96);
    }
  }
</style>
