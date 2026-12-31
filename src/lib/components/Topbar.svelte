<script lang="ts">
  import Icon from "./Icon.svelte";

  interface Props {
    value: string;
    activeQuery: string | null;
    refreshing: boolean;
    refreshDisabled: boolean;
    onSearch: () => void;
    onClear: () => void;
    onRefresh: () => void;
  }

  let {
    value = $bindable(""),
    activeQuery,
    refreshing,
    refreshDisabled,
    onSearch,
    onClear,
    onRefresh,
  }: Props = $props();

  let inputEl = $state<HTMLInputElement | undefined>(undefined);

  function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    onSearch();
  }

  function handleClear() {
    onClear();
    inputEl?.focus();
  }
</script>

<header class="topbar">
  <form class="search-form" role="search" onsubmit={handleSubmit}>
    <button
      type="submit"
      class="search-submit"
      aria-label="Искать"
      title="Искать"
    >
      <Icon name="search" size={18} />
    </button>
    <input
      bind:this={inputEl}
      class="search-input"
      type="search"
      bind:value
      placeholder="Поиск в почте"
      aria-label="Поиск в почте"
      autocomplete="off"
      autocapitalize="off"
      spellcheck="false"
    />
    {#if value.length > 0 || activeQuery !== null}
      <button
        type="button"
        class="search-clear"
        aria-label="Очистить поиск"
        title="Очистить поиск"
        onclick={handleClear}
      >
        <Icon name="x" size={16} />
      </button>
    {/if}
  </form>

  <button
    type="button"
    class={["refresh-btn", { spinning: refreshing }]}
    aria-label="Обновить почту"
    title="Обновить почту"
    aria-busy={refreshing}
    disabled={refreshDisabled}
    onclick={onRefresh}
  >
    <Icon
      name="refresh"
      size={18}
      class={refreshing ? "icon-spin" : undefined}
    />
  </button>
</header>

<style>
  .topbar {
    flex-shrink: 0;
    height: 60px;
    padding: 0 18px;
    display: flex;
    align-items: center;
    gap: 12px;
    background: var(--topbar-bg);
    border-bottom: 1px solid var(--border);
  }

  .search-form {
    flex: 1;
    max-width: 620px;
    min-width: 0;
    height: 40px;
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 0 6px 0 4px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: var(--input-bg);
    transition:
      border-color 0.15s ease,
      box-shadow 0.15s ease,
      background 0.15s ease;
  }

  .search-form:focus-within {
    border-color: var(--accent);
    background: var(--surface);
    box-shadow: 0 0 0 3px var(--focus-soft);
  }

  .search-submit,
  .search-clear {
    flex-shrink: 0;
    width: 30px;
    height: 30px;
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

  .search-submit:hover,
  .search-clear:hover {
    background: var(--hover-strong);
    color: var(--text);
  }

  .search-input {
    flex: 1;
    min-width: 0;
    height: 100%;
    padding: 0 4px;
    border: 0;
    outline: 0;
    background: transparent;
    color: var(--text);
    font-size: 13.5px;
    line-height: 1.4;
  }

  .search-input::-webkit-search-cancel-button,
  .search-input::-webkit-search-decoration {
    display: none;
    -webkit-appearance: none;
  }

  .refresh-btn {
    flex-shrink: 0;
    width: 40px;
    height: 40px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 11px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text-secondary);
    transition:
      background 0.15s ease,
      border-color 0.15s ease,
      color 0.15s ease;
  }

  .refresh-btn:hover:not(:disabled) {
    background: var(--hover);
    border-color: var(--border-strong);
    color: var(--text);
  }

  .refresh-btn:disabled {
    opacity: 0.62;
  }

  .refresh-btn.spinning {
    color: var(--accent-strong);
  }

  @media (max-width: 980px) {
    .topbar {
      padding: 0 14px;
    }
  }
</style>
