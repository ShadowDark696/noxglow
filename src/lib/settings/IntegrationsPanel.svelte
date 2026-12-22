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
    <article style:--k={order}>
      <header>
        <h3 class="set-head">{service.name}</h3>
        <span class="set-state" class:on={isReady}>
          {isReady ? account(service.id) || t("intConnected") : t("intNotConnected")}
        </span>
        <Switch
          checked={isOn}
          label={service.name}
          onchange={(value) => patchSettings("integrations", { [service.id]: value })}
        />
      </header>
      <p class="set-note">{service.does}</p>
      <div class="set-line">
        <button type="button" class="set-button" onclick={() => toggleGuide(service.id)}>
          {open === service.id ? t("close") : isReady ? t("intChange") : t("intConnect")}
        </button>
        {#if isReady}
          <button
            type="button"
            class="set-button"
            onclick={() => run(() => integrationForget(service.id), "")}
          >
            {t("intDisconnect")}
          </button>
        {/if}
      </div>
      {#if isOn && !isReady && open !== service.id}
        <p class="set-note warn">{t("intSwitchedOnWarn")}</p>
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
            <label class="set-field">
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
          <div class="set-line">
            <button type="button" class="set-button" disabled={busy} onclick={() => save(service.id)}>
              {t("intSave")}
            </button>
            {#if service.id === "lastfm"}
              <button type="button" class="set-button" disabled={busy || !keysSaved} onclick={signIn}>
                {t("intSignIn")}
              </button>
              <button type="button" class="set-button" disabled={busy || !keysSaved} onclick={finishLastfm}>
                {t("intAllowed")}
              </button>
            {/if}
          </div>
          {#if message}
            <p class="set-note">{message}</p>
          {/if}
        </div>
      {/if}
    </article>
  {/each}
</div>

<style>
  @keyframes card-in {
    from {
      opacity: 0;
      transform: translate3d(0, 10px, 0);
    }
  }

  article {
    display: grid;
    gap: 10px;
    padding: 18px 0 20px;
    animation: card-in 460ms var(--ease-out) both;
    animation-delay: calc(var(--k) * 45ms);
  }

  article + article {
    border-top: 1px solid var(--hairline);
  }

  header {
    display: flex;
    align-items: center;
    gap: 16px;
  }

  h3 {
    flex: 1;
    margin: 0;
  }

  .warn {
    color: #ffc58a;
  }

  .guide {
    display: grid;
    gap: 16px;
    margin-top: 6px;
    padding-left: 18px;
    border-left: 1px solid var(--moon-deep);
  }

  ol {
    display: grid;
    gap: 8px;
    margin: 0;
    padding-left: 18px;
    font-size: 13px;
    line-height: 1.5;
  }

  .link {
    padding: 0;
    border: 0;
    background: none;
    color: var(--moon-lit);
    font: inherit;
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }
</style>
