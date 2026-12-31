<script lang="ts">
  import type { IconName } from "$lib/icons";
  import type { Toast, ToastKind } from "$lib/types";
  import Icon from "./Icon.svelte";

  interface Props {
    toasts: Toast[];
    topOffset?: number;
    ondismiss: (id: number) => void;
  }

  let { toasts, topOffset = 72, ondismiss }: Props = $props();

  function iconFor(kind: ToastKind): IconName {
    if (kind === "success") return "check-circle";
    if (kind === "error") return "alert-circle";
    return "info";
  }
</script>

<div
  class="toast-region"
  style={`--toast-top:${topOffset}px`}
  aria-live="polite"
  aria-atomic="false"
>
  {#each toasts as toast (toast.id)}
    <div class="toast toast-{toast.kind}" role="status">
      <span class="toast-icon" aria-hidden="true">
        <Icon name={iconFor(toast.kind)} size={18} />
      </span>
      <span class="toast-message">{toast.message}</span>
      <button
        type="button"
        class="toast-close"
        aria-label="Закрыть уведомление"
        title="Закрыть"
        onclick={() => ondismiss(toast.id)}
      >
        <Icon name="x" size={14} />
      </button>
    </div>
  {/each}
</div>

<style>
  .toast-region {
    position: fixed;
    top: var(--toast-top, 72px);
    right: 18px;
    z-index: 3000;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 8px;
    pointer-events: none;
  }

  .toast {
    pointer-events: auto;
    display: flex;
    align-items: flex-start;
    gap: 9px;
    width: min(400px, calc(100vw - 36px));
    padding: 10px 8px 10px 12px;
    border-radius: 12px;
    border: 1px solid var(--border-strong);
    border-left-width: 3px;
    background: var(--surface-elevated);
    color: var(--text);
    box-shadow: var(--shadow-lg);
    animation: toast-in 0.2s cubic-bezier(0.2, 0.8, 0.2, 1);
  }

  .toast-success {
    border-left-color: var(--success);
  }

  .toast-error {
    border-left-color: var(--danger);
  }

  .toast-info {
    border-left-color: var(--info);
  }

  .toast-icon {
    display: inline-flex;
    margin-top: 1px;
    flex-shrink: 0;
  }

  .toast-success .toast-icon {
    color: var(--success);
  }

  .toast-error .toast-icon {
    color: var(--danger);
  }

  .toast-info .toast-icon {
    color: var(--info);
  }

  .toast-message {
    flex: 1;
    min-width: 0;
    font-size: 13px;
    line-height: 1.45;
    overflow-wrap: anywhere;
    user-select: text;
  }

  .toast-close {
    flex-shrink: 0;
    width: 24px;
    height: 24px;
    margin-top: -2px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 0;
    border-radius: 7px;
    background: transparent;
    color: var(--text-tertiary);
    transition:
      background 0.15s ease,
      color 0.15s ease;
  }

  .toast-close:hover {
    background: var(--hover);
    color: var(--text);
  }

  @keyframes toast-in {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.98);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }
</style>
