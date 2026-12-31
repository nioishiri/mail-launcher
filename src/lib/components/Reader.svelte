<script lang="ts">
  import {
    avatarColor,
    buildEmailSrcdoc,
    formatFileSize,
    formatFullDate,
    initialsFor,
    labelColor,
    labelDisplayName,
    messageIsoDate,
    parseAddress,
  } from "$lib/format";
  import type { AttachmentMeta, Label, MessageDetail } from "$lib/types";
  import Icon from "./Icon.svelte";

  interface Props {
    detail: MessageDetail | null;
    loading: boolean;
    error: string | null;
    pending: Record<string, boolean>;
    userLabels: Label[];
    onRetry: () => void;
    onArchive: (detail: MessageDetail) => void;
    onTrash: (detail: MessageDetail) => void;
    onStar: (detail: MessageDetail) => void;
    onToggleUnread: (detail: MessageDetail) => void;
    onToggleLabel: (detail: MessageDetail, labelId: string, add: boolean) => void;
    onReply: (detail: MessageDetail) => void;
    onSaveAttachment: (detail: MessageDetail, attachment: AttachmentMeta) => void;
  }

  let {
    detail,
    loading,
    error,
    pending,
    userLabels,
    onRetry,
    onArchive,
    onTrash,
    onStar,
    onToggleUnread,
    onToggleLabel,
    onReply,
    onSaveAttachment,
  }: Props = $props();

  let labelsMenuEl = $state<HTMLDivElement | undefined>(undefined);
  let labelsOpen = $state(false);
  let labelsForId = $state<string | null>(null);

  let menuOpen = $derived(
    labelsOpen && detail !== null && labelsForId === detail.id,
  );

  let sender = $derived.by(() => {
    if (!detail) return { name: "Неизвестный отправитель", email: "" };
    const parsed = parseAddress(detail.from);
    const name = parsed.name || parsed.email || "Неизвестный отправитель";
    const email = parsed.email && parsed.email !== name ? parsed.email : "";
    return { name, email };
  });

  let senderAvatar = $derived(avatarColor(detail?.from || detail?.id || "unknown"));
  let senderInitials = $derived(initialsFor(detail?.from || "?"));
  let subjectText = $derived(detail?.subject?.trim() || "(без темы)");
  let dateLabel = $derived(
    detail ? formatFullDate(detail.internalDate, detail.date) : "",
  );
  let isoDate = $derived(
    detail ? messageIsoDate(detail.internalDate, detail.date) : undefined,
  );
  let bodyHtmlDoc = $derived.by(() => {
    const html = detail?.bodyHtml ?? "";
    return html.trim().length > 0 ? buildEmailSrcdoc(html) : "";
  });
  let hasPlainBody = $derived((detail?.bodyText ?? "").trim().length > 0);
  let attachments = $derived(detail?.attachments ?? []);
  let hasUserLabelsApplied = $derived.by(() => {
    if (!detail) return false;
    const ids = detail.labelIds ?? [];
    return userLabels.some((label) => ids.includes(label.id));
  });

  function isPending(key: string): boolean {
    return pending[key] === true;
  }

  function hasLabel(message: MessageDetail, labelId: string): boolean {
    return (message.labelIds ?? []).includes(labelId);
  }

  function readActionLabel(unread: boolean): string {
    return unread ? "Отметить прочитанным" : "Отметить непрочитанным";
  }

  function toggleLabelsMenu() {
    if (!detail) return;
    if (menuOpen) {
      labelsOpen = false;
    } else {
      labelsForId = detail.id;
      labelsOpen = true;
    }
  }

  function handleWindowClick(event: MouseEvent) {
    if (!menuOpen) return;
    const target = event.target;
    if (labelsMenuEl && target instanceof Node && labelsMenuEl.contains(target)) {
      return;
    }
    labelsOpen = false;
  }

  function handleWindowKeydown(event: KeyboardEvent) {
    if (event.key !== "Escape" || !menuOpen) return;
    // Let an open modal dialog handle Escape first.
    if (document.querySelector('[aria-modal="true"]')) return;
    labelsOpen = false;
  }
