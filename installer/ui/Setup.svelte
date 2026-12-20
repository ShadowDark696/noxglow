<script lang="ts">
  import { onMount } from "svelte";
  import Glass from "@/lib/glass/Glass.svelte";
  import { info, listen, send, type Stage } from "./bridge";
  import Crescent from "./Crescent.svelte";
  import EdgeLight from "./EdgeLight.svelte";
  import MoonToggle from "./MoonToggle.svelte";
  import { slideIn, slideOut } from "./motion";
  import Nebula from "./Nebula.svelte";
  import Orb from "./Orb.svelte";
  import { roman } from "./phase";
  import { en, es } from "./text";

  type Phase = "welcome" | "installing" | "done" | "failed";

  const WIDTH = 820;
  const HEIGHT = 540;
  const stages: Stage[] = ["prepare", "copy", "shortcuts", "finish"];
  const megabytes = Math.max(1, Math.round(info.bytes / 1_000_000));

  let lang = $state<"es" | "en">("es");
  let text = $derived(lang === "es" ? es : en);
  let phase = $state<Phase>("welcome");
  let progress = $state(0);
  let stage = $state<Stage>("prepare");
  let reason = $state("");
  let shortcut = $state(true);
  let openAfter = $state(true);
  let countdown = $state(0);
  let pointerX = $state(0);
  let pointerY = $state(0);
  let fit = $state(1);
  let timer: ReturnType<typeof setInterval> | undefined;
  let closeTimer: ReturnType<typeof setTimeout> | undefined;

  let lunation = $derived(phase === "installing" ? 1 + progress * 5 : phase === "done" ? 6 : 1);
  let energy = $derived(phase === "installing" ? 0.5 + progress * 0.5 : phase === "done" ? 1 : 0);
  let edge = $derived<"idle" | "working" | "done">(
    phase === "installing" ? "working" : phase === "done" ? "done" : "idle",
  );
  let current = $derived(stages.indexOf(stage));
  let orbMode = $derived<"idle" | "progress" | "count" | "done">(
    phase === "installing" ? "progress" : countdown > 0 ? "count" : phase === "done" ? "done" : "idle",
  );

  onMount(() => {
    const root = document.documentElement;
    const measure = () => (fit = Math.min(root.clientWidth / WIDTH, root.clientHeight / HEIGHT));
    const observer = new ResizeObserver(measure);
    observer.observe(root);
    measure();
    if (info.auto) install();
    return () => {
      observer.disconnect();
      clearInterval(timer);
      clearTimeout(closeTimer);
    };
  });

  function stopCountdown(): void {
    clearInterval(timer);
    countdown = 0;
  }

  function startCountdown(): void {
    countdown = 3;
    timer = setInterval(() => {
      countdown -= 1;
      if (countdown > 0) return;
      stopCountdown();
      send("launch");
    }, 1000);
  }

  listen((message) => {
    if (message.kind === "progress") {
      progress = message.value;
      stage = message.stage;
      return;
    }
    if (message.kind === "done") {
      progress = 1;
      phase = "done";
      if (info.auto) {
        closeTimer = setTimeout(() => send("close"), 1400);
      } else if (openAfter) {
        startCountdown();
      }
      return;
    }
    reason = message.reason;
    phase = "failed";
  });

  function install(): void {
    progress = 0;
    stage = "prepare";
    phase = "installing";
    send(shortcut ? "install" : "install-no-shortcut");
  }

  function press(): void {
    if (phase === "welcome" || phase === "failed") install();
    else if (phase === "done") send("launch");
  }

  function drag(event: MouseEvent): void {
    if (event.button !== 0) return;
    if ((event.target as HTMLElement).closest("button, label")) return;
    send("drag");
  }

  function track(event: PointerEvent): void {
    const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
    pointerX = ((event.clientX - box.left) / box.width) * 2 - 1;
    pointerY = ((event.clientY - box.top) / box.height) * 2 - 1;
  }

  function rest(): void {
    pointerX = 0;
    pointerY = 0;
  }
</script>

