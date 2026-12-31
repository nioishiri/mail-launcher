<script lang="ts">
  import {
    avatarColor,
    formatMessageDate,
    initialsFor,
    senderDisplayName,
  } from "$lib/format";
  import type { MessageSummary } from "$lib/types";
  import Icon from "./Icon.svelte";

  interface Props {
    message: MessageSummary;
    selected: boolean;
    starPending: boolean;
    onOpen: (id: string) => void;
    onStar: (message: MessageSummary) => void;
  }

  let { message, selected, starPending, onOpen, onStar }: Props = $props();

  let fromTitle = $derived(message.from?.trim() || "Неизвестный отправитель");
  let fromLabel = $derived(senderDisplayName(message.from));
  let subjectLabel = $derived(message.subject?.trim() || "(без темы)");
  let snippetLabel = $derived(message.snippet?.trim() || "Без текста");
  let dateLabel = $derived(
    formatMessageDate(message.internalDate, message.date),
  );
  let color = $derived(avatarColor(message.from || message.id));
  let initials = $derived(initialsFor(message.from || "?"));
  let openAria = $derived(
    `${message.isUnread ? "Непрочитанное письмо. " : ""}${fromLabel}. ${subjectLabel}. ${dateLabel}${message.hasAttachments ? ". С вложениями" : ""}`,
  );
</script>

<li class={["msg-row", { unread: message.isUnread, selected }]}>
  <button
    type="button"
    class="msg-open"
    aria-label={openAria}
    aria-current={selected ? "true" : undefined}
    onclick={() => onOpen(message.id)}
  >
    <span
      class="avatar"
      style={`--avatar-bg:${color.bg};--avatar-fg:${color.fg}`}
      aria-hidden="true"
    >
      {initials}
    </span>

    <span class="msg-content">
      <span class="msg-top">
        <span class="msg-from" title={fromTitle}>{fromLabel}</span>
        <span class="msg-date">{dateLabel}</span>
      </span>

      <span class="msg-subject-line">
        {#if message.isUnread}
          <span class="unread-dot" aria-hidden="true"></span>
        {/if}
        <span class="msg-subject" title={subjectLabel}>{subjectLabel}</span>
        {#if message.hasAttachments}
          <span class="msg-clip" title="Есть вложения">
            <Icon name="paperclip" size={14} />
          </span>
        {/if}
      </span>

      <span class="msg-snippet" title={message.snippet || snippetLabel}>
        {snippetLabel}
      </span>
    </span>
  </button>

  <button
    type="button"
    class={["star-btn", { active: message.isStarred }]}
    aria-pressed={message.isStarred}
    aria-label={message.isStarred
      ? "Снять пометку с письма"
      : "Пометить письмо"}
    title={message.isStarred ? "Снять пометку" : "Пометить"}
    disabled={starPending}
    onclick={() => onStar(message)}
  >
    {#if starPending}
      <span class="spinner spinner-sm" aria-hidden="true"></span>
    {:else}
      <Icon name={message.isStarred ? "star-filled" : "star"} size={17} />
    {/if}
  </button>
</li>

<style>
  .msg-row {
    position: relative;
    display: flex;
    align-items: stretch;
    border-bottom: 1px solid var(--border-subtle);
    background: transparent;
    transition: background 0.15s ease;
  }

  .msg-row.unread {
    background: var(--row-unread);
  }

  .msg-row:hover {
    background: var(--row-hover);
  }

  .msg-row.selected {
    background: var(--row-selected);
  }

  .msg-row.selected::before {
    content: "";
    position: absolute;
    left: 0;
    top: 0;
    bottom: 0;
    width: 3px;
    background: var(--accent);
    z-index: 1;
  }

  .msg-open {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: flex-start;
    gap: 11px;
    padding: 13px 2px 13px 16px;
    border: 0;
    background: transparent;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }

  .msg-open:focus-visible {
    outline-offset: -3px;
    border-radius: 8px;
  }

  .avatar {
    width: 36px;
    height: 36px;
    flex-shrink: 0;
    margin-top: 1px;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: var(--avatar-bg);
    color: var(--avatar-fg);
    font-size: 12px;
    font-weight: 700;
    letter-spacing: 0.02em;
    line-height: 1;
  }

  .msg-content {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .msg-top {
    display: flex;
    align-items: baseline;
    gap: 8px;
    min-width: 0;
  }

  .msg-from {
    flex: 1;
    min-width: 0;
    font-size: 13px;
    font-weight: 500;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .unread .msg-from {
    color: var(--text);
    font-weight: 700;
  }

  .msg-date {
    flex-shrink: 0;
    font-size: 11px;
    font-weight: 500;
    color: var(--text-tertiary);
    letter-spacing: 0.01em;
    white-space: nowrap;
  }

  .unread .msg-date {
    color: var(--accent-strong);
    font-weight: 700;
  }

  .msg-subject-line {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .unread-dot {
    width: 7px;
    height: 7px;
    flex-shrink: 0;
    border-radius: 50%;
    background: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }

  .msg-subject {
    flex: 1;
    min-width: 0;
    font-size: 13px;
    font-weight: 500;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .unread .msg-subject {
    color: var(--text);
    font-weight: 700;
  }

  .msg-clip {
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    color: var(--text-tertiary);
  }

  .msg-snippet {
    font-size: 12px;
    line-height: 1.42;
    color: var(--text-tertiary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .star-btn {
    flex-shrink: 0;
    width: 30px;
    height: 30px;
    margin: 10px 7px 0 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--text-tertiary);
    transition:
      background 0.15s ease,
      color 0.15s ease,
      transform 0.15s ease;
  }

  .star-btn:hover:not(:disabled) {
    background: var(--star-soft);
    color: var(--star);
  }

  .star-btn.active {
    color: var(--star);
  }

  .star-btn:active:not(:disabled) {
    transform: scale(0.92);
  }

  .star-btn:disabled {
    opacity: 0.7;
  }

  @media (max-width: 1120px) {
    .msg-open {
      padding-left: 13px;
      gap: 9px;
    }

    .avatar {
      width: 33px;
      height: 33px;
      font-size: 11.5px;
    }

    .star-btn {
      margin-right: 4px;
    }
  }
</style>
