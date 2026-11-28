<script lang="ts">
  import type { IntegrationsReady, IntegrationSettings } from "@shared/contract";
  import { onMount } from "svelte";
  import {
    integrationForget,
    integrationSave,
    integrationsReady,
    lastfmLoginFinish,
    lastfmLoginStart,
    openWeb,
  } from "@/lib/ipc/client";
  import { patchSettings, settingsState } from "@/lib/stores/settings.svelte";
  import Switch from "@/lib/ui/Switch.svelte";

  type Service = keyof IntegrationSettings;
  type Field = { id: string; label: string; placeholder: string };
  type Step = { text: string; link?: string; linkLabel?: string };

  const services: { id: Service; name: string; does: string; steps: Step[]; fields: Field[] }[] = [
    {
      id: "discord",
      name: "Discord",
      does: "Shows the song as your Discord status (Listening to...) while the Discord desktop app is open on this PC.",
      steps: [
        {
          text: "Open the Discord Developer Portal and sign in with your Discord account.",
          link: "https://discord.com/developers/applications",
          linkLabel: "Open portal",
        },
        { text: "Press New Application, name it Noxglow (your friends will see that name) and accept." },
        { text: "In General Information, copy the Application ID (a long number) and paste it below." },
        { text: "Keep the Discord desktop app open. Your status updates within a few seconds." },
      ],
      fields: [{ id: "appId", label: "Application ID", placeholder: "1234567890123456789" }],
    },
    {
      id: "lastfm",
      name: "Last.fm",
      does: "Scrobbles every song you finish (half of it or 4 minutes) to your Last.fm profile and shows what is playing right now.",
      steps: [
        {
          text: "Create a free API account on last.fm (any name and description, leave Callback URL empty).",
          link: "https://www.last.fm/api/account/create",
          linkLabel: "Create API account",
        },
        { text: "Paste the API key and the Shared secret it gives you below and press Save." },
        { text: "Press Sign in: your browser opens last.fm, press Yes, allow access." },
        { text: "Come back here and press I allowed it." },
      ],
      fields: [
        { id: "apiKey", label: "API key", placeholder: "32 characters" },
        { id: "apiSecret", label: "Shared secret", placeholder: "32 characters" },
      ],
    },
    {
      id: "listenbrainz",
      name: "ListenBrainz",
      does: "Open source alternative to Last.fm. Sends your listens to listenbrainz.org.",
      steps: [
        {
          text: "Sign in on listenbrainz.org and open your settings page.",
          link: "https://listenbrainz.org/settings/",
          linkLabel: "Open settings",
        },
        { text: "Copy the User token, paste it below and press Save." },
      ],
      fields: [{ id: "token", label: "User token", placeholder: "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx" }],
    },
  ];

  let ready = $state<IntegrationsReady | null>(null);
  let open = $state<Service | null>(null);
  let values = $state<Record<string, string>>({});
  let busy = $state(false);
  let message = $state("");
  let keysSaved = $state(false);

  onMount(async () => {
    ready = await integrationsReady();
  });

  function account(id: Service) {
    if (!ready) return "";
    if (id === "lastfm") return ready.lastfmUser;
    if (id === "listenbrainz") return ready.listenbrainzUser;
    return "";
  }

  function toggleGuide(id: Service) {
    open = open === id ? null : id;
    values = {};
    message = "";
    keysSaved = false;
  }

  async function run(job: () => Promise<IntegrationsReady | void>, done: string) {
    busy = true;
    message = "";
    try {
      const result = await job();
      if (result) ready = result;
      message = done;
      return true;
    } catch (error) {
      message = (error as { message?: string }).message ?? String(error);
      return false;
    } finally {
      busy = false;
    }
  }

  async function save(id: Service) {
    const done = id === "lastfm" ? "Saved. Now press Sign in." : "Connected.";
    if (!(await run(() => integrationSave(id, values), done))) return;
    if (id === "lastfm") {
      keysSaved = true;
      return;
    }
    patchSettings("integrations", { [id]: true });
    open = null;
  }

  async function finishLastfm() {
    if (await run(lastfmLoginFinish, "Connected.")) {
      patchSettings("integrations", { lastfm: true });
      open = null;
    }
  }

  function signIn() {
    run(lastfmLoginStart, "Allow access in the browser, then press I allowed it.");
  }
