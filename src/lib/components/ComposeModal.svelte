<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { api, normalizeError } from "$lib/api";
  import {
    extractEmail,
    formatFileSize,
    makeReplySubject,
    senderDisplayName,
  } from "$lib/format";
  import type {
    MessageDetail,
    SendAttachmentInput,
    SendMessageInput,
    SendResult,
  } from "$lib/types";
  import Icon from "./Icon.svelte";

  interface Props {
    replyTo: MessageDetail | null;
    onClose: () => void;
    onSent: (result: SendResult) => void;
  }

  let { replyTo, onClose, onSent }: Props = $props();

  interface PendingAttachment {
    key: number;
    file: File;
    filename: string;
    mimeType: string;
    size: number;
  }

  // Snapshot the message being replied to when the modal opens. The modal is
  // mounted per compose session, so later prop changes must not overwrite edits.
  const initialReply = untrack(() => replyTo);
  const isReply = initialReply !== null;
  const replyMessageId = (initialReply?.messageIdHeader ?? "").trim();
  const replyReferencesRaw = (initialReply?.references ?? "").trim();
  const replyThreadId = (initialReply?.threadId ?? "").trim() || null;
  const initialTo = initialReply ? extractEmail(initialReply.from) : "";
  const initialSubject = initialReply ? makeReplySubject(initialReply.subject) : "";
  const replySubtitle = initialReply ? senderDisplayName(initialReply.from) : "";

  let to = $state(initialTo);
  let cc = $state("");
  let bcc = $state("");
  let subject = $state(initialSubject);
  let body = $state("");
  let showCcBcc = $state(false);
  let attachments = $state<PendingAttachment[]>([]);
  let error = $state<string | null>(null);
  let sending = $state(false);

  let attachmentSeq = 0;

  let dialogEl = $state<HTMLDivElement | undefined>(undefined);
  let toInput = $state<HTMLInputElement | undefined>(undefined);
  let fileInput = $state<HTMLInputElement | undefined>(undefined);

  let dialogTitle = $derived(isReply ? "Ответ на письмо" : "Новое письмо");

  $effect(() => {
    const previous = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    return () => {
      document.body.style.overflow = previous;
    };
  });

  onMount(() => {
    toInput?.focus();
    if (isReply && toInput) {
      const end = toInput.value.length;
      toInput.setSelectionRange(end, end);
    }
  });

  function clearErrorOnEdit() {
    if (error) error = null;
  }

  function focusableElements(): HTMLElement[] {
    if (!dialogEl) return [];
    const selector =
      'button:not([disabled]):not([tabindex="-1"]), input:not([disabled]):not([tabindex="-1"]), textarea:not([disabled]), select:not([disabled]), a[href], [tabindex]:not([tabindex="-1"])';
    return Array.from(dialogEl.querySelectorAll<HTMLElement>(selector)).filter(
      (el) => el.offsetParent !== null || el === document.activeElement,
    );
  }

  function trapFocus(event: KeyboardEvent) {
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

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      if (sending) return;
      event.preventDefault();
      onClose();
      return;
    }

    if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
      event.preventDefault();
      if (!sending) void handleSend();
      return;
    }

    if (event.key === "Tab") {
      trapFocus(event);
    }
  }

  function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    void handleSend();
  }

  function handleBackdrop() {
    if (!sending) onClose();
  }

  function openFilePicker() {
    if (!sending) fileInput?.click();
  }

  function handleFilePick(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const files = Array.from(input.files ?? []);
    if (files.length > 0) {
      const added: PendingAttachment[] = files.map((file) => ({
        key: ++attachmentSeq,
        file,
        filename: file.name || "файл",
        mimeType: file.type || "application/octet-stream",
        size: file.size,
      }));
      attachments = [...attachments, ...added];
    }
    input.value = "";
  }

  function removeAttachment(key: number) {
    if (sending) return;
    attachments = attachments.filter((attachment) => attachment.key !== key);
  }

  async function fileToBase64(file: File): Promise<string> {
    const buffer = await file.arrayBuffer();
    const bytes = new Uint8Array(buffer);
    const chunkSize = 0x8000; // 32 KiB chunks keep the argument list small.
    let binary = "";
    for (let offset = 0; offset < bytes.length; offset += chunkSize) {
      const chunk = bytes.subarray(offset, offset + chunkSize);
      binary += String.fromCharCode(...chunk);
    }
    return btoa(binary);
  }

  async function handleSend() {
    if (sending) return;
    error = null;

    const toValue = to.trim();
    const ccValue = cc.trim();
    const bccValue = bcc.trim();

    if (!toValue && !ccValue && !bccValue) {
      error =
        "Укажите хотя бы одного получателя в поле «Кому», «Копия» или «Скрытая копия».";
      toInput?.focus();
      return;
    }

    sending = true;
    try {
      const payloads: SendAttachmentInput[] = [];
      for (const attachment of attachments) {
        let dataBase64: string;
        try {
          dataBase64 = await fileToBase64(attachment.file);
        } catch {
          throw new Error(
            `Не удалось прочитать вложение «${attachment.filename}».`,
          );
        }
        payloads.push({
          filename: attachment.filename,
          mimeType: attachment.mimeType,
          dataBase64,
        });
      }

      const references = isReply
        ? replyReferencesRaw
          ? `${replyReferencesRaw} ${replyMessageId}`.trim()
          : replyMessageId || null
        : null;

      const input: SendMessageInput = {
        to: toValue,
        cc: ccValue,
        bcc: bccValue,
        subject: subject.trim(),
        body,
        threadId: isReply ? replyThreadId : null,
        inReplyTo: isReply ? replyMessageId || null : null,
        references,
        attachments: payloads,
      };

      const result = await api.sendMessage(input);
      sending = false;
      onSent(result);
    } catch (err) {
      sending = false;
      error = normalizeError(err);
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="modal-root">
  <button
    type="button"
    class="modal-backdrop"
    tabindex="-1"
    aria-label="Закрыть окно"
    disabled={sending}
    onclick={handleBackdrop}
  ></button>

  <div
    class="compose-dialog"
    bind:this={dialogEl}
    role="dialog"
    aria-modal="true"
    aria-labelledby="compose-title"
    tabindex="-1"
  >
    <header class="compose-header">
      <span class="compose-icon" aria-hidden="true">
        <Icon name={isReply ? "reply" : "pencil"} size={16} />
      </span>
      <div class="compose-heading">
        <h2 id="compose-title" class="compose-title">{dialogTitle}</h2>
        {#if isReply}
          <p class="compose-subtitle" title={initialReply?.from}>
            Кому: {replySubtitle}
          </p>
        {/if}
      </div>
      <button
        type="button"
        class="close-btn"
        aria-label="Закрыть окно"
        title="Закрыть"
        disabled={sending}
        onclick={() => onClose()}
      >
        <Icon name="x" size={18} />
      </button>
    </header>

    <form class="compose-form" onsubmit={handleSubmit} novalidate>
      {#if error}
        <div class="compose-error" role="alert">
          <Icon name="alert-circle" size={17} />
          <span>{error}</span>
        </div>
      {/if}

      <div class="compose-fields">
        <div class="field-row">
          <label class="field-label" for="compose-to">Кому</label>
          <input
            bind:this={toInput}
            id="compose-to"
            class="field-input"
            type="text"
            inputmode="email"
            autocomplete="off"
            spellcheck="false"
            placeholder="name@example.com"
            bind:value={to}
            readonly={sending}
            oninput={clearErrorOnEdit}
          />
          <button
            type="button"
            class="cc-toggle"
            aria-expanded={showCcBcc}
            aria-controls="compose-cc-fields"
            disabled={sending}
            onclick={() => (showCcBcc = !showCcBcc)}
          >
            {showCcBcc ? "Скрыть копии" : "Копия / Скрытая копия"}
            <span class={["chevron", { open: showCcBcc }]} aria-hidden="true">
              <Icon name="chevron-down" size={14} />
            </span>
          </button>
        </div>

        {#if showCcBcc}
          <div id="compose-cc-fields" class="cc-fields">
            <div class="field-row">
              <label class="field-label" for="compose-cc">Копия</label>
              <input
                id="compose-cc"
                class="field-input"
                type="text"
                inputmode="email"
                autocomplete="off"
                spellcheck="false"
                placeholder="cc@example.com"
                bind:value={cc}
                readonly={sending}
                oninput={clearErrorOnEdit}
              />
            </div>
            <div class="field-row">
              <label class="field-label" for="compose-bcc">Скрытая копия</label>
              <input
                id="compose-bcc"
                class="field-input"
                type="text"
                inputmode="email"
                autocomplete="off"
                spellcheck="false"
                placeholder="bcc@example.com"
                bind:value={bcc}
                readonly={sending}
                oninput={clearErrorOnEdit}
              />
            </div>
          </div>
        {/if}

        <div class="field-row">
          <label class="field-label" for="compose-subject">Тема</label>
          <input
            id="compose-subject"
            class="field-input"
            type="text"
            autocomplete="off"
            placeholder="Тема письма"
            bind:value={subject}
            readonly={sending}
            oninput={clearErrorOnEdit}
          />
        </div>

        <textarea
          class="compose-body"
          aria-label="Текст письма"
          placeholder="Напишите сообщение…"
          bind:value={body}
          readonly={sending}
          oninput={clearErrorOnEdit}
        ></textarea>

        {#if attachments.length > 0}
          <div class="attachments-block">
            <div class="attachments-label">
              Вложения <span>{attachments.length}</span>
            </div>
            <ul class="attachments-list">
              {#each attachments as attachment (attachment.key)}
                <li class="attachment-chip">
                  <span class="attachment-icon" aria-hidden="true">
                    <Icon name="file" size={16} />
                  </span>
                  <span class="attachment-info">
                    <span class="attachment-name" title={attachment.filename}>
                      {attachment.filename}
                    </span>
                    <span class="attachment-size">
                      {formatFileSize(attachment.size)}
                    </span>
                  </span>
                  <button
                    type="button"
                    class="remove-attachment"
                    aria-label={`Убрать вложение ${attachment.filename}`}
                    title="Убрать вложение"
                    disabled={sending}
                    onclick={() => removeAttachment(attachment.key)}
                  >
                    <Icon name="x" size={15} />
                  </button>
                </li>
              {/each}
            </ul>
          </div>
        {/if}
      </div>

      <footer class="compose-footer">
        <input
          bind:this={fileInput}
          type="file"
          multiple
          hidden
          onchange={handleFilePick}
        />
        <button
          type="button"
          class="attach-btn"
          onclick={openFilePicker}
          disabled={sending}
          title="Прикрепить файлы"
        >
          <Icon name="paperclip" size={16} />
          <span>Прикрепить</span>
        </button>
        <span class="compose-hint">Ctrl+Enter — отправить</span>

        <div class="footer-actions">
          <button
            type="button"
            class="btn secondary"
            onclick={() => onClose()}
            disabled={sending}
          >
            Отмена
          </button>
          <button type="submit" class="btn primary" disabled={sending}>
            {#if sending}
              <span class="spinner spinner-sm" aria-hidden="true"></span>
              Отправка…
            {:else}
              <Icon name="send" size={15} />
              Отправить
            {/if}
          </button>
        </div>
      </footer>
    </form>
  </div>
</div>

<style>
  .modal-root {
    position: fixed;
    inset: 0;
    z-index: 1000;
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

  .compose-dialog {
    position: relative;
    z-index: 1;
    width: min(720px, 100%);
    max-height: calc(100vh - 48px);
    max-height: calc(100dvh - 48px);
    display: flex;
    flex-direction: column;
    border-radius: 16px;
    border: 1px solid var(--border-strong);
    background: var(--surface-elevated);
    box-shadow: var(--shadow-xl);
    overflow: hidden;
    animation: dialog-in 0.16s ease-out;
  }

  .compose-header {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 12px 12px 12px 18px;
    border-bottom: 1px solid var(--border);
    background: var(--surface-elevated);
  }

  .compose-icon {
    width: 32px;
    height: 32px;
    flex-shrink: 0;
    display: grid;
    place-items: center;
    border-radius: 9px;
    background: var(--accent-soft);
    color: var(--accent-strong);
  }

  .compose-heading {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .compose-title {
    margin: 0;
    font-family: var(--font-display);
    font-size: 15px;
    font-weight: 700;
    line-height: 1.3;
    letter-spacing: -0.01em;
    color: var(--text);
  }

  .compose-subtitle {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.35;
    color: var(--text-tertiary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .close-btn {
    flex-shrink: 0;
    width: 32px;
    height: 32px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 0;
    border-radius: 9px;
    background: transparent;
    color: var(--text-tertiary);
    transition:
      background 0.15s ease,
      color 0.15s ease;
  }

  .close-btn:hover:not(:disabled) {
    background: var(--hover);
    color: var(--text);
  }

  .close-btn:disabled {
    opacity: 0.5;
  }

  .compose-form {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }

  .compose-error {
    flex-shrink: 0;
    display: flex;
    align-items: flex-start;
    gap: 8px;
    margin: 12px 20px 0;
    padding: 9px 11px;
    border-radius: 10px;
    border: 1px solid var(--danger-border);
    background: var(--danger-soft);
    color: var(--danger-text);
    font-size: 12.5px;
    line-height: 1.45;
    overflow-wrap: anywhere;
  }

  .compose-error :global(svg) {
    flex-shrink: 0;
    margin-top: 1px;
  }

  .compose-fields {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 2px 20px 0;
  }

  .field-row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 44px;
    border-bottom: 1px solid var(--border);
  }

  .field-label {
    flex: 0 0 94px;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text-secondary);
    white-space: nowrap;
  }

  .field-input {
    flex: 1;
    min-width: 0;
    height: 40px;
    padding: 0 2px;
    border: 0;
    background: transparent;
    color: var(--text);
    font-size: 13.5px;
  }

  .field-input:focus-visible {
    outline-offset: -2px;
    border-radius: 5px;
  }

  .cc-toggle {
    flex-shrink: 0;
    height: 30px;
    padding: 0 6px;
    display: inline-flex;
    align-items: center;
    gap: 3px;
    border: 0;
    border-radius: 7px;
    background: transparent;
    color: var(--accent-strong);
    font-size: 11.5px;
    font-weight: 600;
    white-space: nowrap;
    transition: background 0.15s ease;
  }

  .cc-toggle:hover:not(:disabled) {
    background: var(--accent-soft);
  }

  .cc-toggle:disabled {
    opacity: 0.55;
  }

  .chevron {
    display: inline-flex;
    transition: transform 0.15s ease;
  }

  .chevron.open {
    transform: rotate(180deg);
  }

  .compose-body {
    display: block;
    width: 100%;
    min-height: 190px;
    height: clamp(190px, 30vh, 300px);
    padding: 13px 2px 14px;
    border: 0;
    background: transparent;
    color: var(--text);
    font-size: 13.5px;
    line-height: 1.62;
    resize: none;
  }

  .compose-body:focus-visible {
    outline-offset: -2px;
    border-radius: 6px;
  }

  .attachments-block {
    padding: 2px 0 14px;
  }

  .attachments-label {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 7px;
    font-size: 10.5px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--text-tertiary);
  }

  .attachments-label span {
    padding: 0 5px;
    border-radius: 999px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    font-size: 10px;
    line-height: 1.5;
    letter-spacing: 0;
  }

  .attachments-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .attachment-chip {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 7px 7px 7px 9px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: var(--surface-2);
    min-width: 0;
  }

  .attachment-icon {
    width: 28px;
    height: 28px;
    flex-shrink: 0;
    display: grid;
    place-items: center;
    border-radius: 8px;
    background: var(--accent-soft);
    color: var(--accent-strong);
  }

  .attachment-info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 0;
  }

  .attachment-name {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .attachment-size {
    font-size: 11px;
    color: var(--text-tertiary);
  }

  .remove-attachment {
    flex-shrink: 0;
    width: 26px;
    height: 26px;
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

  .remove-attachment:hover:not(:disabled) {
    background: var(--danger-soft);
    color: var(--danger);
  }

  .remove-attachment:disabled {
    opacity: 0.5;
  }

  .compose-footer {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    padding: 11px 18px 11px 20px;
    border-top: 1px solid var(--border);
    background: var(--surface-elevated);
  }

  .attach-btn {
    height: 34px;
    padding: 0 10px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    border: 1px solid transparent;
    border-radius: 9px;
    background: transparent;
    color: var(--accent-strong);
    font-size: 12.5px;
    font-weight: 650;
    white-space: nowrap;
    transition: background 0.15s ease;
  }

  .attach-btn:hover:not(:disabled) {
    background: var(--accent-soft);
  }

  .attach-btn:disabled {
    opacity: 0.55;
  }

  .compose-hint {
    margin-right: auto;
    font-size: 11.5px;
    color: var(--text-tertiary);
    white-space: nowrap;
  }

  .footer-actions {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .btn {
    height: 36px;
    padding: 0 14px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    border-radius: 9px;
    border: 1px solid transparent;
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
    transition:
      background 0.15s ease,
      border-color 0.15s ease,
      color 0.15s ease;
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
    padding: 0 16px;
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
    box-shadow: 0 4px 10px rgba(37, 99, 235, 0.22);
  }

  .btn.primary:hover:not(:disabled) {
    background: var(--accent-hover);
    border-color: var(--accent-hover);
  }

  @keyframes dialog-in {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.985);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  @media (max-width: 560px) {
    .modal-root {
      padding: 12px;
    }

    .compose-dialog {
      max-height: calc(100vh - 24px);
      max-height: calc(100dvh - 24px);
    }

    .compose-fields {
      padding-left: 14px;
      padding-right: 14px;
    }

    .compose-hint {
      display: none;
    }
  }
</style>
