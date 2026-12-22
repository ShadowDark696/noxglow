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

<div class="set-row">
  <span class="set-title">
    {title}
    <small>{hint}</small>
  </span>
  <Switch {checked} label={title} {onchange} />
</div>
