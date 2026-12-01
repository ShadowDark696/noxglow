<script lang="ts">
  import { t } from "@/lib/i18n/index.svelte";
  import { setShareEdge, shareEdge } from "@/lib/stores/shareEdge.svelte";
  import SwitchBlock from "./SwitchBlock.svelte";
</script>

<SwitchBlock
  title={t("shareEdge")}
  hint={t("shareEdgeHint")}
  checked={shareEdge.on}
  onchange={setShareEdge}
/>
