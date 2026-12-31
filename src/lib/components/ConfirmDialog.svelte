<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "./Icon.svelte";

  interface Props {
    title: string;
    message: string;
    confirmLabel?: string;
    cancelLabel?: string;
    danger?: boolean;
    pending?: boolean;
    onConfirm: () => void;
    onCancel: () => void;
  }

  let {
    title,
    message,
    confirmLabel = "Подтвердить",
    cancelLabel = "Отмена",
    danger = true,
    pending = false,
    onConfirm,
    onCancel,
  }: Props = $props();

  let dialogEl = $state<HTMLDivElement | undefined>(undefined);
  let cancelBtn = $state<HTMLButtonElement | undefined>(undefined);

  $effect(() => {
    const previous = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    return () => {
      document.body.style.overflow = previous;
    };
  });

  onMount(() => {
    cancelBtn?.focus();
  });

  function focusableElements(): HTMLElement[] {
    if (!dialogEl) return [];
    const selector =
      'button:not([disabled]), input:not([disabled]), textarea:not([disabled]), select:not([disabled]), a[href], [tabindex]:not([tabindex="-1"])';
    return Array.from(dialogEl.querySelectorAll<HTMLElement>(selector)).filter(
      (el) => el.offsetParent !== null || el === document.activeElement,
    );
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      if (pending) return;
      event.preventDefault();
      onCancel();
      return;
    }
    if (event.key !== "Tab") return;

    const nodes = focusableElements();
    if (nodes.length === 0) {
      event.preventDefault();
      dialogEl?.focus();
      return;
    }

    const first = nodes[0]!;
    const last = nodes[nodes.length - 1]!;
    const active = document.activeElement as HTMLElement | null;
    const index = active ? nodes.indexOf(active) : -1;

    if (event.shiftKey) {
      if (index <= 0) {
        event.preventDefault();
        last.focus();
      }
    } else if (index === -1 || index === nodes.length - 1) {
      event.preventDefault();
      first.focus();
    }
  }

  function handleBackdrop() {
    if (!pending) onCancel();
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="modal-root">
  <button
    type="button"
    class="modal-backdrop"
    tabindex="-1"
    aria-label="Закрыть диалог"
    disabled={pending}
    onclick={handleBackdrop}
  ></button>

  <div
    class="confirm-dialog"
    bind:this={dialogEl}
    role="alertdialog"
    aria-modal="true"
    aria-labelledby="confirm-dialog-title"
    aria-describedby="confirm-dialog-message"
    tabindex="-1"
  >
    <div class={["confirm-icon", { danger }]} aria-hidden="true">
      <Icon name="alert-triangle" size={24} />
    </div>
    <h2 id="confirm-dialog-title" class="confirm-title">{title}</h2>
    <p id="confirm-dialog-message" class="confirm-message">{message}</p>
    <div class="confirm-actions">
      <button
        type="button"
        class="btn secondary"
        bind:this={cancelBtn}
        onclick={onCancel}
        disabled={pending}
      >
        {cancelLabel}
      </button>
      <button
        type="button"
        class={["btn", "primary", { danger }]}
        onclick={onConfirm}
        disabled={pending}
      >
        {#if pending}
          <span class="spinner spinner-sm" aria-hidden="true"></span>
        {/if}
        {pending ? "Подождите…" : confirmLabel}
      </button>
    </div>
  </div>
</div>

<style>
  .modal-root {
    position: fixed;
    inset: 0;
    z-index: 1100;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 24px;
  }

  .modal-backdrop {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    padding: 0;
    border: 0;
    background: rgba(10, 16, 28, 0.5);
    backdrop-filter: blur(3px);
    cursor: pointer;
  }

  .modal-backdrop:disabled {
    cursor: default;
  }

  .confirm-dialog {
    position: relative;
    z-index: 1;
    width: min(430px, 100%);
    padding: 22px 22px 18px;
    border-radius: 18px;
    border: 1px solid var(--border-strong);
    background: var(--surface-elevated);
    box-shadow: var(--shadow-xl);
    animation: dialog-in 0.16s ease-out;
  }

  .confirm-icon {
    width: 46px;
    height: 46px;
    margin-bottom: 12px;
    display: grid;
    place-items: center;
    border-radius: 14px;
    background: var(--accent-soft);
    color: var(--accent-strong);
  }

  .confirm-icon.danger {
    background: var(--danger-soft);
    color: var(--danger);
  }

  .confirm-title {
    margin: 0 0 6px;
    font-family: var(--font-display);
    font-size: 18px;
    line-height: 1.3;
    font-weight: 700;
    letter-spacing: -0.015em;
    color: var(--text);
  }

  .confirm-message {
    margin: 0;
    font-size: 13.5px;
    line-height: 1.55;
    color: var(--text-secondary);
    overflow-wrap: anywhere;
  }

  .confirm-actions {
    display: flex;
    justify-content: flex-end;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 20px;
  }

  .btn {
    height: 36px;
    padding: 0 15px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    border-radius: 9px;
    border: 1px solid transparent;
    font-size: 13px;
    font-weight: 600;
    transition:
      background 0.15s ease,
      border-color 0.15s ease,
      color 0.15s ease,
      filter 0.15s ease;
  }

  .btn:disabled {
    opacity: 0.66;
  }

  .btn.secondary {
    background: var(--surface);
    border-color: var(--border-strong);
    color: var(--text);
  }

  .btn.secondary:hover:not(:disabled) {
    background: var(--hover);
  }

  .btn.primary {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
    box-shadow: 0 4px 10px rgba(37, 99, 235, 0.22);
  }

  .btn.primary:hover:not(:disabled) {
    background: var(--accent-hover);
    border-color: var(--accent-hover);
  }

  .btn.primary.danger {
    background: var(--danger);
    border-color: var(--danger);
    box-shadow: 0 4px 10px rgba(220, 38, 38, 0.2);
  }

  .btn.primary.danger:hover:not(:disabled) {
    background: var(--danger-hover);
    border-color: var(--danger-hover);
  }

  @keyframes dialog-in {
    from {
      opacity: 0;
      transform: translateY(6px) scale(0.98);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }
</style>
