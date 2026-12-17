<script lang="ts">
  import type { MonitorInfo } from "@shared/contract";
  import { onMount } from "svelte";
  import { getMonitors } from "@/lib/ipc/client";
  import Dropdown from "@/lib/ui/Dropdown.svelte";
  import { t } from "@/lib/i18n/index.svelte";

  interface Props {
    label: string;
    hint?: string;
    value: string | null;
    onchange: (value: string | null) => void;
  }

  let { label, hint, value, onchange }: Props = $props();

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

<div class="display">
  <span class="title">
    {label}
    {#if hint}<small>{hint}</small>{/if}
  </span>
  <Dropdown {options} value={value ?? ""} {label} onchange={(raw) => onchange(raw || null)} />
</div>

<style>
  .display {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    min-height: 56px;
    padding: 10px 14px 10px 18px;
    border-radius: 18px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.07), rgba(255, 255, 255, 0.035));
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.08),
      inset 0 0 0 1px rgba(255, 255, 255, 0.05);
  }

  .title {
    display: grid;
    flex: 1;
    gap: 2px;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.01em;
  }

  .title small {
    font-size: 12px;
    font-weight: 500;
    color: rgba(255, 255, 255, 0.5);
  }
</style>
