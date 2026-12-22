<script lang="ts">
  import type { MonitorInfo } from "@shared/contract";
  import { onMount } from "svelte";
  import { t } from "@/lib/i18n/index.svelte";
  import { getMonitors } from "@/lib/ipc/client";
  import Dropdown from "@/lib/ui/Dropdown.svelte";

  interface Props {
    label: string;
    value: string | null;
    onchange: (value: string | null) => void;
  }

  let { label, value, onchange }: Props = $props();

  let monitors = $state<MonitorInfo[]>([]);

  const options = $derived([
    { value: "", label: t("windowsMainScreen") },
    ...monitors.map((monitor) => ({ value: monitor.id, label: monitor.name })),
  ]);

  onMount(() => {
    getMonitors()
      .then((found) => {
        monitors = found;
      })
      .catch(() => undefined);
  });
</script>

<Dropdown {options} value={value ?? ""} {label} onchange={(raw) => onchange(raw || null)} />
