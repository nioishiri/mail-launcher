<script lang="ts">
  import { formatCount } from "$lib/format";
  import type { IconName } from "$lib/icons";
  import type { ListSource, MessageSummary } from "$lib/types";
  import Icon from "./Icon.svelte";
  import MessageRow from "./MessageRow.svelte";

  interface Props {
    activeQuery: string | null;
    folderId: string;
    folderTitle: string;
    folderIcon: IconName;
    messages: MessageSummary[];
    selectedId: string | null;
    loading: boolean;
    refreshing: boolean;
    loaded: boolean;
    loadingMore: boolean;
    error: string | null;
    nextPageToken: string | null;
    source: ListSource;
    warning: string | null;
    pending: Record<string, boolean>;
    resetKey: number;
    onOpen: (id: string) => void;
    onStar: (message: MessageSummary) => void;
    onLoadMore: () => void;
    onRetry: () => void;
    onRelogin: () => void;
    onClearSearch: () => void;
  }

  let {
    activeQuery,
    folderId,
    folderTitle,
    folderIcon,
    messages,
    selectedId,
    loading,
    refreshing,
    loaded,
    loadingMore,
    error,
    nextPageToken,
    source,
    warning,
    pending,
    resetKey,
    onOpen,
    onStar,
    onLoadMore,
    onRetry,
    onRelogin,
    onClearSearch,
  }: Props = $props();

  const SKELETON_ROWS = [0, 1, 2, 3, 4, 5, 6];

  let scroller = $state<HTMLDivElement | undefined>(undefined);

  let isSearch = $derived(activeQuery !== null);
  let heading = $derived(
    isSearch ? `Результаты поиска: «${activeQuery ?? ""}»` : folderTitle,
  );
  let showSkeleton = $derived(
    loading || (refreshing && messages.length === 0 && !loaded),
  );
  let countLabel = $derived(
    messages.length > 0
      ? `${formatCount(messages.length)}${nextPageToken ? "+" : ""}`
      : "",
  );
  let showCount = $derived(!showSkeleton && !error && countLabel.length > 0);
  let emptyHint = $derived.by(() => {
    if (isSearch) {
      return "По этому запросу ничего не найдено. Попробуйте изменить формулировку или очистить поиск.";
    }
    switch (folderId) {
      case "INBOX":
        return "Новых писем нет. Когда они появятся, вы увидите их здесь.";
      case "STARRED":
        return "Помеченных писем пока нет. Отмечайте важное звёздочкой.";
      case "SENT":
        return "Вы ещё не отправили ни одного письма.";
      case "DRAFT":
        return "Черновиков нет.";
      case "SPAM":
        return "В спаме пусто.";
      case "TRASH":
        return "Корзина пуста.";
      default:
        return "В этой метке пока нет писем.";
    }
  });

  $effect(() => {
    // A blocking view change replaces the list contents; scroll back to the top.
    void resetKey;
    if (scroller) scroller.scrollTop = 0;
  });
</script>

