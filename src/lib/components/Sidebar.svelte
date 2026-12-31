<script lang="ts">
  import {
    SYSTEM_FOLDERS,
    avatarColor,
    folderUnreadCount,
    formatCount,
    initialsFor,
    labelColor,
    labelDisplayName,
    type SystemFolderDef,
  } from "$lib/format";
  import type { AccountProfile, Label } from "$lib/types";
  import Icon from "./Icon.svelte";

  interface Props {
    account: AccountProfile | null;
    labels: Label[];
    selectedFolder: string;
    searchActive: boolean;
    onCompose: () => void;
    onSelectFolder: (id: string) => void;
    onLogout: () => void;
  }

  let {
    account,
    labels,
    selectedFolder,
    searchActive,
    onCompose,
    onSelectFolder,
    onLogout,
  }: Props = $props();

  let userLabels = $derived(
    labels
      .filter(
        (label) =>
          label.type === "user" &&
          !label.id.startsWith("CATEGORY_") &&
          label.id !== "UNREAD" &&
          label.id !== "IMPORTANT",
      )
      .sort((a, b) =>
        labelDisplayName(a).localeCompare(labelDisplayName(b), "ru"),
      ),
  );


  let accountEmail = $derived(account?.email?.trim() ?? "");
  let accountTitle = $derived(accountEmail || "Аккаунт Google");
  let accountSubtitle = $derived(
    accountEmail ? "Google аккаунт" : "Нет данных об аккаунте",
  );
  let accountColor = $derived(avatarColor(accountEmail || "google-account"));
  let accountInitials = $derived(initialsFor(accountEmail || "G"));

  function isActive(folderId: string): boolean {
    return !searchActive && selectedFolder === folderId;
  }

  function folderCount(folder: SystemFolderDef): number {
    return folderUnreadCount(folder.id, labels);
  }

  function labelCount(label: Label): number {
    return Math.max(0, label.messagesUnread ?? 0);
  }
</script>

