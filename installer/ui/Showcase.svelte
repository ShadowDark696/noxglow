<script lang="ts">
  import { onMount } from "svelte";
  import { slideIn, slideOut } from "./motion";
  import { text } from "./text";

  const slides = [
    { key: "lyrics", title: text.lyrics, body: text.lyricsBody },
    { key: "edge", title: text.edge, body: text.edgeBody },
    { key: "video", title: text.video, body: text.videoBody },
  ] as const;
  const words = text.karaoke.split(" ");

  let index = $state(0);
  let slide = $derived(slides[index] ?? slides[0]);

  onMount(() => {
    const timer = setInterval(() => (index = (index + 1) % slides.length), 3200);
    return () => clearInterval(timer);
  });
</script>

<div class="showcase">
  {#key slide.key}
    <div class="slide" in:slideIn out:slideOut>
      <div class="stage {slide.key}">
        {#if slide.key === "lyrics"}
          <p class="karaoke">
            {#each words as word, position (position)}
              <span style="animation-delay:{0.25 + position * 0.42}s">{word}</span>
            {/each}
          </p>
        {:else if slide.key === "edge"}
          <div class="frame"><span></span></div>
        {:else}
          <div class="screen">
            <span class="film"></span>
            <span class="caption">{text.karaoke}</span>
          </div>
        {/if}
      </div>
      <div class="copy">
        <strong>{slide.title}</strong>
        <span>{slide.body}</span>
      </div>
    </div>
  {/key}
  <div class="dots">
    {#each slides as item, position (item.key)}
      <span class:active={position === index}></span>
    {/each}
  </div>
</div>

<style>
  .showcase {
    display: grid;
    gap: 10px;
  }

  .slide {
    grid-area: 1 / 1;
    display: flex;
    align-items: center;
    gap: 14px;
  }

  .stage {
    position: relative;
    flex: none;
    width: 112px;
    height: 70px;
    border-radius: 14px;
    overflow: hidden;
    background: linear-gradient(150deg, rgba(255, 255, 255, 0.07), rgba(255, 255, 255, 0.02));
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.1);
    display: grid;
    place-items: center;
  }

  .copy {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: 12px;
    line-height: 1.35;
    color: rgba(255, 255, 255, 0.65);
  }

  .copy strong {
    font-size: 13.5px;
    font-weight: 600;
    color: #fff;
  }

  .karaoke {
    margin: 0;
    padding: 0 8px;
    font-size: 12px;
    font-weight: 800;
    line-height: 1.25;
    text-align: center;
  }

  .karaoke span {
    display: inline-block;
    margin: 0 2px;
    background: linear-gradient(90deg, #ffd29a, #ff3d8b 50%, rgba(255, 255, 255, 0.28) 50%);
    background-size: 200% 100%;
    background-position: 100% 0;
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
    animation: sing 0.42s linear forwards;
  }

  .frame {
    position: relative;
    width: 78px;
    height: 46px;
    border-radius: 9px;
    background: linear-gradient(160deg, #1a1430, #0b0a18);
  }

  .frame span {
    position: absolute;
    inset: -2px;
    border-radius: 11px;
    padding: 2px;
    background: conic-gradient(from var(--mini-angle, 0deg), transparent 0 55%, #ffb347, #ff3d8b, #7b61ff);
    -webkit-mask:
      linear-gradient(#000 0 0) content-box,
      linear-gradient(#000 0 0);
    -webkit-mask-composite: xor;
    mask-composite: exclude;
    mask:
      linear-gradient(#000 0 0) content-box exclude,
      linear-gradient(#000 0 0);
    animation: orbit 1.8s linear infinite;
    filter: drop-shadow(0 0 6px #ff3d8b);
  }

  .screen {
    position: absolute;
    inset: 0;
  }

  .film {
    position: absolute;
    inset: -40%;
    background:
      radial-gradient(circle at 30% 40%, #ff7a3d 0%, transparent 35%),
      radial-gradient(circle at 70% 60%, #5b5bff 0%, transparent 40%),
      radial-gradient(circle at 50% 80%, #ff3d8b 0%, transparent 35%), #120c22;
    animation: pan 6s ease-in-out infinite alternate;
  }

  .caption {
    position: absolute;
    inset: auto 6px 7px;
    font-size: 8.5px;
    font-weight: 800;
    text-align: center;
    text-shadow: 0 1px 4px rgba(0, 0, 0, 0.8);
  }

  .dots {
    display: flex;
    gap: 6px;
    justify-content: center;
  }

  .dots span {
    width: 6px;
    height: 6px;
    border-radius: 3px;
    background: rgba(255, 255, 255, 0.22);
    transition:
      width 0.35s ease,
      background 0.35s ease;
  }

  .dots span.active {
    width: 18px;
    background: linear-gradient(90deg, #ff8a3d, #ff3d8b);
  }

  @property --mini-angle {
    syntax: "<angle>";
    inherits: false;
    initial-value: 0deg;
  }

  @keyframes orbit {
    to {
      --mini-angle: 360deg;
    }
  }

  @keyframes sing {
    to {
      background-position: 0 0;
    }
  }

  @keyframes pan {
    to {
      transform: translate3d(12%, -10%, 0) scale(1.1);
    }
  }
</style>