<section class="list-pane" aria-label="Список писем" aria-busy={showSkeleton}>
  <header class="list-header">
    <span class="list-icon" aria-hidden="true">
      <Icon name={isSearch ? "search" : folderIcon} size={17} />
    </span>
    <h2
      class={["list-title", { "search-title": isSearch }]}
      title={heading}
    >
      {heading}
    </h2>
    {#if showCount}
      <span
        class="list-count"
        aria-label={`Загружено писем: ${messages.length}${nextPageToken ? ", есть ещё" : ""}`}
      >
        {countLabel}
      </span>
    {/if}
    {#if isSearch}
      <button
        type="button"
        class="clear-search"
        aria-label="Очистить поиск"
        title="Очистить поиск"
        onclick={onClearSearch}
      >
        <Icon name="x" size={16} />
      </button>
    {/if}
  </header>

  {#if refreshing && !showSkeleton}
    <div class="list-progress" role="status" aria-label="Обновление списка">
      <span></span>
    </div>
  {/if}

  {#if source === "cache" && warning}
    <div class="cache-banner" role="status">
      <span class="cache-icon" aria-hidden="true">
        <Icon name="cloud-off" size={15} />
      </span>
      <span class="cache-text">
        <strong>Показаны сохранённые письма.</strong>
        {warning}
      </span>
    </div>
  {/if}

  <div class="list-scroll" bind:this={scroller}>
    {#if showSkeleton}
      <div class="skeleton-list" aria-hidden="true">
        {#each SKELETON_ROWS as row (row)}
          <div class="skeleton-row">
            <span class="sk-avatar"></span>
            <span class="sk-content">
              <span class="sk-line sk-from"></span>
              <span class="sk-line sk-subject"></span>
              <span class="sk-line sk-snippet"></span>
            </span>
          </div>
        {/each}
      </div>
      <span class="sr-only" role="status">Загрузка писем…</span>
    {:else if error}
      <div class="list-state" role="alert">
        <div class="state-art error-art" aria-hidden="true">
          <Icon name="alert-triangle" size={26} />
        </div>
        <h3 class="state-title">Не удалось загрузить письма</h3>
        <p class="state-text error-text">{error}</p>
        <div class="state-actions">
          <button type="button" class="state-btn primary" onclick={onRetry}>
            <Icon name="refresh" size={15} />
            Повторить
          </button>
          <button type="button" class="state-btn" onclick={onRelogin}>
            Войти заново
          </button>
        </div>
      </div>
    {:else if messages.length === 0}
      <div class="list-state">
        <div class="state-art" aria-hidden="true">
          <Icon name={isSearch ? "search" : folderIcon} size={26} />
        </div>
        <h3 class="state-title">Писем нет</h3>
        <p class="state-text">{emptyHint}</p>
        {#if isSearch}
          <div class="state-actions">
            <button type="button" class="state-btn" onclick={onClearSearch}>
              <Icon name="x" size={15} />
              Сбросить поиск
            </button>
          </div>
        {/if}
      </div>
    {:else}
      <ul class="msg-list">
        {#each messages as message (message.id)}
          <MessageRow
            {message}
            selected={selectedId === message.id}
            starPending={pending[`star:${message.id}`] === true}
            {onOpen}
            {onStar}
          />
        {/each}
      </ul>

      {#if nextPageToken}
        <div class="load-more-wrap">
          <button
            type="button"
            class="load-more-btn"
            onclick={onLoadMore}
            disabled={loadingMore}
          >
            {#if loadingMore}
              <span class="spinner spinner-sm" aria-hidden="true"></span>
              Загружаем…
            {:else}
              Загрузить ещё
            {/if}
          </button>
        </div>
      {/if}
    {/if}
  </div>
</section>

<style>
  .list-pane {
    flex: 0 0 var(--list-w);
    width: var(--list-w);
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: var(--surface);
    border-right: 1px solid var(--border);
  }

  .list-header {
    flex-shrink: 0;
    min-height: 57px;
    padding: 0 12px 0 16px;
    display: flex;
    align-items: center;
    gap: 8px;
    border-bottom: 1px solid var(--border);
    background: var(--surface);
  }

  .list-icon {
    flex-shrink: 0;
    display: inline-flex;
    color: var(--accent-strong);
  }

  .list-title {
    flex: 1;
    min-width: 0;
    margin: 0;
    font-family: var(--font-display);
    font-size: 15.5px;
    font-weight: 700;
    letter-spacing: -0.015em;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .list-title.search-title {
    font-size: 13px;
    font-weight: 650;
    letter-spacing: -0.005em;
  }

  .list-count {
    flex-shrink: 0;
    padding: 2px 7px;
    border-radius: 999px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    color: var(--text-secondary);
    font-size: 10.5px;
    font-weight: 700;
    line-height: 1.4;
    white-space: nowrap;
  }

  .clear-search {
    flex-shrink: 0;
    width: 28px;
    height: 28px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--text-tertiary);
    transition:
      background 0.15s ease,
      color 0.15s ease;
  }

  .clear-search:hover {
    background: var(--hover-strong);
    color: var(--text);
  }

  .list-progress {
    flex-shrink: 0;
    height: 2px;
    overflow: hidden;
    background: var(--accent-soft);
  }

  .list-progress span {
    display: block;
    width: 42%;
    height: 100%;
    border-radius: 2px;
    background: var(--accent);
    animation: progress-slide 1.1s ease-in-out infinite;
  }

  .cache-banner {
    flex-shrink: 0;
    display: flex;
    align-items: flex-start;
    gap: 7px;
    padding: 8px 13px;
    border-bottom: 1px solid var(--warning-border);
    background: var(--warning-soft);
    color: var(--warning-text);
    font-size: 12px;
    line-height: 1.42;
  }

  .cache-icon {
    flex-shrink: 0;
    display: inline-flex;
    margin-top: 1px;
  }

  .cache-text {
    min-width: 0;
    overflow-wrap: anywhere;
    user-select: text;
  }

  .cache-text strong {
    font-weight: 700;
  }

  .list-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
  }

  .msg-list {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  /* ---------- Skeleton ---------- */

  .skeleton-row {
    display: flex;
    align-items: flex-start;
    gap: 11px;
    padding: 15px 16px 15px 16px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .sk-avatar {
    width: 36px;
    height: 36px;
    flex-shrink: 0;
    border-radius: 50%;
  }

  .sk-content {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 2px;
  }

  .sk-line {
    display: block;
    height: 9px;
    border-radius: 999px;
  }

  .sk-from {
    width: 38%;
    height: 10px;
  }

  .sk-subject {
    width: 74%;
  }

  .sk-snippet {
    width: 92%;
    height: 8px;
  }

  .skeleton-row:nth-child(2n) .sk-from {
    width: 48%;
  }

  .skeleton-row:nth-child(2n) .sk-subject {
    width: 62%;
  }

  .skeleton-row:nth-child(3n) .sk-from {
    width: 30%;
  }

  .skeleton-row:nth-child(3n) .sk-snippet {
    width: 80%;
  }

  .sk-avatar,
  .sk-line {
    background: linear-gradient(
      90deg,
      var(--skeleton-base) 25%,
      var(--skeleton-highlight) 37%,
      var(--skeleton-base) 63%
    );
    background-size: 400% 100%;
    animation: shimmer 1.4s ease infinite;
  }

  /* ---------- States ---------- */

  .list-state {
    min-height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    padding: 40px 24px 56px;
  }

  .state-art {
    width: 64px;
    height: 64px;
    margin-bottom: 14px;
    display: grid;
    place-items: center;
    border-radius: 20px;
    background: var(--accent-soft);
    color: var(--accent-strong);
    box-shadow: inset 0 0 0 1px var(--accent-soft-strong);
  }

  .state-art.error-art {
    background: var(--danger-soft);
    color: var(--danger);
    box-shadow: inset 0 0 0 1px var(--danger-border);
  }

  .state-title {
    margin: 0 0 6px;
    font-family: var(--font-display);
    font-size: 15.5px;
    font-weight: 700;
    letter-spacing: -0.01em;
    color: var(--text);
  }

  .state-text {
    margin: 0;
    max-width: 280px;
    font-size: 12.5px;
    line-height: 1.55;
    color: var(--text-secondary);
    overflow-wrap: anywhere;
    user-select: text;
  }

  .state-text.error-text {
    color: var(--danger-text);
  }

  .state-actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 7px;
    margin-top: 15px;
  }

  .state-btn {
    height: 34px;
    padding: 0 12px;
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
      border-color 0.15s ease,
      color 0.15s ease;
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

  /* ---------- Load more ---------- */

  .load-more-wrap {
    padding: 14px 16px 20px;
  }

  .load-more-btn {
    width: 100%;
    height: 38px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text-secondary);
    font-size: 12.5px;
    font-weight: 650;
    transition:
      background 0.15s ease,
      border-color 0.15s ease,
      color 0.15s ease;
  }

  .load-more-btn:hover:not(:disabled) {
    background: var(--hover);
    border-color: var(--border-strong);
    color: var(--text);
  }

  .load-more-btn:disabled {
    opacity: 0.7;
  }

  @keyframes shimmer {
    0% {
      background-position: 100% 50%;
    }
    100% {
      background-position: 0 50%;
    }
  }

  @keyframes progress-slide {
    0% {
      transform: translateX(-110%);
    }
    100% {
      transform: translateX(350%);
    }
  }

  @media (max-width: 1120px) {
    .list-header {
      padding-left: 13px;
      padding-right: 10px;
    }

    .sk-avatar {
      width: 33px;
      height: 33px;
    }
  }
</style>
