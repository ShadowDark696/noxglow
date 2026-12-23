<script lang="ts">
  import Glass from "@/lib/glass/Glass.svelte";
  import { t, type Key } from "@/lib/i18n/index.svelte";

  const STORE_KEY = "noxglow.welcomed";
  const STEPS: { title: Key; body: Key }[] = [
    { title: "welcomeTitle", body: "welcomeBody" },
    { title: "welcomePlayTitle", body: "welcomePlayBody" },
    { title: "welcomeOwnTitle", body: "welcomeOwnBody" },
    { title: "welcomeTrayTitle", body: "welcomeTrayBody" },
  ];

  let step = $state(0);
  let isOpen = $state(localStorage.getItem(STORE_KEY) !== "1" || location.search.includes("welcome"));

  const isLast = $derived(step === STEPS.length - 1);
  const current = $derived(STEPS[step]!);

  function finish() {
    localStorage.setItem(STORE_KEY, "1");
    isOpen = false;
  }

  function advance() {
    if (isLast) finish();
    else step += 1;
  }
</script>

{#if isOpen}
  <div class="veil" role="dialog" aria-modal="true" aria-label={t(current.title)}>
    <div class="card">
      <Glass radius={30}>
        <div class="body">
          {#key step}
            <h2>{t(current.title)}</h2>
            <p>{t(current.body)}</p>
          {/key}
          <div class="dots">
            {#each STEPS as item, index (item.title)}
              <span class:on={index === step} data-step={item.title}></span>
            {/each}
          </div>
          <div class="actions">
            <button type="button" class="quiet" onclick={finish}>{t("welcomeSkip")}</button>
            <button type="button" class="primary" onclick={advance}>
              {isLast ? t("welcomeDone") : t("welcomeNext")}
            </button>
          </div>
        </div>
      </Glass>
    </div>
  </div>
{/if}

<style>
  .veil {
    position: fixed;
    inset: 0;
    z-index: 60;
    display: grid;
    place-items: center;
    background: rgba(0, 0, 0, 0.5);
    animation: fade 400ms ease;
  }

  .card {
    width: min(460px, 90vw);
    animation: rise 520ms cubic-bezier(0.34, 1.32, 0.5, 1);
  }

  .body {
    position: relative;
    display: grid;
    gap: 14px;
    padding: 30px 30px 22px;
    color: #fff;
    text-align: center;
  }

  .body::before {
    content: "";
    position: absolute;
    inset: 16px;
    border-radius: 24px;
    background: rgba(9, 9, 14, 0.78);
    filter: blur(12px);
  }

  .body > :global(*) {
    position: relative;
  }

  h2 {
    margin: 0;
    font-size: 26px;
    font-weight: 800;
    letter-spacing: -0.01em;
    animation: fade 360ms ease;
  }

  p {
    margin: 0;
    font-size: 15px;
    line-height: 1.45;
    opacity: 0.8;
    animation: fade 360ms ease;
  }

  .dots {
    display: flex;
    justify-content: center;
    gap: 6px;
  }

  .dots span {
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.3);
    transition: width 260ms ease;
  }

  .dots span.on {
    width: 18px;
    background: #fff;
  }

  .actions {
    display: flex;
    justify-content: space-between;
  }

  button {
    padding: 9px 18px;
    border: 0;
    border-radius: 999px;
    background: transparent;
    color: inherit;
    font: inherit;
    font-size: 14px;
    font-weight: 700;
    cursor: pointer;
  }

  .primary {
    background: #fff;
    color: #111;
  }

  .quiet {
    opacity: 0.65;
  }

  @keyframes fade {
    from {
      opacity: 0;
    }
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(20px) scale(0.96);
    }
  }
</style>
