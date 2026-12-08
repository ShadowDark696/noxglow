<script lang="ts">
  import Glass from "@/lib/glass/Glass.svelte";
  import { info, listen, send, type Stage } from "./bridge";
  import EdgeLight from "./EdgeLight.svelte";
  import Moon from "./Moon.svelte";
  import { slideIn, slideOut } from "./motion";
  import Nebula from "./Nebula.svelte";
  import Showcase from "./Showcase.svelte";
  import { text } from "./text";

  type Phase = "welcome" | "installing" | "done" | "failed";

  let phase = $state<Phase>("welcome");
  let progress = $state(0);
  let stage = $state<Stage>("prepare");
  let reason = $state("");
  let shortcut = $state(true);
  let openAfter = $state(true);
  let countdown = $state(0);
  let pointerX = $state(0);
  let pointerY = $state(0);
  let timer: ReturnType<typeof setInterval> | undefined;

  const megabytes = Math.max(1, Math.round(info.bytes / 1_000_000));
  const letters = "Noxglow".split("");
  const features = [text.lyrics, text.edge, text.video];

  let energy = $derived(phase === "installing" ? 0.55 + progress * 0.45 : phase === "done" ? 1 : 0);
  let edge = $derived<"idle" | "working" | "done">(
    phase === "installing" ? "working" : phase === "done" ? "done" : "idle",
  );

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
      if (openAfter) startCountdown();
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

  function drag(event: MouseEvent): void {
    if (event.button !== 0) return;
    if ((event.target as HTMLElement).closest("button")) return;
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

<div class="card" onpointermove={track} onpointerleave={rest} role="presentation">
  <Nebula {pointerX} {pointerY} {energy} />

  <header onmousedown={drag} role="presentation">
    <div class="brand">
      <span class="dot"></span>
      <span>Noxglow Setup</span>
      <span class="version">v{info.version}</span>
    </div>
    <div class="controls">
      <Glass radius={14} variant="tiny">
        <button class="control" aria-label={text.minimize} onclick={() => send("minimize")}>
          <svg viewBox="0 0 12 12"><path d="M2 6h8" /></svg>
        </button>
      </Glass>
      <Glass radius={14} variant="tiny">
        <button
          class="control"
          aria-label={text.close}
          disabled={phase === "installing"}
          onclick={() => send("close")}
        >
          <svg viewBox="0 0 12 12"><path d="M3 3l6 6M9 3l-6 6" /></svg>
        </button>
      </Glass>
    </div>
  </header>

  <main>
    <section class="hero">
      <Moon {progress} {pointerX} {pointerY} working={phase === "installing"} finished={phase === "done"} />
    </section>

    <section class="side">
      <h1 class="title" aria-label="Noxglow">
        {#each letters as letter, index (index)}
          <span style="--index:{index};animation-delay:{0.35 + index * 0.06}s">{letter}</span>
        {/each}
      </h1>
      <div class="panel-wrap">
        <Glass radius={24} variant="menu" class="panel">
          <div class="body">
            {#key phase}
              <div class="phase" in:slideIn out:slideOut>
                {#if phase === "welcome"}
                  <p class="lead">{text.tagline}</p>
                  <ul class="chips">
                    {#each features as feature, index (feature)}
                      <li style="animation-delay:{0.9 + index * 0.08}s">{feature}</li>
                    {/each}
                  </ul>
                  <label class="toggle">
                    <input type="checkbox" bind:checked={shortcut} />
                    <span class="switch"></span>
                    <span>{text.shortcut}</span>
                  </label>
                  <label class="toggle">
                    <input type="checkbox" bind:checked={openAfter} />
                    <span class="switch"></span>
                    <span>{text.openAfter}</span>
                  </label>
                  <button class="primary" onclick={install}>
                    <span>{info.installed ? text.update : text.install}</span>
                  </button>
                  <div class="footer">
                    <span class="path" title={info.path}>{info.path} · {megabytes} {text.size}</span>
                    <button class="link" onclick={() => send("classic")}>{text.classic}</button>
                  </div>
                {:else if phase === "installing"}
                  <div class="meter">
                    <p class="percent">{Math.round(progress * 100)}<small>%</small></p>
                    <div class="status">
                      <p class="eyebrow">{text.installing}</p>
                      <p class="stage">{text[stage]}</p>
                    </div>
                  </div>
                  <div class="bar"><span style="transform:scaleX({progress})"></span></div>
                  <Showcase />
                {:else if phase === "done"}
                  <p class="eyebrow">{text.doneTitle}</p>
                  <p class="lead big">{text.doneBody}</p>
                  {#if countdown > 0}
                    <button class="primary" onclick={() => send("launch")}>
                      <span>{text.openingIn} {countdown}</span>
                    </button>
                    <button class="link" onclick={stopCountdown}>{text.cancel}</button>
                  {:else}
                    <button class="primary" onclick={() => send("launch")}><span>{text.open}</span></button>
                    <button class="link" onclick={() => send("close")}>{text.close}</button>
                  {/if}
                {:else}
                  <p class="eyebrow warn">{text.failedTitle}</p>
                  <p class="lead">{text.failedBody}</p>
                  <p class="reason">{reason}</p>
                  <button class="primary" onclick={install}><span>{text.retry}</span></button>
                  <button class="link" onclick={() => send("classic")}>{text.classic}</button>
                {/if}
              </div>
            {/key}
          </div>
        </Glass>
      </div>
    </section>
  </main>

  <EdgeLight mode={edge} />
</div>

<style>
  :global(html),
  :global(body) {
    margin: 0;
    height: 100%;
    background: transparent;
    overflow: hidden;
    font-family: "Inter", "Segoe UI", sans-serif;
    color: #fff;
    -webkit-font-smoothing: antialiased;
    user-select: none;
    --np-light: #fff;
  }

  .card {
    position: absolute;
    inset: 14px;
    border-radius: 28px;
    overflow: hidden;
    isolation: isolate;
    background: #05040d;
    box-shadow:
      0 18px 40px rgba(0, 0, 0, 0.55),
      inset 0 0 0 1px rgba(255, 255, 255, 0.08);
    animation: open 0.7s cubic-bezier(0.2, 0.9, 0.3, 1) backwards;
  }

  header {
    position: absolute;
    inset: 0 0 auto 0;
    height: 56px;
    padding: 0 16px 0 22px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    z-index: 2;
    animation: fade 0.8s 0.6s ease-out backwards;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 13px;
    font-weight: 600;
    letter-spacing: 0.02em;
    color: rgba(255, 255, 255, 0.85);
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: linear-gradient(135deg, #ffb347, #ff3d8b);
    box-shadow: 0 0 10px #ff6a5c;
  }

  .version {
    font-weight: 400;
    color: rgba(255, 255, 255, 0.45);
  }

  .controls {
    display: flex;
    gap: 8px;
  }

  .control {
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 14px;
    background: transparent;
    color: #fff;
    cursor: pointer;
    transition: background 0.2s ease;
  }

  .control:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.12);
  }

  .control:disabled {
    opacity: 0.35;
    cursor: default;
  }

  .control svg {
    width: 12px;
    height: 12px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.4;
    stroke-linecap: round;
  }

  main {
    position: relative;
    z-index: 1;
    height: 100%;
    display: grid;
    grid-template-columns: 1fr 370px;
    align-items: center;
    padding: 44px 34px 26px 24px;
    box-sizing: border-box;
  }

  .hero {
    display: grid;
    place-items: center;
  }

  .side {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .title {
    margin: 0 0 0 4px;
    display: flex;
    font-size: 50px;
    font-weight: 800;
    letter-spacing: -0.035em;
    line-height: 1.05;
  }

  .title span {
    background: linear-gradient(100deg, #ffd29a 0%, #ff7a59 35%, #ff3d8b 65%, #8f7bff 100%);
    background-size: 700% 100%;
    background-position: calc(var(--index) / 6 * 100%) 0;
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
    animation: letter 0.7s cubic-bezier(0.2, 0.9, 0.3, 1.3) backwards;
  }

  .panel-wrap {
    animation: panel 0.9s 0.75s cubic-bezier(0.2, 0.9, 0.3, 1) backwards;
  }

  .panel-wrap :global(.panel.glass-menu) {
    background: rgba(12, 9, 28, 0.38);
  }

  .body {
    display: grid;
    min-height: 284px;
    padding: 22px 22px 18px;
    box-sizing: border-box;
  }

  .phase {
    grid-area: 1 / 1;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .lead {
    margin: 0;
    font-size: 15px;
    line-height: 1.45;
    color: rgba(255, 255, 255, 0.9);
  }

  .lead.big {
    font-size: 17px;
  }

  .chips {
    margin: 0 0 4px;
    padding: 0;
    list-style: none;
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .chips li {
    padding: 4px 10px;
    border-radius: 999px;
    font-size: 11.5px;
    color: rgba(255, 255, 255, 0.85);
    background: rgba(255, 255, 255, 0.05);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.16);
    animation: fade 0.5s ease-out backwards;
  }

  .toggle {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 13px;
    color: rgba(255, 255, 255, 0.85);
    cursor: pointer;
  }

  .toggle input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }

  .switch {
    position: relative;
    width: 34px;
    height: 20px;
    flex: none;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.14);
    transition: background 0.25s ease;
  }

  .switch::after {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 2px 6px rgba(0, 0, 0, 0.35);
    transition: transform 0.3s cubic-bezier(0.3, 0.9, 0.3, 1.4);
  }

  .toggle input:checked + .switch {
    background: linear-gradient(100deg, #ff7a59, #ff3d8b);
    box-shadow: 0 0 12px rgba(255, 61, 139, 0.45);
  }

  .toggle input:checked + .switch::after {
    transform: translateX(14px);
  }

  .toggle input:focus-visible + .switch {
    outline: 2px solid rgba(255, 255, 255, 0.6);
    outline-offset: 2px;
  }

  .primary {
    position: relative;
    margin-top: 6px;
    height: 48px;
    border: 0;
    border-radius: 999px;
    overflow: hidden;
    font: inherit;
    font-size: 15px;
    font-weight: 600;
    color: #fff;
    cursor: pointer;
    background: linear-gradient(100deg, #ff8a3d 0%, #ff3d8b 55%, #7b61ff 100%);
    background-size: 160% 100%;
    box-shadow:
      0 10px 26px rgba(255, 61, 139, 0.4),
      inset 0 1px 0 rgba(255, 255, 255, 0.35);
    transition:
      background-position 0.4s ease,
      transform 0.15s ease,
      box-shadow 0.3s ease;
  }

  .primary::after {
    content: "";
    position: absolute;
    inset: 0;
    background: linear-gradient(110deg, transparent 30%, rgba(255, 255, 255, 0.45) 50%, transparent 70%);
    transform: translateX(-120%);
    animation: sheen 3.2s 1.6s ease-in-out infinite;
  }

  .primary span {
    position: relative;
    z-index: 1;
  }

  .primary:hover {
    background-position: 100% 0;
    box-shadow:
      0 14px 34px rgba(255, 61, 139, 0.6),
      inset 0 1px 0 rgba(255, 255, 255, 0.35);
  }

  .primary:active {
    transform: scale(0.97);
  }

  .footer {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
  }

  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 11px;
    color: rgba(255, 255, 255, 0.45);
  }

  .link {
    flex: none;
    align-self: center;
    border: 0;
    background: none;
    font: inherit;
    font-size: 12px;
    color: rgba(255, 255, 255, 0.6);
    cursor: pointer;
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .link:hover {
    color: #fff;
  }

  .meter {
    display: flex;
    align-items: flex-end;
    gap: 14px;
  }

  .status {
    padding-bottom: 8px;
  }

  .eyebrow {
    margin: 0 0 4px;
    font-size: 11.5px;
    font-weight: 600;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: #ffb38a;
  }

  .eyebrow.warn {
    color: #ff8a8a;
  }

  .percent {
    margin: 0;
    font-size: 66px;
    font-weight: 800;
    letter-spacing: -0.05em;
    line-height: 0.9;
    font-variant-numeric: tabular-nums;
    background: linear-gradient(180deg, #fff 30%, #ffc3a8 100%);
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
  }

  .percent small {
    font-size: 26px;
    font-weight: 600;
  }

  .stage {
    margin: 0;
    font-size: 14px;
    color: rgba(255, 255, 255, 0.78);
  }

  .bar {
    position: relative;
    height: 8px;
    margin: 2px 0 6px;
    border-radius: 4px;
    overflow: hidden;
    background: rgba(255, 255, 255, 0.1);
  }

  .bar span {
    position: absolute;
    inset: 0;
    transform-origin: left;
    border-radius: inherit;
    background: linear-gradient(90deg, #ffb347, #ff3d8b, #7b61ff);
    box-shadow: 0 0 12px rgba(255, 61, 139, 0.8);
  }

  .bar span::after {
    content: "";
    position: absolute;
    inset: 0;
    background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.6), transparent);
    animation: shimmer 1.3s linear infinite;
  }

  .reason {
    margin: 0;
    font-size: 12px;
    font-family: "Cascadia Mono", Consolas, monospace;
    color: rgba(255, 255, 255, 0.55);
  }

  @keyframes open {
    from {
      opacity: 0;
      transform: scale(0.96);
    }
  }

  @keyframes fade {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
  }

  @keyframes letter {
    from {
      opacity: 0;
      transform: translateY(24px) rotate(8deg) scale(0.8);
      filter: blur(8px);
    }
  }

  @keyframes panel {
    from {
      opacity: 0;
      transform: translateX(30px);
    }
  }

  @keyframes sheen {
    0%,
    60% {
      transform: translateX(-120%);
    }
    100% {
      transform: translateX(120%);
    }
  }

  @keyframes shimmer {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(100%);
    }
  }
</style>
