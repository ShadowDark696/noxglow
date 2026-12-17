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
  import { t } from "@/lib/i18n/index.svelte";

  type Service = keyof IntegrationSettings;
  type Field = { id: string; label: string; placeholder: string };
  type Step = { text: string; link?: string; linkLabel?: string };

  const services = $derived<{ id: Service; name: string; does: string; steps: Step[]; fields: Field[] }[]>([
    {
      id: "discord",
      name: "Discord",
      does: t("intDiscordDoes"),
      steps: [
        {
          text: t("intDiscordStep1"),
          link: "https://discord.com/developers/applications",
          linkLabel: t("intDiscordStep1Link"),
        },
        { text: t("intDiscordStep2") },
        { text: t("intDiscordStep3") },
        { text: t("intDiscordStep4") },
      ],
      fields: [{ id: "appId", label: t("intAppId"), placeholder: "1234567890123456789" }],
    },
    {
      id: "lastfm",
      name: "Last.fm",
      does: t("intLastfmDoes"),
      steps: [
        {
          text: t("intLastfmStep1"),
          link: "https://www.last.fm/api/account/create",
          linkLabel: t("intLastfmStep1Link"),
        },
        { text: t("intLastfmStep2") },
        { text: t("intLastfmStep3") },
        { text: t("intLastfmStep4") },
      ],
      fields: [
        { id: "apiKey", label: t("intApiKey"), placeholder: t("intChars32") },
        { id: "apiSecret", label: t("intSharedSecret"), placeholder: t("intChars32") },
      ],
    },
    {
      id: "listenbrainz",
      name: "ListenBrainz",
      does: t("intLbDoes"),
      steps: [
        {
          text: t("intLbStep1"),
          link: "https://listenbrainz.org/settings/",
          linkLabel: t("intLbStep1Link"),
        },
        { text: t("intLbStep2") },
      ],
      fields: [
        { id: "token", label: t("intUserToken"), placeholder: "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx" },
      ],
    },
  ]);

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
    const done = id === "lastfm" ? t("intSavedSignIn") : t("intConnected");
    if (!(await run(() => integrationSave(id, values), done))) return;
    if (id === "lastfm") {
      keysSaved = true;
      return;
    }
    patchSettings("integrations", { [id]: true });
    open = null;
  }

  async function finishLastfm() {
    if (await run(lastfmLoginFinish, t("intConnected"))) {
      patchSettings("integrations", { lastfm: true });
      open = null;
    }
  }

  function signIn() {
    run(lastfmLoginStart, t("intAllowInBrowser"));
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
          {isReady ? account(service.id) || t("intConnected") : t("intNotConnected")}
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
          {open === service.id ? t("close") : isReady ? t("intChange") : t("intConnect")}
        </button>
        {#if isReady}
          <button
            type="button"
            class="pill ghost"
            onclick={() => run(() => integrationForget(service.id), "")}
          >
            {t("intDisconnect")}
          </button>
        {/if}
      </div>
      {#if isOn && !isReady && open !== service.id}
        <p class="warn">{t("intSwitchedOnWarn")}</p>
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
            <button type="button" class="pill" disabled={busy} onclick={() => save(service.id)}>
              {t("intSave")}
            </button>
            {#if service.id === "lastfm"}
              <button type="button" class="pill" disabled={busy || !keysSaved} onclick={signIn}>
                {t("intSignIn")}
              </button>
              <button type="button" class="pill" disabled={busy || !keysSaved} onclick={finishLastfm}>
                {t("intAllowed")}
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