<div class="stage" style="width:{WIDTH}px;height:{HEIGHT}px;--fit:{fit}">
  <div class="card" onpointermove={track} onpointerleave={rest} onmousedown={drag} role="presentation">
    <Nebula {pointerX} {pointerY} {energy} />
    <Crescent {pointerX} {pointerY} {energy} {lunation} bloom={phase === "done"} />
    <span class="grain" aria-hidden="true"></span>

    <header>
      <div class="top">
        <span class="mark">N°&nbsp;{info.version}</span>
        <div class="lang" role="group" aria-label={text.language}>
          <button class:on={lang === "es"} aria-pressed={lang === "es"} onclick={() => (lang = "es")}>
            ES
          </button>
          <button class:on={lang === "en"} aria-pressed={lang === "en"} onclick={() => (lang = "en")}>
            EN
          </button>
        </div>
      </div>
      <div class="controls">
        <Glass radius={13} variant="tiny">
          <button class="control" aria-label={text.minimize} onclick={() => send("minimize")}>
            <svg viewBox="0 0 12 12"><path d="M2.5 6h7" /></svg>
          </button>
        </Glass>
        <Glass radius={13} variant="tiny">
          <button
            class="control"
            aria-label={text.close}
            disabled={phase === "installing"}
            onclick={() => send("close")}
          >
            <svg viewBox="0 0 12 12"><path d="M3.5 3.5l5 5M8.5 3.5l-5 5" /></svg>
          </button>
        </Glass>
      </div>
    </header>

    <section class="column">
      <p class="eyebrow">
        {#if phase === "failed"}
          <span class="warn">{text.failedEyebrow}</span>
        {:else if phase === "installing"}
          {text.installing}
        {:else}
          {text.eyebrow} <i></i> {text.versionLabel} {info.version}
        {/if}
      </p>
      <h1 class="wordmark">Noxglow</h1>

      <div class="swap">
        {#key phase}
          <div class="phase" in:slideIn out:slideOut>
            {#if phase === "welcome"}
              <p class="lede">{text.tagline}</p>
              <div class="options">
                <MoonToggle bind:checked={shortcut} label={text.shortcut} />
                <MoonToggle bind:checked={openAfter} label={text.openAfter} />
              </div>
            {:else if phase === "installing"}
              <div class="meter">
                <span class="percent">{Math.round(progress * 100)}</span><span class="unit">%</span>
              </div>
              <ol class="log">
                {#each stages as item, index (item)}
                  <li class:past={index < current} class:now={index === current}>
                    <span class="numeral">{roman(index)}</span>
                    <span>{text[item]}</span>
                  </li>
                {/each}
              </ol>
            {:else if phase === "done"}
              <p class="headline">{text.doneTitle}</p>
              <p class="lede small">{text.doneBody}</p>
            {:else}
              <p class="headline">{text.failedTitle}</p>
              <p class="reason">{reason}</p>
            {/if}
          </div>
        {/key}
      </div>

      <div class="action">
        <Orb
          mode={orbMode}
          label={orbMode === "count"
            ? String(countdown)
            : phase === "done"
              ? text.open
              : phase === "failed"
                ? text.retry
                : info.installed
                  ? text.update
                  : text.install}
          ring={orbMode === "count" ? text.ringOpening : text.ring}
          lit={phase === "done" ? 1 : progress}
          onpress={press}
        />
        <div class="aside">
          {#if phase === "welcome" || phase === "failed"}
            <span class="meta">{megabytes} {text.size}</span>
            <span class="meta path" title={info.path}>{info.path}</span>
            <button class="link" onclick={() => send("classic")}>{text.classic}</button>
          {:else if phase === "done"}
            {#if countdown > 0}
              <button class="link" onclick={stopCountdown}>{text.cancel}</button>
            {:else}
              <button class="link" onclick={() => send("launch")}>{text.open} Noxglow</button>
              <button class="link quiet" onclick={() => send("close")}>{text.close}</button>
            {/if}
          {/if}
        </div>
      </div>
    </section>

    <EdgeLight mode={edge} />
  </div>
</div>

<style>
  :global(html),
  :global(body) {
    margin: 0;
    height: 100%;
    background: transparent;
    overflow: hidden;
    color: #eef1ff;
    -webkit-font-smoothing: antialiased;
    user-select: none;
    --np-light: #fff;
  }

  .stage {
    position: absolute;
    left: 50%;
    top: 50%;
    margin: -270px 0 0 -410px;
    transform: scale(var(--fit));
  }

  .card {
    position: absolute;
    inset: 14px;
    border-radius: 30px;
    overflow: hidden;
    isolation: isolate;
    background: #060a1e;
    box-shadow:
      0 22px 50px rgba(0, 0, 0, 0.6),
      inset 0 0 0 1px rgba(170, 190, 255, 0.1);
    animation: open 0.8s cubic-bezier(0.2, 0.9, 0.3, 1) backwards;
  }

  .grain {
    position: absolute;
    inset: 0;
    z-index: 1;
    pointer-events: none;
    opacity: 0.09;
    mix-blend-mode: overlay;
    background-image: url("data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' width='160' height='160'><filter id='g'><feTurbulence type='fractalNoise' baseFrequency='0.85' numOctaves='3' stitchTiles='stitch'/></filter><rect width='100%' height='100%' filter='url(%23g)'/></svg>");
  }

  header {
    position: absolute;
    inset: 0 0 auto 0;
    z-index: 3;
    height: 58px;
    padding: 0 18px 0 26px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    animation: fade 0.8s 1.1s ease-out backwards;
  }

  .top {
    display: flex;
    align-items: center;
    gap: 18px;
  }

  .mark {
    font-family: "Sofia Sans Extra Condensed", sans-serif;
    font-size: 13px;
    font-weight: 600;
    letter-spacing: 0.24em;
    color: rgba(190, 204, 255, 0.45);
  }

  .lang {
    display: flex;
    gap: 2px;
  }

  .lang button {
    border: 0;
    border-radius: 8px;
    padding: 3px 7px;
    background: transparent;
    font-family: "Sofia Sans Extra Condensed", sans-serif;
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.18em;
    color: rgba(190, 204, 255, 0.4);
    cursor: pointer;
    transition:
      color 0.2s ease,
      background 0.2s ease;
  }

  .lang button:hover {
    color: rgba(236, 240, 255, 0.9);
  }

  .lang button.on {
    background: rgba(255, 255, 255, 0.1);
    color: #fff;
  }

  .controls {
    display: flex;
    gap: 8px;
  }

  .control {
    width: 26px;
    height: 26px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 13px;
    background: transparent;
    color: rgba(230, 236, 255, 0.85);
    cursor: pointer;
    transition: background 0.2s ease;
  }

  .control:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.12);
  }

  .control:disabled {
    opacity: 0.3;
    cursor: default;
  }

  .control svg {
    width: 12px;
    height: 12px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.3;
    stroke-linecap: round;
  }

  .column {
    position: absolute;
    z-index: 2;
    top: 60px;
    right: 40px;
    bottom: 22px;
    width: 352px;
    display: flex;
    flex-direction: column;
  }

  .eyebrow {
    margin: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    font-family: "Sofia Sans Extra Condensed", sans-serif;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: 0.34em;
    text-transform: uppercase;
    color: rgba(176, 192, 255, 0.7);
    animation: fade 0.8s 0.9s ease-out backwards;
  }

  .eyebrow i {
    width: 26px;
    height: 1px;
    background: linear-gradient(90deg, rgba(255, 180, 130, 0.9), rgba(120, 140, 255, 0.6));
  }

  .warn {
    color: #ff8f8f;
  }

  .wordmark {
    margin: 2px 0 0 -4px;
    font-family: "Fraunces", serif;
    font-style: italic;
    font-weight: 300;
    font-size: 84px;
    line-height: 1.08;
    padding: 0 10px 8px 4px;
    letter-spacing: -0.035em;
    background: linear-gradient(
      172deg,
      #ffffff 8%,
      #dde4ff 30%,
      #ffc59a 48%,
      #ff6a5c 62%,
      #c04dff 78%,
      #6f8cff 94%
    );
    background-size: 100% 130%;
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
    filter: drop-shadow(0 6px 26px rgba(255, 110, 80, 0.25));
    animation: unveil 1.4s 0.5s cubic-bezier(0.2, 0.9, 0.2, 1) backwards;
  }

  .swap {
    display: grid;
    margin-top: 4px;
    min-height: 150px;
  }

  .phase {
    grid-area: 1 / 1;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .lede {
    margin: 0;
    max-width: 320px;
    font-family: "Fraunces", serif;
    font-style: italic;
    font-weight: 300;
    font-size: 19px;
    line-height: 1.35;
    color: rgba(222, 230, 255, 0.78);
    animation: fade 0.9s 1.2s ease-out backwards;
  }

  .lede.small {
    font-size: 17px;
    animation: none;
  }

  .options {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding-top: 16px;
    border-top: 1px solid rgba(170, 190, 255, 0.14);
    animation: fade 0.9s 1.35s ease-out backwards;
  }

  .meter {
    display: flex;
    align-items: baseline;
    gap: 4px;
  }

  .percent {
    font-family: "Fraunces", serif;
    font-weight: 300;
    font-size: 54px;
    line-height: 0.9;
    letter-spacing: -0.04em;
    font-variant-numeric: tabular-nums;
  }

  .unit {
    font-family: "Fraunces", serif;
    font-style: italic;
    font-size: 26px;
    color: rgba(255, 190, 150, 0.85);
  }

  .log {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    gap: 3px;
    font-family: "Sofia Sans Extra Condensed", sans-serif;
    font-size: 13px;
    font-weight: 500;
    letter-spacing: 0.18em;
    text-transform: uppercase;
    color: rgba(190, 204, 255, 0.3);
  }

  .log li {
    display: flex;
    gap: 14px;
    transition: color 0.4s ease;
  }

  .log .numeral {
    width: 22px;
    font-family: "Fraunces", serif;
    font-style: italic;
    letter-spacing: 0;
    text-transform: none;
  }

  .log li.past {
    color: rgba(190, 204, 255, 0.6);
  }

  .log li.now {
    color: #fff;
  }

  .log li.now .numeral {
    color: #ffb48a;
  }

  .headline {
    margin: 0;
    font-family: "Fraunces", serif;
    font-style: italic;
    font-weight: 300;
    font-size: 40px;
    line-height: 1.05;
    letter-spacing: -0.02em;
  }

  .reason {
    margin: 0;
    font-family: "Cascadia Mono", Consolas, monospace;
    font-size: 12px;
    color: rgba(220, 228, 255, 0.55);
  }

  .action {
    margin-top: auto;
    margin-left: -30px;
    margin-bottom: -10px;
    display: flex;
    align-items: center;
    gap: 6px;
    animation: fade 0.9s 1.5s ease-out backwards;
  }

  .aside {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
  }

  .meta {
    font-family: "Sofia Sans Extra Condensed", sans-serif;
    font-size: 13px;
    font-weight: 500;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: rgba(190, 204, 255, 0.5);
  }

  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    letter-spacing: 0.06em;
    text-transform: none;
    color: rgba(190, 204, 255, 0.35);
  }

  .link {
    align-self: flex-start;
    padding: 0;
    border: 0;
    background: none;
    font-family: "Fraunces", serif;
    font-style: italic;
    font-size: 15px;
    color: rgba(255, 196, 160, 0.8);
    cursor: pointer;
    background-image: linear-gradient(currentColor, currentColor);
    background-size: 0% 1px;
    background-position: 0 100%;
    background-repeat: no-repeat;
    transition:
      background-size 0.35s ease,
      color 0.2s ease;
  }

  .link.quiet {
    color: rgba(190, 204, 255, 0.55);
  }

  .link:hover {
    color: #fff;
    background-size: 100% 1px;
  }

  @keyframes open {
    from {
      opacity: 0;
      transform: scale(0.97);
    }
  }

  @keyframes fade {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }

  @keyframes unveil {
    from {
      opacity: 0;
      letter-spacing: 0.08em;
      filter: blur(12px) drop-shadow(0 6px 26px rgba(255, 110, 80, 0));
    }
  }
</style>
