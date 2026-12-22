<script lang="ts">
  import { onMount } from "svelte";
  import { info, listen, send, type Stage } from "./bridge";
  import {
    between,
    FACE,
    follow,
    lineAt,
    linePlace,
    lockup,
    NAME,
    stagePlace,
    swing,
    type Lockup,
  } from "./layout";
  import { createRenderer, type Renderer } from "./sky";
  import { en, es } from "./text";
  import Toggle from "./Toggle.svelte";

  type Phase = "welcome" | "installing" | "done" | "failed";

  const stages: Stage[] = ["prepare", "copy", "shortcuts", "finish"];
  const calm = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const compact = info.auto;
  const megabytes = Math.max(1, Math.round(info.bytes / 1_000_000));
  const weight = 400;

  let lang = $state<"es" | "en">(navigator.language.startsWith("es") ? "es" : "en");
  let text = $derived(lang === "es" ? es : en);
  let phase = $state<Phase>("welcome");
  let shown = $state(0);
  let reason = $state("");
  let shortcut = $state(true);
  let openAfter = $state(true);
  let countdown = $state(0);
  let warm = $state(false);
  let leaving = $state(false);
  let flat = $state(false);
  let words = $state(NAME);
  let width = $state(window.innerWidth);
  let height = $state(window.innerHeight);
  let place = $state<Lockup>(lockup(window.innerWidth, window.innerHeight, 0.76, 2.9));

  let canvas: HTMLCanvasElement;
  let action = $state<HTMLButtonElement>();
  let renderer: Renderer | null = null;
  let target = 0;
  let finished = false;
  let line = 0;
  let lineSince = 0;
  let fill = 0;
  let swap = 1;
  let previous = "";
  let travel = 0;
  let night = 0;
  let heat = 0.6;
  let moonPhase = 0;
  let flash = 0;
  let crack = 0;
  let tiltX = 0;
  let tiltY = 0;
  let pointerX = 0;
  let pointerY = 0;
  let lineBox = { start: 0, end: 1 };
  let timer: ReturnType<typeof setInterval> | undefined;
  let closeTimer: ReturnType<typeof setTimeout> | undefined;

  let percent = $derived(Math.round(shown * 100));

  onMount(() => {
    let frame = 0;
    let last = performance.now();
    let alive = true;

    const start = () => {
      if (!alive) return;
      renderer = createRenderer(canvas, compact);
      flat = !renderer;
      measure();
      loadWall();
      if (compact) install();
      else action?.focus({ preventScroll: true });
      const tick = (time: number) => {
        step(Math.min(60, time - last), time);
        last = time;
        frame = requestAnimationFrame(tick);
      };
      frame = requestAnimationFrame(tick);
    };

    Promise.all([document.fonts.load(`${weight} 80px "${FACE}"`, NAME), document.fonts.ready]).then(
      start,
      start,
    );
    window.addEventListener("resize", measure);

    return () => {
      alive = false;
      cancelAnimationFrame(frame);
      window.removeEventListener("resize", measure);
      clearInterval(timer);
      clearTimeout(closeTimer);
      renderer?.dispose();
    };
  });

  async function loadWall(): Promise<void> {
    try {
      const response = await fetch("/wallpaper");
      const image = await createImageBitmap(await response.blob(), {
        resizeWidth: 256,
        resizeHeight: 144,
        resizeQuality: "high",
        imageOrientation: "flipY",
      });
      renderer?.wall(image);
    } catch {
      return;
    }
  }

  function pen(): CanvasRenderingContext2D | null {
    return document.createElement("canvas").getContext("2d");
  }

  function measure(): void {
    width = window.innerWidth;
    height = window.innerHeight;
    const ink = pen();
    if (!ink) return;
    ink.font = `${weight} 200px "${FACE}"`;
    ink.letterSpacing = "-3px";
    place = lockup(width, height, ink.measureText("N").width / 200, ink.measureText("xglow").width / 200);
    if (!compact) renderer?.type(previous, words, paint);
  }

  function paint(ink: CanvasRenderingContext2D, value: string): void {
    ink.textBaseline = "alphabetic";
    if (value === NAME) {
      ink.font = `${weight} ${place.size}px "${FACE}"`;
      ink.letterSpacing = `${place.size * -0.015}px`;
      ink.fillText("N", place.start, place.baseline);
      ink.fillText("xglow", place.rest, place.baseline);
      return;
    }
    const spot = linePlace(width, height);
    let size = spot.size;
    ink.font = `${weight} ${size}px "${FACE}"`;
    ink.letterSpacing = `${size * -0.01}px`;
    const wide = ink.measureText(value).width;
    size *= Math.min(1, (width * 0.86) / wide);
    ink.font = `${weight} ${size}px "${FACE}"`;
    ink.letterSpacing = `${size * -0.01}px`;
    const span = ink.measureText(value).width;
    lineBox = { start: (width - span) / 2, end: (width + span) / 2 };
    ink.fillText(value, lineBox.start, spot.baseline);
  }

  function say(value: string): void {
    if (value === words) return;
    previous = words;
    words = value;
    swap = 0;
    if (!compact) renderer?.type(previous, words, paint);
  }

  function step(delta: number, time: number): void {
    const busy = phase === "installing" || phase === "done" || phase === "failed";
    night = follow(night, compact ? 0 : 1, delta, 2.6);
    travel = Math.min(
      1,
      travel + (busy && (compact || swap > 0.55 || travel > 0) ? delta / (calm ? 300 : 1500) : 0),
    );
    swap = Math.min(1, swap + delta / 620);
    flash = follow(flash, 0, delta, 1.1);
    crack = follow(crack, phase === "failed" ? 1 : 0, delta, 5);

    if (phase === "installing" && (compact || travel > 0.45)) {
      const next = follow(shown, target, delta, finished ? 4 : 3);
      shown = Math.min(next, shown + (delta / 1000) * 0.42);
      if (finished && shown > 0.995) shown = 1;
      sing(delta, time);
    }

    const restful = warm ? 0.05 : 0;
    moonPhase = follow(moonPhase, busy ? shown : restful, delta, 3.2);
    heat = follow(heat, phase === "failed" ? 0 : busy ? 0.4 + shown * 0.6 : warm ? 1 : 0.6, delta, 3.4);

    const sway = calm ? 0 : 1;
    tiltX = follow(tiltX, (pointerX * 0.34 + Math.sin(time / 2600) * 0.09) * sway, delta, 4);
    tiltY = follow(tiltY, (pointerY * 0.26 + Math.cos(time / 3100) * 0.07) * sway, delta, 4);

    const home = compact
      ? { x: width / 2, y: height * 0.42, radius: width * 0.3 }
      : between(place.moon, stagePlace(width, height), swing(travel));

    renderer?.draw(time, {
      moonX: home.x,
      moonY: home.y,
      radius: home.radius,
      phase: moonPhase,
      heat,
      tiltX,
      tiltY,
      night,
      edge: compact || !busy || phase === "failed" ? 0 : shown,
      flash: compact ? 0 : flash,
      swap,
      fill: words === NAME || phase !== "installing" || swap < 0.45 ? 1 : fill,
      fillStart: lineBox.start,
      fillEnd: lineBox.end,
      crack,
    });
  }

  function sing(delta: number, time: number): void {
    const wanted = lineAt(shown);
    if (wanted.index === line) {
      fill = Math.max(fill, wanted.fill);
      if (line === stages.length - 1 && shown >= 1 && time - lineSince > 850) complete();
      return;
    }
    fill = Math.min(1, fill + delta / 380);
    if (fill < 1 || time - lineSince < 850) return;
    line += 1;
    fill = 0;
    lineSince = time;
    say(text[stages[line] ?? "finish"]);
  }

  function complete(): void {
    phase = "done";
    flash = 1.25;
    say(text.doneTitle);
    if (compact) closeTimer = setTimeout(() => leave("close"), 1500);
    else if (openAfter) startCountdown();
  }

  function leave(command: "launch" | "close"): void {
    if (leaving) return;
    stopCountdown();
    leaving = true;
    closeTimer = setTimeout(() => send(command), calm ? 0 : 520);
  }

  function stopCountdown(): void {
    clearInterval(timer);
    countdown = 0;
  }

  function startCountdown(): void {
    countdown = 5;
    timer = setInterval(() => {
      countdown -= 1;
      if (countdown <= 0) leave("launch");
    }, 1000);
  }

  listen((message) => {
    if (message.kind === "progress") {
      target = message.value;
      return;
    }
    if (message.kind === "done") {
      target = 1;
      finished = true;
      return;
    }
    reason = message.reason;
    phase = "failed";
    say(text.failedTitle);
  });

  function install(): void {
    if (phase === "installing") return;
    target = 0;
    shown = 0;
    line = 0;
    fill = 0;
    finished = false;
    warm = false;
    lineSince = performance.now();
    say(text.prepare);
    phase = "installing";
    send(shortcut ? "install" : "install-no-shortcut");
  }

  function press(): void {
    if (phase === "done") leave("launch");
    else install();
  }

  function track(event: PointerEvent): void {
    pointerX = (event.clientX / width) * 2 - 1;
    pointerY = (event.clientY / height) * 2 - 1;
  }

  function keys(event: KeyboardEvent): void {
    if (event.key === "Escape" && phase !== "installing") leave("close");
  }

  function drag(event: MouseEvent): void {
    if (compact && event.button === 0) send("drag");
  }