</script>

<svelte:window onclick={handleWindowClick} onkeydown={handleWindowKeydown} />

{#snippet labelOption(message: MessageDetail, label: Label)}
  <label
    class={[
      "label-option",
      { busy: isPending(`label:${message.id}:${label.id}`) },
    ]}
  >
    <input
      type="checkbox"
      checked={hasLabel(message, label.id)}
      disabled={isPending(`label:${message.id}:${label.id}`)}
      onchange={(event) =>
        onToggleLabel(message, label.id, event.currentTarget.checked)}
    />
    <span
      class="label-dot"
      style={`--dot:${labelColor(label.id || labelDisplayName(label))}`}
      aria-hidden="true"
    ></span>
    <span class="label-option-name" title={labelDisplayName(label)}>
      {labelDisplayName(label)}
    </span>
    {#if isPending(`label:${message.id}:${label.id}`)}
      <span class="mini-spinner" aria-hidden="true"></span>
    {/if}
  </label>
{/snippet}

{#snippet attachmentCard(message: MessageDetail, attachment: AttachmentMeta)}
  <li class="attachment-card">
    <span class="attachment-icon" aria-hidden="true">
      <Icon name="file" size={18} />
    </span>
    <span class="attachment-info">
      <span class="attachment-name" title={attachment.filename || "Вложение"}>
        {attachment.filename || "Вложение"}
      </span>
      <span class="attachment-size">{formatFileSize(attachment.size)}</span>
    </span>
    <button
      type="button"
      class="download-btn"
      aria-label={`Скачать ${attachment.filename || "Вложение"}`}
      title={`Скачать ${attachment.filename || "Вложение"}`}
      disabled={isPending(`attach:${message.id}:${attachment.id}`)}
      onclick={() => onSaveAttachment(message, attachment)}
    >
      {#if isPending(`attach:${message.id}:${attachment.id}`)}
        <span class="spinner spinner-sm" aria-hidden="true"></span>
        <span>Сохранение…</span>
      {:else}
        <Icon name="download" size={15} />
        <span>Скачать</span>
      {/if}
    </button>
  </li>
{/snippet}

{#snippet messagePanel(message: MessageDetail)}
  <header class="reader-header">
    <h2 class="reader-subject" title={subjectText}>{subjectText}</h2>

    <div class="reader-meta">
      <span
        class="avatar reader-avatar"
        style={`--avatar-bg:${senderAvatar.bg};--avatar-fg:${senderAvatar.fg}`}
        aria-hidden="true"
      >
        {senderInitials}
      </span>

      <div class="reader-who">
        <div class="reader-from-line">
          <span class="reader-from-name" title={message.from || sender.name}>
            {sender.name}
          </span>
          {#if sender.email}
            <span class="reader-from-email" title={message.from}>
              &lt;{sender.email}&gt;
            </span>
          {/if}
        </div>

        <div class="reader-recipients">
          <span
            class="recipient-line"
            title={message.to || "Получатели не указаны"}
          >
            Кому: {message.to || "—"}
          </span>
          {#if message.cc?.trim()}
            <span class="recipient-line" title={message.cc}>
              Копия: {message.cc}
            </span>
          {/if}
          {#if message.bcc?.trim()}
            <span class="recipient-line" title={message.bcc}>
              Скрытая копия: {message.bcc}
            </span>
          {/if}
        </div>
      </div>

      <time class="reader-date" datetime={isoDate} title={dateLabel}>
        {dateLabel}
      </time>
    </div>

    <div class="reader-toolbar" role="toolbar" aria-label="Действия с письмом">
      <button
        type="button"
        class="icon-btn danger"
        aria-label="Архивировать письмо"
        title="Архивировать"
        disabled={isPending(`archive:${message.id}`)}
        onclick={() => onArchive(message)}
      >
        {#if isPending(`archive:${message.id}`)}
          <span class="spinner spinner-sm" aria-hidden="true"></span>
        {:else}
          <Icon name="archive" size={18} />
        {/if}
      </button>

      <button
        type="button"
        class="icon-btn danger"
        aria-label="Переместить письмо в корзину"
        title="В корзину"
        disabled={isPending(`trash:${message.id}`)}
        onclick={() => onTrash(message)}
      >
        {#if isPending(`trash:${message.id}`)}
          <span class="spinner spinner-sm" aria-hidden="true"></span>
        {:else}
          <Icon name="trash" size={18} />
        {/if}
      </button>

      <button
        type="button"
        class={["icon-btn", { active: message.isStarred }]}
        aria-label={message.isStarred ? "Снять пометку" : "Пометить письмо"}
        title={message.isStarred ? "Снять пометку" : "Пометить"}
        aria-pressed={message.isStarred}
        disabled={isPending(`star:${message.id}`)}
        onclick={() => onStar(message)}
      >
        {#if isPending(`star:${message.id}`)}
          <span class="spinner spinner-sm" aria-hidden="true"></span>
        {:else}
          <Icon name={message.isStarred ? "star-filled" : "star"} size={18} />
        {/if}
      </button>

      <button
        type="button"
        class="icon-btn"
        aria-label={readActionLabel(message.isUnread)}
        title={readActionLabel(message.isUnread)}
        disabled={isPending(`read:${message.id}`)}
        onclick={() => onToggleUnread(message)}
      >
        {#if isPending(`read:${message.id}`)}
          <span class="spinner spinner-sm" aria-hidden="true"></span>
        {:else}
          <Icon name={message.isUnread ? "mail-open" : "mail"} size={18} />
        {/if}
      </button>

      <div class="labels-wrap" bind:this={labelsMenuEl}>
        <button
          type="button"
          class={[
            "icon-btn",
            "toolbar-btn",
            "with-text",
            { "has-labels": hasUserLabelsApplied },
          ]}
          aria-label="Изменить метки письма"
          title="Метки"
          aria-expanded={menuOpen}
          aria-controls={menuOpen ? "reader-labels-popover" : undefined}
          onclick={toggleLabelsMenu}
        >
          <Icon name="tag" size={18} />
          <span class="toolbar-text">Метки</span>
        </button>

        {#if menuOpen}
          <div id="reader-labels-popover" class="labels-popover">
            <div class="popover-title">Метки письма</div>
            {#if userLabels.length === 0}
              <p class="popover-empty">
                Пользовательских меток пока нет. Создайте их в Gmail — они
                появятся здесь.
              </p>
            {:else}
              <div
                class="label-options"
                role="group"
                aria-label="Пользовательские метки"
              >
                {#each userLabels as label (label.id)}
                  {@render labelOption(message, label)}
                {/each}
              </div>
            {/if}
          </div>
        {/if}
      </div>

      <div class="toolbar-spacer"></div>

      <button
        type="button"
        class="reply-btn"
        aria-label="Ответить на письмо"
        title="Ответить"
        onclick={() => onReply(message)}
      >
        <Icon name="reply" size={16} />
        <span>Ответить</span>
      </button>
    </div>
  </header>

  <div class="reader-scroll">
    <div class="reader-body">
      {#if bodyHtmlDoc}
        <div class="email-frame-shell">
          <iframe
            class="email-frame"
            title={`Содержимое письма: ${subjectText}`}
            sandbox=""
            srcdoc={bodyHtmlDoc}
            referrerpolicy="no-referrer"
          ></iframe>
        </div>
      {:else if hasPlainBody}
        <div class="email-text">
          <pre>{message.bodyText}</pre>
        </div>
      {:else}
        <div class="no-body">
          <span class="no-body-icon" aria-hidden="true">
            <Icon name="mail" size={21} />
          </span>
          <span>В этом письме нет текстового содержимого.</span>
        </div>
      {/if}

      {#if attachments.length > 0}
        <section class="attachments" aria-label="Вложения">
          <h3 class="attachments-head">
            <span class="attachments-head-icon" aria-hidden="true">
              <Icon name="paperclip" size={15} />
            </span>
            <span>Вложения</span>
            <span class="attachments-count">{attachments.length}</span>
          </h3>

          <ul class="attachments-list">
            {#each attachments as attachment (attachment.id)}
              {@render attachmentCard(message, attachment)}
            {/each}
          </ul>
        </section>
      {/if}
    </div>
  </div>
{/snippet}

<section class="reader-pane" aria-label="Просмотр письма" aria-busy={loading}>
  {#if loading}
    <div class="reader-skeleton" aria-hidden="true">
      <div class="sk-line sk-subject-lg"></div>
      <div class="sk-line sk-subject-sm"></div>
      <div class="sk-meta">
        <span class="sk-avatar"></span>
        <div class="sk-meta-lines">
          <span class="sk-line sk-w1"></span>
          <span class="sk-line sk-w2"></span>
        </div>
      </div>
      <div class="sk-toolbar">
        <span></span><span></span><span></span><span></span><span></span>
      </div>
      <div class="sk-body"></div>
    </div>
    <span class="sr-only" role="status">Загрузка письма…</span>
  {:else if error}
    <div class="reader-state" role="alert">
      <div class="state-art error-art" aria-hidden="true">
        <Icon name="alert-triangle" size={30} />
      </div>
      <h2 class="state-title">Не удалось открыть письмо</h2>
      <p class="state-text error-text">{error}</p>
      <button type="button" class="state-btn primary" onclick={onRetry}>
        <Icon name="refresh" size={15} />
        Повторить
      </button>
    </div>
  {:else if detail}
    {@render messagePanel(detail)}
  {:else}
    <div class="reader-state">
      <div class="empty-art" aria-hidden="true">
        <span class="empty-ring ring-one"></span>
        <span class="empty-ring ring-two"></span>
        <span class="empty-icon">
          <Icon name="mail-open" size={36} strokeWidth={1.5} />
        </span>
      </div>
      <h2 class="state-title">Выберите письмо</h2>
      <p class="state-text">
        Здесь появится содержимое письма. Отвечайте, архивируйте и управляйте
        метками, не переключая окно.
      </p>
    </div>
  {/if}
</section>

<style>
  .reader-pane {
    position: relative;
    flex: 1 1 0;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: var(--surface);
  }

  /* ---------- Header ---------- */

  .reader-header {
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    gap: 11px;
    padding: 17px 22px 12px;
    border-bottom: 1px solid var(--border);
    background: var(--surface);
  }

  .reader-subject {
    margin: 0;
    font-family: var(--font-display);
    font-size: 19px;
    line-height: 1.3;
    font-weight: 700;
    letter-spacing: -0.02em;
    color: var(--text);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    overflow-wrap: anywhere;
  }

  .reader-meta {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    min-width: 0;
  }

  .avatar {
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: var(--avatar-bg);
    color: var(--avatar-fg);
    font-weight: 700;
    letter-spacing: 0.02em;
  }

  .reader-avatar {
    width: 38px;
    height: 38px;
    flex-shrink: 0;
    font-size: 13px;
  }

  .reader-who {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .reader-from-line {
    display: flex;
    align-items: baseline;
    gap: 6px;
    min-width: 0;
    font-size: 13.5px;
    line-height: 1.35;
    white-space: nowrap;
    overflow: hidden;
  }

  .reader-from-name {
    flex: 0 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 700;
    color: var(--text);
  }

  .reader-from-email {
    flex: 0 1 auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12px;
    color: var(--text-tertiary);
  }

  .reader-recipients {
    display: flex;
    flex-direction: column;
    gap: 1px;
    min-width: 0;
    font-size: 11.5px;
    line-height: 1.45;
    color: var(--text-tertiary);
  }

  .recipient-line {
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    user-select: text;
  }

  .reader-date {
    flex-shrink: 0;
    padding-top: 2px;
    font-size: 11.5px;
    line-height: 1.4;
    color: var(--text-tertiary);
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }

  .reader-toolbar {
    display: flex;
    align-items: center;
    gap: 3px;
    flex-wrap: wrap;
    margin-top: 1px;
  }

  .icon-btn {
    flex-shrink: 0;
    width: 34px;
    height: 34px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 9px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-secondary);
    transition:
      background 0.15s ease,
      color 0.15s ease,
      border-color 0.15s ease;
  }

  .icon-btn:hover:not(:disabled) {
    background: var(--hover);
    color: var(--text);
  }

  .icon-btn:disabled {
    opacity: 0.55;
  }

  .icon-btn.danger:hover:not(:disabled) {
    background: var(--danger-soft);
    color: var(--danger);
  }

  .icon-btn.active {
    color: var(--star);
  }

  .icon-btn.active:hover:not(:disabled) {
    color: var(--star);
  }

  .toolbar-btn.with-text {
    width: auto;
    padding: 0 10px;
    gap: 6px;
    font-size: 12.5px;
    font-weight: 600;
  }

  .toolbar-btn.has-labels {
    color: var(--accent-strong);
    background: var(--accent-soft);
  }

  .toolbar-btn.has-labels:hover:not(:disabled) {
    color: var(--accent-strong);
    background: var(--accent-soft-strong);
  }

  .toolbar-spacer {
    flex: 1 1 8px;
    min-width: 2px;
  }

  .reply-btn {
    flex-shrink: 0;
    height: 34px;
    padding: 0 13px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border-radius: 9px;
    border: 1px solid transparent;
    background: var(--accent-soft);
    color: var(--accent-strong);
    font-size: 12.5px;
    font-weight: 650;
    white-space: nowrap;
    transition: background 0.15s ease;
  }

  .reply-btn:hover {
    background: var(--accent-soft-strong);
  }

  /* ---------- Labels popover ---------- */

  .labels-wrap {
    position: relative;
    display: inline-flex;
  }

  .labels-popover {
    position: absolute;
    top: calc(100% + 7px);
    left: 0;
    z-index: 50;
    width: min(258px, calc(100vw - 32px));
    max-height: 330px;
    overflow-y: auto;
    padding: 6px;
    border-radius: 12px;
    border: 1px solid var(--border-strong);
    background: var(--surface-elevated);
    box-shadow: var(--shadow-lg);
    animation: pop-in 0.13s ease-out;
  }

  .popover-title {
    padding: 6px 8px 5px;
    font-size: 10.5px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--text-tertiary);
  }

  .popover-empty {
    margin: 0;
    padding: 4px 8px 10px;
    font-size: 12.5px;
    line-height: 1.5;
    color: var(--text-secondary);
  }

  .label-options {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .label-option {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 8px;
    border-radius: 8px;
    cursor: pointer;
    font-size: 13px;
    color: var(--text);
    transition: background 0.12s ease;
  }

  .label-option:hover {
    background: var(--hover);
  }

  .label-option.busy {
    cursor: default;
  }

  .label-option input[type="checkbox"] {
    width: 15px;
    height: 15px;
    margin: 0;
    flex-shrink: 0;
    accent-color: var(--accent);
    cursor: pointer;
  }

  .label-option input[type="checkbox"]:disabled {
    cursor: default;
  }

  .label-dot {
    width: 8px;
    height: 8px;
    flex-shrink: 0;
    border-radius: 50%;
    background: var(--dot);
  }

  .label-option-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .mini-spinner {
    width: 12px;
    height: 12px;
    flex-shrink: 0;
    border-radius: 50%;
    border: 2px solid var(--border-strong);
    border-top-color: var(--accent);
    animation: spin 0.7s linear infinite;
  }

  /* ---------- Content ---------- */

  .reader-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 18px 22px 28px;
  }

  .reader-body {
    max-width: 1000px;
    margin: 0 auto;
  }

  .email-frame-shell {
    overflow: hidden;
    border-radius: 14px;
    border: 1px solid var(--border);
    background: #ffffff;
    box-shadow: var(--shadow-sm);
  }

  .email-frame {
    display: block;
    width: 100%;
    /* Fits the pane on common window heights; long emails scroll inside the
       sandboxed frame, while attachments stay reachable below it. */
    height: clamp(320px, calc(100vh - 440px), 860px);
    height: clamp(320px, calc(100dvh - 440px), 860px);
    border: 0;
    background: #ffffff;
    color-scheme: light;
  }

  .email-text {
    padding: 18px 20px;
    border-radius: 14px;
    border: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text);
    font-size: 14px;
    line-height: 1.62;
  }

  .email-text pre {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    word-break: break-word;
    font-family: inherit;
    font-size: inherit;
    line-height: inherit;
    color: inherit;
    user-select: text;
  }

  .no-body {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 16px 18px;
    border-radius: 14px;
    border: 1px dashed var(--border-strong);
    background: var(--surface-2);
    color: var(--text-secondary);
    font-size: 13px;
  }

  .no-body-icon {
    display: inline-flex;
    color: var(--text-tertiary);
  }

  /* ---------- Attachments ---------- */

  .attachments {
    margin-top: 18px;
  }

  .attachments-head {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0 0 8px;
    font-size: 12px;
    font-weight: 700;
    color: var(--text-secondary);
  }

  .attachments-head-icon {
    display: inline-flex;
    color: var(--text-tertiary);
  }

  .attachments-count {
    margin-left: 1px;
    padding: 0 6px;
    border-radius: 999px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--text-tertiary);
    font-size: 10.5px;
    font-weight: 700;
    line-height: 1.55;
  }

  .attachments-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .attachment-card {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 11px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: var(--surface-2);
    min-width: 0;
    transition:
      border-color 0.15s ease,
      background 0.15s ease;
  }

  .attachment-card:hover {
    border-color: var(--border-strong);
  }

  .attachment-icon {
    width: 34px;
    height: 34px;
    flex-shrink: 0;
    display: grid;
    place-items: center;
    border-radius: 9px;
    background: var(--accent-soft);
    color: var(--accent-strong);
  }

  .attachment-info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .attachment-name {
    font-size: 13px;
    font-weight: 600;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .attachment-size {
    font-size: 11.5px;
    color: var(--text-tertiary);
  }

  .download-btn {
    flex-shrink: 0;
    height: 32px;
    padding: 0 11px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border-radius: 9px;
    border: 1px solid var(--border-strong);
    background: var(--surface);
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
    transition:
      background 0.15s ease,
      border-color 0.15s ease,
      color 0.15s ease;
  }

  .download-btn:hover:not(:disabled) {
    background: var(--accent-soft);
    border-color: var(--accent-soft-strong);
    color: var(--accent-strong);
  }

  .download-btn:disabled {
    opacity: 0.65;
  }

  /* ---------- Empty / error states ---------- */

  .reader-state {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    padding: 34px;
    background:
      radial-gradient(
        520px 360px at 50% 42%,
        var(--accent-soft),
        transparent 72%
      );
  }

  .empty-art {
    position: relative;
    width: 124px;
    height: 124px;
    margin-bottom: 10px;
    display: grid;
    place-items: center;
  }

  .empty-ring {
    position: absolute;
    border-radius: 50%;
    border: 1px solid var(--accent-soft-strong);
  }

  .ring-one {
    inset: 0;
    background: radial-gradient(
      circle at 50% 50%,
      var(--accent-soft) 0%,
      transparent 68%
    );
  }

  .ring-two {
    inset: 20px;
    border-style: dashed;
    opacity: 0.9;
  }

  .empty-icon {
    position: relative;
    width: 72px;
    height: 72px;
    display: grid;
    place-items: center;
    border-radius: 24px;
    background: var(--surface);
    color: var(--accent-strong);
    box-shadow:
      var(--shadow-md),
      inset 0 0 0 1px var(--border);
    transform: rotate(-4deg);
  }

  .empty-icon :global(svg) {
    transform: rotate(4deg);
  }

  .state-art {
    width: 68px;
    height: 68px;
    margin-bottom: 14px;
    display: grid;
    place-items: center;
    border-radius: 21px;
    background: var(--accent-soft);
    color: var(--accent-strong);
  }

  .state-art.error-art {
    background: var(--danger-soft);
    color: var(--danger);
    box-shadow: inset 0 0 0 1px var(--danger-border);
  }

  .state-title {
    margin: 0 0 6px;
    font-family: var(--font-display);
    font-size: 17px;
    font-weight: 700;
    letter-spacing: -0.015em;
    color: var(--text);
  }

  .state-text {
    margin: 0;
    max-width: 330px;
    font-size: 13px;
    line-height: 1.55;
    color: var(--text-secondary);
    overflow-wrap: anywhere;
    user-select: text;
  }

  .state-text.error-text {
    color: var(--danger-text);
  }

  .state-btn {
    height: 34px;
    margin-top: 15px;
    padding: 0 13px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border-radius: 9px;
    border: 1px solid var(--border-strong);
    background: var(--surface);
    color: var(--text);
    font-size: 12.5px;
    font-weight: 600;
    transition:
      background 0.15s ease,
      border-color 0.15s ease;
  }

  .state-btn:hover {
    background: var(--hover);
  }

  .state-btn.primary {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
  }

  .state-btn.primary:hover {
    background: var(--accent-hover);
    border-color: var(--accent-hover);
  }

  /* ---------- Skeleton ---------- */

  .reader-skeleton {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 22px;
  }

  .sk-line,
  .sk-avatar,
  .sk-toolbar span,
  .sk-body {
    background: linear-gradient(
      90deg,
      var(--skeleton-base) 25%,
      var(--skeleton-highlight) 37%,
      var(--skeleton-base) 63%
    );
    background-size: 400% 100%;
    animation: shimmer 1.4s ease infinite;
  }

  .sk-line {
    height: 11px;
    border-radius: 999px;
  }

  .sk-subject-lg {
    width: 74%;
    height: 20px;
  }

  .sk-subject-sm {
    width: 42%;
    height: 12px;
    margin-bottom: 4px;
  }

  .sk-meta {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 0 4px;
    border-top: 1px solid var(--border-subtle);
  }

  .sk-avatar {
    width: 38px;
    height: 38px;
    flex-shrink: 0;
    border-radius: 50%;
  }

  .sk-meta-lines {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .sk-w1 {
    width: 34%;
  }

  .sk-w2 {
    width: 58%;
    height: 9px;
  }

  .sk-toolbar {
    display: flex;
    gap: 6px;
    padding-top: 4px;
  }

  .sk-toolbar span {
    width: 34px;
    height: 34px;
    border-radius: 9px;
  }

  .sk-body {
    height: clamp(260px, 48vh, 640px);
    margin-top: 8px;
    border-radius: 14px;
    opacity: 0.72;
  }

  @keyframes shimmer {
    0% {
      background-position: 100% 50%;
    }
    100% {
      background-position: 0 50%;
    }
  }

  @keyframes pop-in {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.98);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  @media (max-width: 1180px) {
    .toolbar-text {
      display: none;
    }

    .toolbar-btn.with-text {
      width: 34px;
      padding: 0;
    }

    .labels-popover {
      left: auto;
      right: 0;
    }
  }

  @media (max-width: 1120px) {
    .reader-header {
      padding: 15px 18px 11px;
      gap: 10px;
    }

    .reader-subject {
      font-size: 18px;
    }

    .reader-scroll {
      padding: 15px 18px 24px;
    }

    .reader-skeleton {
      padding: 18px;
    }
  }
</style>
