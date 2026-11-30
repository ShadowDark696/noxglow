<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { setShareEdge, shareEdge } from "@/lib/stores/shareEdge.svelte";
  import Switch from "@/lib/ui/Switch.svelte";
</script>

<div class="block">
  <div class="text">
    <b>{t("shareEdge")}</b>
    <p>{t("shareEdgeHint")}</p>
  </div>
  <Switch checked={shareEdge.on} label={t("shareEdge")} onchange={setShareEdge} />
</div>

<style>
  .block {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 14px 16px;
    border-radius: 18px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.07), rgba(255, 255, 255, 0.035));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.08),
      inset 0 0 0 1px rgba(255, 255, 255, 0.05);
  }

  .text {
    display: grid;
    gap: 3px;
    min-width: 0;
  }

  b {
    font-size: 13.5px;
    font-weight: 650;
  }

  p {
    margin: 0;
    font-size: 12px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.62);
  }
</style>
