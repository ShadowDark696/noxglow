<script lang="ts">
  import { onMount } from "svelte";
  import { chooseLanguage, locale, t, type Language } from "@/lib/i18n/index.svelte";
  import { readAutostart, writeAutostart } from "@/lib/ipc/autostart";
  import Segmented from "@/lib/ui/Segmented.svelte";
  import SwitchBlock from "./SwitchBlock.svelte";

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

<div class="block">
  <b>{t("language")}</b>
  <Segmented
    options={languages}
    value={locale.choice}
    label={t("language")}
    onchange={(value) => chooseLanguage(value as Language)}
  />
</div>
<SwitchBlock
  title={t("autostart")}
  hint={hasFailed ? t("autostartFailed") : t("autostartHint")}
  checked={startsWithSystem}
  onchange={setAutostart}
/>

<style>
  .block {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 14px 16px;
    border-radius: 18px;
    background: rgba(255, 255, 255, 0.05);
  }

  b {
    font-size: 13.5px;
    font-weight: 650;
  }
</style>