</script>

<div class="list">
  {#each services as service, order (service.id)}
    {@const isOn = settingsState.current?.integrations[service.id] === true}
    {@const isReady = ready?.[service.id] === true}
    <article class="card" class:on={isOn} style:--k={order}>
      <header>
        <h3>{service.name}</h3>
        <span class="status" class:ready={isReady}>
          {isReady ? account(service.id) || "Connected" : "Not connected"}
        </span>
        <Switch
          checked={isOn}
          label={service.name}
          onchange={(value) => patchSettings("integrations", { [service.id]: value })}
        />
      </header>
      <p>{service.does}</p>
      <div class="actions">
        <button type="button" class="pill" onclick={() => toggleGuide(service.id)}>
          {open === service.id ? "Close" : isReady ? "Change" : "Connect"}
        </button>
        {#if isReady}
          <button
            type="button"
            class="pill ghost"
            onclick={() => run(() => integrationForget(service.id), "")}
          >
            Disconnect
          </button>
        {/if}
      </div>
      {#if isOn && !isReady && open !== service.id}
        <p class="warn">It is switched on but will not send anything until you connect it.</p>
      {/if}
      {#if open === service.id}
        <div class="guide">
          <ol>
            {#each service.steps as step, index (index)}
              <li>
                <span>{step.text}</span>
                {#if step.link}
                  <button type="button" class="link" onclick={() => openWeb(step.link ?? "")}>
                    {step.linkLabel}
                  </button>
                {/if}
              </li>
            {/each}
          </ol>
          {#each service.fields as input (input.id)}
            <label>
              <span>{input.label}</span>
              <input
                type="text"
                spellcheck="false"
                autocomplete="off"
                placeholder={input.placeholder}
                value={values[input.id] ?? ""}
                oninput={(event) => (values[input.id] = event.currentTarget.value)}
              />
            </label>
          {/each}
          <div class="actions">
            <button type="button" class="pill" disabled={busy} onclick={() => save(service.id)}>Save</button>
            {#if service.id === "lastfm"}
              <button type="button" class="pill" disabled={busy || !keysSaved} onclick={signIn}>
                Sign in
              </button>
              <button type="button" class="pill" disabled={busy || !keysSaved} onclick={finishLastfm}>
                I allowed it
              </button>
            {/if}
          </div>
          {#if message}
            <p class="note">{message}</p>
          {/if}
        </div>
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
    gap: 8px;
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

  .warn {
    color: #ffc58a;
  }

  .note {
    color: rgba(255, 255, 255, 0.88);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .pill,
  .link {
    padding: 6px 13px;
    border: 0;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.12);
    color: #fff;
    font: inherit;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
    transition: background 160ms var(--ease-out);
  }

  .pill:hover,
  .link:hover {
    background: rgba(255, 255, 255, 0.2);
  }

  .pill:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .ghost {
    background: transparent;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.16);
  }

  .link {
    margin-left: 6px;
    padding: 3px 10px;
    background: oklch(from var(--np-accent) 0.7 max(c, 0.12) h / 0.35);
  }

  .guide {
    display: grid;
    gap: 10px;
    padding: 12px;
    border-radius: 14px;
    background: rgba(0, 0, 0, 0.22);
  }

  ol {
    display: grid;
    gap: 7px;
    margin: 0;
    padding-left: 20px;
    font-size: 12.5px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.8);
  }

  label {
    display: grid;
    gap: 4px;
    font-size: 11.5px;
    font-weight: 700;
    color: rgba(255, 255, 255, 0.7);
  }

  input {
    padding: 8px 11px;
    border: 0;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.08);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.1);
    color: #fff;
    font: inherit;
    font-size: 13px;
    outline: none;
  }

  input:focus {
    box-shadow: inset 0 0 0 1px oklch(from var(--np-accent) 0.78 max(c, 0.14) h);
  }
</style>
