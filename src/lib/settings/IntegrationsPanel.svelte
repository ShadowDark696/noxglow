<script lang="ts">
  import type { IntegrationsReady, IntegrationSettings } from "@shared/contract";
  import { onMount } from "svelte";
  import { integrationsReady } from "@/lib/ipc/client";
  import { patchSettings, settingsState } from "@/lib/stores/settings.svelte";
  import Switch from "@/lib/ui/Switch.svelte";

  type Service = keyof IntegrationSettings;

  const services: { id: Service; name: string; does: string; setup: string }[] = [
    {
      id: "lastfm",
      name: "Last.fm",
      does: "Scrobbles every song you finish (half of it or 4 minutes) to your Last.fm profile and shows what is playing right now.",
      setup:
        "Create an API account at last.fm/api, then set NOXGLOW_LASTFM_API_KEY, NOXGLOW_LASTFM_API_SECRET and NOXGLOW_LASTFM_SESSION as environment variables and restart Noxglow. In-app sign in is not built yet.",
    },
    {
      id: "listenbrainz",
      name: "ListenBrainz",
      does: "Open source alternative to Last.fm. Sends your listens to listenbrainz.org.",
      setup:
        "Copy your user token from listenbrainz.org/settings, save it as the NOXGLOW_LISTENBRAINZ_TOKEN environment variable and restart Noxglow.",
    },
    {
      id: "discord",
      name: "Discord",
      does: "Shows the song as your Discord status (Listening to...) while the Discord desktop app is open on this PC.",
      setup:
        "Needs a Discord application ID in the NOXGLOW_DISCORD_APP_ID environment variable and the Discord desktop app running.",
    },
  ];

  let ready = $state<IntegrationsReady | null>(null);

  onMount(async () => {
    ready = await integrationsReady();
  });
</script>

<div class="list">
  {#each services as service, order (service.id)}
    {@const isOn = settingsState.current?.integrations[service.id] === true}
    {@const isReady = ready?.[service.id] === true}
    <article class="card" class:on={isOn} style:--k={order}>
      <header>
        <h3>{service.name}</h3>
        <span class="status" class:ready={isReady}>{isReady ? "Ready" : "Needs setup"}</span>
        <Switch
          checked={isOn}
          label={service.name}
          onchange={(value) => patchSettings("integrations", { [service.id]: value })}
        />
      </header>
      <p>{service.does}</p>
      {#if !isReady}
        <p class="setup"><strong>How to connect:</strong> {service.setup}</p>
      {/if}
      {#if isOn && !isReady}
        <p class="warn">It is switched on but will not send anything until the setup above is done.</p>
      {/if}
    </article>
  {/each}
</div>

<style>
  .list {
    display: grid;
    gap: 8px;
  }

  .card {
    display: grid;
    gap: 6px;
    padding: 14px 16px;
    border-radius: 18px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.07), rgba(255, 255, 255, 0.035));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.08),
      inset 0 0 0 1px rgba(255, 255, 255, 0.05);
    animation: card-in 460ms var(--ease-out) both;
    animation-delay: calc(var(--k) * 45ms);
  }

  .card.on {
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.1),
      inset 3px 0 0 oklch(from var(--np-accent) 0.78 max(c, 0.14) h);
  }

  @keyframes card-in {
    from {
      opacity: 0;
      transform: translate3d(0, 10px, 0);
    }
  }

  header {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  h3 {
    flex: 1;
    margin: 0;
    font-size: 15px;
    font-weight: 700;
  }

  .status {
    padding: 3px 9px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.1);
    font-size: 11px;
    font-weight: 700;
    color: rgba(255, 255, 255, 0.7);
  }

  .status.ready {
    background: oklch(from var(--np-accent) 0.7 max(c, 0.12) h / 0.4);
    color: #fff;
  }

  p {
    margin: 0;
    font-size: 12.5px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.68);
  }

  .setup {
    color: rgba(255, 255, 255, 0.56);
  }

  .setup strong {
    color: rgba(255, 255, 255, 0.8);
  }

  .warn {
    color: #ffc58a;
  }
</style>
