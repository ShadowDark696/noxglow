<script lang="ts">
  import Switch from "@/lib/ui/Switch.svelte";

  interface Props {
    title: string;
    hint: string;
    checked: boolean;
    onchange: (on: boolean) => void;
  }

  let { title, hint, checked, onchange }: Props = $props();
</script>

<div class="block">
  <div class="text">
    <b>{title}</b>
    <p>{hint}</p>
  </div>
  <Switch {checked} label={title} {onchange} />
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