<aside class="sidebar" aria-label="Навигация по почте">
  <div class="brand">
    <span class="brand-mark" aria-hidden="true">
      <Icon name="mail" size={19} strokeWidth={1.9} />
    </span>
    <span class="brand-copy">
      <span class="brand-name">Mail Launcher</span>
      <span class="brand-sub">Gmail для Windows</span>
    </span>
  </div>

  <section class="account-card" aria-label="Аккаунт">
    <span
      class="account-avatar"
      style={`--avatar-bg:${accountColor.bg};--avatar-fg:${accountColor.fg}`}
      aria-hidden="true"
    >
      {#if account}
        {accountInitials}
      {:else}
        <Icon name="user" size={15} />
      {/if}
    </span>
    <span class="account-info">
      <span class="account-email" title={accountTitle}>{accountTitle}</span>
      <span class="account-caption">{accountSubtitle}</span>
    </span>
    <button
      type="button"
      class="logout-btn"
      aria-label="Выйти из аккаунта"
      title="Выйти из аккаунта"
      onclick={onLogout}
    >
      <Icon name="log-out" size={16} />
    </button>
  </section>

  <button type="button" class="compose-btn" onclick={onCompose}>
    <Icon name="pencil" size={17} />
    <span>Написать</span>
  </button>

  <div class="sidebar-scroll">
    <nav aria-label="Папки">
      <div class="nav-heading">Почта</div>
      <ul class="nav-list">
        {#each SYSTEM_FOLDERS as folder (folder.id)}
          <li>
            <button
              type="button"
              class={["nav-item", { active: isActive(folder.id) }]}
              aria-current={isActive(folder.id) ? "page" : undefined}
              title={folder.label}
              onclick={() => onSelectFolder(folder.id)}
            >
              <span class="nav-icon" aria-hidden="true">
                <Icon name={folder.icon} size={18} />
              </span>
              <span class="nav-label">{folder.label}</span>
              {#if folderCount(folder) > 0}
                <span class="nav-count" aria-hidden="true">
                  {formatCount(folderCount(folder))}
                </span>
              {/if}
            </button>
          </li>
        {/each}
      </ul>
    </nav>

    <nav class="labels-nav" aria-label="Пользовательские метки">
      <div class="nav-heading">Метки</div>
      {#if userLabels.length === 0}
        <p class="labels-empty">Меток пока нет</p>
      {:else}
        <ul class="nav-list">
          {#each userLabels as label (label.id)}
            <li>
              <button
                type="button"
                class={["nav-item", "label-item", { active: isActive(label.id) }]}
                aria-current={isActive(label.id) ? "page" : undefined}
                title={labelDisplayName(label)}
                onclick={() => onSelectFolder(label.id)}
              >
                <span class="label-icon" aria-hidden="true">
                  <span
                    class="label-dot"
                    style={`--dot:${labelColor(label.id || labelDisplayName(label))}`}
                  ></span>
                </span>
                <span class="nav-label">{labelDisplayName(label)}</span>
                {#if labelCount(label) > 0}
                  <span class="nav-count" aria-hidden="true">
                    {formatCount(labelCount(label))}
                  </span>
                {/if}
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </nav>
  </div>
</aside>

<style>
  .sidebar {
    flex: 0 0 var(--sidebar-w);
    width: var(--sidebar-w);
    min-width: 0;
    height: 100%;
    display: flex;
    flex-direction: column;
    padding: 16px 12px 10px;
    background: var(--sidebar-bg);
    border-right: 1px solid var(--border);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 2px 6px 14px;
    min-width: 0;
  }

  .brand-mark {
    width: 36px;
    height: 36px;
    flex-shrink: 0;
    display: grid;
    place-items: center;
    border-radius: 11px;
    background: linear-gradient(140deg, #2f6ff0 0%, #1d4ed8 100%);
    color: #ffffff;
    box-shadow: 0 6px 14px rgba(37, 99, 235, 0.26);
  }

  .brand-copy {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 1.2;
  }

  .brand-name {
    font-family: var(--font-display);
    font-size: 16.5px;
    font-weight: 750;
    letter-spacing: -0.025em;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .brand-sub {
    margin-top: 2px;
    font-size: 10.5px;
    font-weight: 500;
    letter-spacing: 0.01em;
    color: var(--text-tertiary);
    white-space: nowrap;
  }

  .account-card {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 7px 7px 9px;
    margin-bottom: 11px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: var(--surface);
    box-shadow: var(--shadow-sm);
    min-width: 0;
  }

  .account-avatar {
    width: 30px;
    height: 30px;
    flex-shrink: 0;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: var(--avatar-bg);
    color: var(--avatar-fg);
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.02em;
  }

  .account-info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
    line-height: 1.25;
  }

  .account-email {
    font-size: 12px;
    font-weight: 650;
    color: var(--text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .account-caption {
    font-size: 10.5px;
    color: var(--text-tertiary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .logout-btn {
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

  .logout-btn:hover {
    background: var(--danger-soft);
    color: var(--danger);
  }

  .compose-btn {
    flex-shrink: 0;
    width: 100%;
    height: 42px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    margin-bottom: 13px;
    border: 0;
    border-radius: 12px;
    background: linear-gradient(135deg, #2f6ff0 0%, #1d4ed8 100%);
    color: #ffffff;
    font-size: 13.5px;
    font-weight: 650;
    letter-spacing: -0.005em;
    box-shadow: 0 7px 16px rgba(37, 99, 235, 0.26);
    transition:
      transform 0.15s ease,
      box-shadow 0.15s ease,
      filter 0.15s ease;
  }

  .compose-btn:hover {
    filter: brightness(1.06);
    box-shadow: 0 9px 20px rgba(37, 99, 235, 0.32);
    transform: translateY(-1px);
  }

  .compose-btn:active {
    transform: translateY(0);
  }

  .sidebar-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding-right: 2px;
    margin-right: -3px;
  }

  .nav-heading {
    padding: 4px 10px 6px;
    font-size: 10.5px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.075em;
    color: var(--text-tertiary);
    white-space: nowrap;
  }

  .labels-nav {
    margin-top: 14px;
  }

  .nav-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .nav-item {
    position: relative;
    width: 100%;
    height: 37px;
    padding: 0 10px;
    display: flex;
    align-items: center;
    gap: 9px;
    border: 0;
    border-radius: 9px;
    background: transparent;
    color: var(--text-secondary);
    font-size: 13px;
    font-weight: 500;
    text-align: left;
    transition:
      background 0.15s ease,
      color 0.15s ease;
  }

  .nav-item:hover {
    background: var(--hover);
    color: var(--text);
  }

  .nav-item.active {
    background: var(--accent-soft);
    color: var(--accent-strong);
    font-weight: 650;
  }

  .nav-item.active::before {
    content: "";
    position: absolute;
    left: 0;
    top: 9px;
    bottom: 9px;
    width: 3px;
    border-radius: 0 3px 3px 0;
    background: var(--accent);
  }

  .nav-icon,
  .label-icon {
    width: 18px;
    height: 18px;
    flex-shrink: 0;
    display: grid;
    place-items: center;
    color: inherit;
    opacity: 0.9;
  }

  .nav-item.active .nav-icon {
    opacity: 1;
  }

  .label-dot {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--dot);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--dot) 18%, transparent);
  }

  .nav-label {
    flex: 1;
    min-width: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .nav-count {
    flex-shrink: 0;
    min-width: 18px;
    padding: 1px 5px;
    border-radius: 999px;
    background: var(--surface);
    box-shadow: inset 0 0 0 1px var(--border);
    color: var(--text-secondary);
    font-size: 10.5px;
    font-weight: 700;
    text-align: center;
    line-height: 1.45;
  }

  .nav-item.active .nav-count {
    background: var(--surface);
    box-shadow: inset 0 0 0 1px var(--accent-soft-strong);
    color: var(--accent-strong);
  }

  .labels-empty {
    margin: 2px 10px 0;
    font-size: 12px;
    line-height: 1.4;
    color: var(--text-tertiary);
  }

  @media (max-width: 1120px) {
    .sidebar {
      padding-left: 10px;
      padding-right: 10px;
    }

    .nav-item {
      padding: 0 8px;
      gap: 8px;
    }
  }

  @media (max-width: 950px) {
    .labels-nav {
      display: none;
    }

    .brand-sub {
      display: none;
    }
  }

  @media (max-height: 700px) {
    .sidebar {
      padding-top: 11px;
      padding-bottom: 6px;
    }

    .brand {
      padding-bottom: 10px;
    }

    .account-card {
      margin-bottom: 8px;
    }

    .compose-btn {
      height: 40px;
      margin-bottom: 9px;
    }

    .nav-heading {
      padding-bottom: 4px;
    }

    .nav-item {
      height: 33px;
    }

    .labels-nav {
      margin-top: 10px;
    }
  }
</style>