</script>

<svelte:window onpointermove={track} onkeydown={keys} />

<main class:leaving class:flat class:compact onmousedown={drag} role="presentation">
  <canvas bind:this={canvas} aria-hidden="true"></canvas>
  {#if flat && !compact}
    <h1 class="plain">{words}</h1>
  {/if}

  {#if compact}
    <p class="whisper" role="status">
      {#if phase === "failed"}{reason}{:else if phase === "done"}{text.updated}{:else}{text.updating}
        {percent}%{/if}
    </p>
    {#if phase === "failed"}
      <button class="quiet" onclick={() => leave("close")}>{text.close}</button>
    {/if}
  {:else}
    <nav>
      <button aria-label={text.minimize} onclick={() => send("minimize")}>
        <svg viewBox="0 0 16 16"><path d="M3 12h10" /></svg>
      </button>
      <button aria-label={text.close} disabled={phase === "installing"} onclick={() => leave("close")}>
        <svg viewBox="0 0 16 16"><path d="M3 3l10 10M13 3L3 13" /></svg>
      </button>
    </nav>

    {#if phase === "welcome"}
      <button
        class="orb"
        tabindex="-1"
        aria-hidden="true"
        style="left:{place.moon.x}px;top:{place.moon.y}px;width:{place.moon.radius * 2}px;height:{place.moon
          .radius * 2}px"
        onclick={press}
        onpointerenter={() => (warm = true)}
        onpointerleave={() => (warm = false)}
      ></button>
      <section class="hello" style="top:{place.baseline + place.size * 0.36}px">
        <p>{text.tagline}</p>
        <button
          class="main"
          bind:this={action}
          onclick={press}
          onpointerenter={() => (warm = true)}
          onpointerleave={() => (warm = false)}
        >
          {info.installed ? text.update : text.install}
        </button>
      </section>
      <footer>
        <div class="group">
          <Toggle bind:checked={shortcut} label={text.shortcut} />
          <Toggle bind:checked={openAfter} label={text.openAfter} />
        </div>
        <p class="facts">
          <span>{info.version}</span>
          <span>{megabytes} {text.size}</span>
          <span class="path" title={info.path}>{info.path}</span>
        </p>
        <div class="group end">
          <button class="quiet" onclick={() => send("classic")}>{text.classic}</button>
          <button
            class="quiet"
            aria-label={text.language}
            onclick={() => (lang = lang === "es" ? "en" : "es")}
          >
            {lang === "es" ? "English" : "Español"}
          </button>
        </div>
      </footer>
    {:else if phase === "installing"}
      <p class="percent" role="progressbar" aria-valuenow={percent}>{percent}%</p>
    {:else}
      <section class="after">
        <p>{phase === "done" ? text.doneBody : reason}</p>
        <div>
          <button class="main" onclick={press}>
            {phase === "done" ? text.open : text.retry}{#if countdown > 0}<i>{countdown}</i>{/if}
          </button>
          {#if countdown > 0}
            <button class="quiet" onclick={stopCountdown}>{text.cancel}</button>
          {:else}
            <button class="quiet" onclick={() => leave("close")}>{text.close}</button>
          {/if}
        </div>
      </section>
    {/if}
  {/if}
</main>

<style>
  :global(html),
  :global(body) {
    margin: 0;
    height: 100%;
    background: transparent;
    overflow: hidden;
    user-select: none;
    -webkit-font-smoothing: antialiased;
  }

  main {
    position: fixed;
    inset: 0;
    color: #ece8e6;
    font-family: "Libre Franklin", sans-serif;
    font-weight: 400;
    font-size: 15px;
    line-height: 1.4;
    transition: opacity 0.5s ease;
  }

  .leaving {
    opacity: 0;
    pointer-events: none;
  }

  .flat {
    background: rgba(3, 4, 12, 0.96);
  }

  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }

  .flat canvas {
    display: none;
  }

  .plain {
    position: absolute;
    inset: 34% 0 auto;
    margin: 0;
    text-align: center;
    font-family: Gloock, serif;
    font-size: 11vw;
    font-weight: 400;
    line-height: 1;
    letter-spacing: -0.04em;
  }

  button {
    border: 0;
    padding: 0;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  button:focus-visible {
    outline: 1.5px solid rgba(255, 122, 54, 0.9);
    outline-offset: 8px;
    border-radius: 4px;
  }

  nav {
    position: absolute;
    right: 30px;
    top: 26px;
    display: flex;
    gap: 10px;
    color: rgba(214, 219, 240, 0.62);
  }

  nav button {
    width: 36px;
    height: 36px;
    display: grid;
    place-items: center;
    transition: color 0.2s ease;
  }

  nav button:hover:enabled {
    color: #ff8a4c;
  }

  nav button:disabled {
    opacity: 0.25;
    cursor: default;
  }

  nav svg {
    width: 17px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
  }

  .orb {
    position: absolute;
    border-radius: 50%;
    transform: translate(-50%, -50%);
  }

  .hello,
  .after {
    position: absolute;
    left: 0;
    right: 0;
    display: grid;
    justify-items: center;
    text-align: center;
    animation: rise 0.9s 0.5s cubic-bezier(0.2, 0.8, 0.2, 1) backwards;
  }

  .hello p {
    margin: 0 0 30px;
    font-size: clamp(16px, 1.35vw, 22px);
    font-weight: 300;
    color: rgba(214, 219, 240, 0.78);
  }

  .main {
    position: relative;
    padding: 6px 4px 12px;
    font-family: Gloock, serif;
    font-size: clamp(30px, 2.8vw, 48px);
    font-weight: 400;
    line-height: 1.1;
  }

  .main::before,
  .main::after {
    content: "";
    position: absolute;
    left: 50%;
    bottom: 0;
    width: 100%;
    height: 2px;
    border-radius: 2px;
    background: linear-gradient(
      90deg,
      transparent,
      #4a2bd6 14%,
      #e5132c 34%,
      #ff6a1c 56%,
      #ffd9a8 72%,
      #ff6a1c 86%,
      transparent
    );
    transform: translateX(-50%) scaleX(0.42);
    transition: transform 0.5s cubic-bezier(0.2, 1, 0.3, 1);
  }

  .main::before {
    height: 14px;
    bottom: -6px;
    filter: blur(10px);
    opacity: 0.75;
  }

  .main:hover::before,
  .main:hover::after,
  .main:focus-visible::before,
  .main:focus-visible::after {
    transform: translateX(-50%) scaleX(1.12);
  }

  .main:focus-visible {
    outline: none;
  }

  .main:active {
    translate: 0 1px;
  }

  .main i {
    margin-left: 0.45em;
    font-style: normal;
    font-weight: 300;
    font-variant-numeric: tabular-nums;
    color: #ff9a62;
  }

  .quiet {
    color: rgba(214, 219, 240, 0.6);
    transition: color 0.2s ease;
  }

  .quiet:hover {
    color: #fff;
  }

  footer {
    position: absolute;
    left: 44px;
    right: 44px;
    bottom: 34px;
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: 40px;
    animation: rise 0.9s 0.8s cubic-bezier(0.2, 0.8, 0.2, 1) backwards;
  }

  .group {
    display: flex;
    gap: 30px;
  }

  .end {
    justify-content: flex-end;
  }

  .facts {
    display: flex;
    gap: 20px;
    margin: 0;
    font-size: 13px;
    color: rgba(190, 197, 226, 0.46);
  }

  .path {
    max-width: 24vw;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .percent {
    position: absolute;
    left: 0;
    right: 0;
    top: 80%;
    margin: 0;
    text-align: center;
    font-size: clamp(20px, 1.9vw, 32px);
    font-weight: 300;
    font-variant-numeric: tabular-nums;
    color: rgba(255, 176, 128, 0.9);
    animation: rise 0.8s 1s backwards;
  }

  .after {
    top: 79.5%;
    animation-delay: 0.35s;
  }

  .after p {
    max-width: 60ch;
    text-wrap: balance;
    margin: 0 0 22px;
    font-weight: 300;
    font-size: clamp(15px, 1.25vw, 20px);
    color: rgba(214, 219, 240, 0.8);
  }

  .after div {
    display: flex;
    align-items: baseline;
    gap: 36px;
  }

  .after .main {
    font-size: clamp(23px, 2vw, 34px);
  }

  .compact .whisper {
    position: absolute;
    left: 12px;
    right: 12px;
    bottom: 44px;
    margin: 0;
    text-align: center;
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    text-shadow:
      0 0 3px #000,
      0 1px 8px #000,
      0 0 18px #000;
  }

  .compact .quiet {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 14px;
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(18px);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .hello,
    .after,
    .percent,
    footer {
      animation: none;
    }
  }
</style>
