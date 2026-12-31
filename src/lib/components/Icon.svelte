<script lang="ts">
  import type { SVGAttributes } from "svelte/elements";
  import { ICONS, type IconName } from "$lib/icons";

  interface Props extends Omit<SVGAttributes<SVGSVGElement>, "name"> {
    name: IconName;
    size?: number;
    strokeWidth?: number;
  }

  let { name, size = 18, strokeWidth = 1.8, ...rest }: Props = $props();

  let iconShapes = $derived(ICONS[name]);
</script>

<svg
  {...rest}
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width={strokeWidth}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
  focusable="false"
>
  {#each iconShapes as shape}
    {#if shape.tag === "path"}
      <path {...shape.attrs} />
    {:else if shape.tag === "circle"}
      <circle {...shape.attrs} />
    {:else if shape.tag === "rect"}
      <rect {...shape.attrs} />
    {:else if shape.tag === "polygon"}
      <polygon {...shape.attrs} />
    {:else if shape.tag === "polyline"}
      <polyline {...shape.attrs} />
    {:else if shape.tag === "line"}
      <line {...shape.attrs} />
    {/if}
  {/each}
</svg>
