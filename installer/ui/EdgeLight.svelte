<script lang="ts">
  interface Props {
    mode: "idle" | "working" | "done";
  }

  let { mode }: Props = $props();
</script>

<div class="edge {mode}" aria-hidden="true">
  <span class="glow"></span>
  <span class="line"></span>
</div>

<style>
  @property --edge-angle {
    syntax: "<angle>";
    inherits: true;
    initial-value: 0deg;
  }

  .edge {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    pointer-events: none;
    z-index: 5;
    --edge-speed: 9s;
    --edge-tail: 72%;
    animation: spin var(--edge-speed) linear infinite;
    transition: opacity 0.8s ease;
    opacity: 0.4;
  }

  .edge.working {
    --edge-speed: 2.6s;
    --edge-tail: 45%;
    opacity: 1;
  }

  .edge.done {
    --edge-speed: 4s;
    --edge-tail: 0%;
    opacity: 1;
  }

  .line,
  .glow {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    padding: 2px;
    background: conic-gradient(
      from var(--edge-angle),
      transparent 0 var(--edge-tail),
      #ffffff,
      #ffc59a,
      #ff6a5c,
      #c04dff,
      #6f8cff
    );
    -webkit-mask:
      linear-gradient(#000 0 0) content-box,
      linear-gradient(#000 0 0);
    -webkit-mask-composite: xor;
    mask-composite: exclude;
    mask:
      linear-gradient(#000 0 0) content-box exclude,
      linear-gradient(#000 0 0);
  }

  .glow {
    padding: 6px;
    filter: blur(10px);
    opacity: 0.8;
  }

  .done .line {
    animation: flash 1.4s ease-out;
  }

  .done .glow {
    animation: bloom 1.4s ease-out;
  }

  @keyframes spin {
    to {
      --edge-angle: 360deg;
    }
  }

  @keyframes flash {
    from {
      filter: brightness(2.2);
    }
  }

  @keyframes bloom {
    from {
      opacity: 1;
      padding: 14px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .edge {
      animation: none;
    }
  }
</style>
