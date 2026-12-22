<script lang="ts">
  import { onMount } from "svelte";
  import { chooseLanguage, locale, t, type Language } from "@/lib/i18n/index.svelte";
  import { readAutostart, writeAutostart } from "@/lib/ipc/autostart";
  import { openLogs } from "@/lib/ipc/client";
  import Segmented from "@/lib/ui/Segmented.svelte";
  import ShortcutsPanel from "./ShortcutsPanel.svelte";
  import StoragePanel from "./StoragePanel.svelte";
  import SwitchBlock from "./SwitchBlock.svelte";
  import UpdateButton from "./UpdateButton.svelte";

  let startsWithSystem = $state(false);
  let hasFailed = $state(false);

  const languages = $derived([
    { value: "auto", label: t("automatic") },
    { value: "es", label: "Español" },
    { value: "en", label: "English" },
  ]);

  onMount(async () => {
    startsWithSystem = await readAutostart().catch(() => false);
  });

  async function setAutostart(on: boolean): Promise<void> {
    hasFailed = false;
    startsWithSystem = on;
    startsWithSystem = await writeAutostart(on).catch(() => {
      hasFailed = true;
      return !on;
    });
  }
</script>

<div class="set-row">
  <span class="set-title">{t("language")}</span>
  <Segmented
    options={languages}
    value={locale.choice}
    label={t("language")}
    onchange={(value) => chooseLanguage(value as Language)}
  />
</div>
<SwitchBlock
  title={t("autostart")}
  hint={t("autostartHint")}
  checked={startsWithSystem}
  onchange={setAutostart}
/>
{#if hasFailed}
  <p class="set-note bad">{t("autostartFailed")}</p>
{/if}
<UpdateButton />
<ShortcutsPanel />
<StoragePanel />
<button type="button" class="set-button" onclick={() => openLogs()}>{t("openLogs")}</button>
