<script lang="ts">
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
  import { api, normalizeError } from "$lib/api";
  import ComposeModal from "$lib/components/ComposeModal.svelte";
  import ConfirmDialog from "$lib/components/ConfirmDialog.svelte";
  import Icon from "$lib/components/Icon.svelte";
  import MessageList from "$lib/components/MessageList.svelte";
  import Reader from "$lib/components/Reader.svelte";
  import Sidebar from "$lib/components/Sidebar.svelte";
  import Toasts from "$lib/components/Toasts.svelte";
  import Topbar from "$lib/components/Topbar.svelte";
  import Welcome from "$lib/components/Welcome.svelte";
  import {
    folderIconName,
    folderTitle,
    formatNewMailToast,
    labelDisplayName,
  } from "$lib/format";
  import type {
    AccountProfile,
    AttachmentMeta,
    Bootstrap,
    Label,
    ListSource,
    MessageDetail,
    MessagePage,
    MessageSummary,
    SendResult,
    SyncResult,
    Toast,
    ToastKind,
  } from "$lib/types";

  type Phase = "loading" | "boot_error" | "welcome" | "app";
  type LoadResult = "ok" | "stale" | "error";

  // ---------- Core state ----------

  let phase = $state<Phase>("loading");
  let bootError = $state<string | null>(null);

  let account = $state<AccountProfile | null>(null);
  let labels = $state<Label[]>([]);
  let messages = $state<MessageSummary[]>([]);

  let selectedFolder = $state("INBOX");
  let activeQuery = $state<string | null>(null);
  let searchText = $state("");

  let nextPageToken = $state<string | null>(null);
  let listSource = $state<ListSource>(null);
  let listWarning = $state<string | null>(null);
  let listError = $state<string | null>(null);
  let sessionIssue = $state<string | null>(null);
  let sessionBannerHeight = $state(0);
  let listLoaded = $state(false);
  let loadingList = $state(false);
  let listRefreshing = $state(false);
  let loadingMore = $state(false);
  let listResetKey = $state(0);

  let selectedMessageId = $state<string | null>(null);
  let selectedDetail = $state<MessageDetail | null>(null);
  let detailLoading = $state(false);
  let detailError = $state<string | null>(null);

  let pending = $state<Record<string, boolean>>({});
  let refreshing = $state(false);
  let loggingOut = $state(false);
  let logoutConfirm = $state(false);
  let composeOpen = $state(false);
  let composeReplyTo = $state<MessageDetail | null>(null);

  let loginPending = $state(false);
  let loginError = $state<string | null>(null);

  let toasts = $state<Toast[]>([]);
  let toastSeq = 0;
  const toastTimers = new Map<number, ReturnType<typeof setTimeout>>();

  // Request tokens are deliberately plain variables: they guard against stale
  // async results without causing extra reactive updates.
  let sessionSeq = 0;
  let listSeq = 0;
  let loadMoreSeq = 0;
  let detailSeq = 0;
  let labelsSeq = 0;

  let unlisten: (() => void) | null = null;
  let unmounted = false;

  // ---------- Derived view state ----------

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

  let currentFolderTitle = $derived(folderTitle(selectedFolder, labels));
  let currentFolderIcon = $derived(folderIconName(selectedFolder));
  let topbarRefreshing = $derived(refreshing || listRefreshing);
  let topbarRefreshDisabled = $derived(
    refreshing || listRefreshing || loadingList || loggingOut,
  );
  // Toasts normally sit just below the top bar; shift them below the session
  // banner when it is visible so its retry / re-login actions stay clickable.
  let toastTopOffset = $derived(
    sessionIssue ? 72 + Math.max(0, sessionBannerHeight) : 72,
  );

  // ---------- Toasts ----------

  function pushToast(kind: ToastKind, message: string) {
    const id = ++toastSeq;
    const text = message.trim() || "Готово";
    const next = [...toasts, { id, kind, message: text }];
    if (next.length > 4) {
      const removed = next.slice(0, next.length - 4);
      for (const item of removed) {
        const timer = toastTimers.get(item.id);
        if (timer) {
          clearTimeout(timer);
          toastTimers.delete(item.id);
        }
      }
      toasts = next.slice(-4);
    } else {
      toasts = next;
    }

    const timeout = kind === "error" ? 7000 : 4500;
    const timer = setTimeout(() => {
      toastTimers.delete(id);
      toasts = toasts.filter((toast) => toast.id !== id);
    }, timeout);
    toastTimers.set(id, timer);
  }

  function dismissToast(id: number) {
    const timer = toastTimers.get(id);
    if (timer) {
      clearTimeout(timer);
      toastTimers.delete(id);
    }
    toasts = toasts.filter((toast) => toast.id !== id);
  }

  // ---------- Pending flags ----------

  function setPending(key: string, active: boolean) {
    if (active) {
      pending = { ...pending, [key]: true };
    } else {
      const next = { ...pending };
      delete next[key];
      pending = next;
    }
  }

  // ---------- Session / lifecycle ----------

  function resetSessionData() {
    sessionSeq += 1;
    listSeq += 1;
    loadMoreSeq += 1;
    detailSeq += 1;
    labelsSeq += 1;

    account = null;
    labels = [];
    messages = [];

    selectedFolder = "INBOX";
    activeQuery = null;
    searchText = "";

    nextPageToken = null;
    listSource = null;
    listWarning = null;
    listError = null;
    sessionIssue = null;
    listLoaded = false;
    loadingList = false;
    listRefreshing = false;
    loadingMore = false;
    refreshing = false;
    listResetKey += 1;

    selectedMessageId = null;
    selectedDetail = null;
    detailLoading = false;
    detailError = null;

    pending = {};

    composeOpen = false;
    composeReplyTo = null;
    logoutConfirm = false;
    loggingOut = false;
    loginPending = false;
    loginError = null;
  }

  async function init() {
    const session = ++sessionSeq;
    listSeq += 1;
    loadMoreSeq += 1;
    detailSeq += 1;
    labelsSeq += 1;

    phase = "loading";
    bootError = null;
    loadingList = false;
    listRefreshing = false;
    loadingMore = false;
    detailLoading = false;
    refreshing = false;

    try {
      const data: Bootstrap = await api.bootstrap();
      if (session !== sessionSeq || unmounted) return;

      if (!data.signedIn) {
        resetSessionData();
        phase = "welcome";
        return;
      }

      const bootLabels = Array.isArray(data.labels) ? data.labels : [];
      const bootMessages = Array.isArray(data.messages) ? data.messages : [];

      resetSessionData();
      account = data.account ?? null;
      labels = bootLabels;
      messages = bootMessages;
      selectedFolder = "INBOX";
      activeQuery = null;
      searchText = "";
      listLoaded = bootMessages.length > 0;
      phase = "app";

      // Show cached data immediately, then refresh in the background.
      void refreshLabels(false);
      void loadView("quiet");
    } catch (err) {
      if (session !== sessionSeq || unmounted) return;
      bootError = normalizeError(err);
      phase = "boot_error";
    }
  }

  async function handleLogin() {
    if (loginPending) return;
    loginPending = true;
    loginError = null;

    let profile: AccountProfile;
    try {
      profile = await api.startLogin();
    } catch (err) {
      if (unmounted) return;
      loginPending = false;
      loginError = normalizeError(err);
      return;
    }

    if (unmounted) return;

    resetSessionData();
    account = profile ?? null;
    phase = "app";
    selectedFolder = "INBOX";
    activeQuery = null;
    searchText = "";

    void refreshLabels(false);
    await loadView("blocking");
  }

  function handleLogoutRequest() {
    if (loggingOut) return;
    logoutConfirm = true;
  }

  function handleLogoutCancel() {
    if (loggingOut) return;
    logoutConfirm = false;
  }

  async function handleLogoutConfirm() {
    if (loggingOut) return;
    loggingOut = true;
    try {
      await api.logout();
      if (unmounted) return;
      resetSessionData();
      phase = "welcome";
      pushToast("info", "Вы вышли из аккаунта");
    } catch (err) {
      loggingOut = false;
      logoutConfirm = false;
      pushToast("error", `Не удалось выйти: ${normalizeError(err)}`);
    }
  }

  async function handleRelogin() {
    if (loggingOut) return;
    loggingOut = true;
    sessionSeq += 1;
    try {
      await api.logout();
    } catch {
      // The remote session may already be expired; still return to sign-in.
    }
    if (unmounted) return;
    resetSessionData();
    phase = "welcome";
    pushToast("info", "Войдите в аккаунт Google снова");
  }

  // ---------- Labels / list loading ----------

  async function refreshLabels(showError = false): Promise<boolean> {
    const req = ++labelsSeq;
    try {
      const result = await api.listLabels();
      if (req !== labelsSeq) return false;
      labels = Array.isArray(result) ? result : [];
      return true;
    } catch (err) {
      if (showError) {
        pushToast("error", `Не удалось загрузить метки: ${normalizeError(err)}`);
      }
      return false;
    }
  }

  async function loadView(mode: "blocking" | "quiet"): Promise<LoadResult> {
    const req = ++listSeq;
    loadMoreSeq += 1;
    loadingMore = false;
    listError = null;

    if (mode === "blocking") {
      loadingList = true;
      listRefreshing = false;
      messages = [];
      nextPageToken = null;
      listSource = null;
      listWarning = null;
      listLoaded = false;
      listResetKey += 1;
    } else {
      listRefreshing = true;
    }

    const labelId = activeQuery !== null ? null : selectedFolder;
    const query = activeQuery;

    try {
      const page: MessagePage = await api.listMessages({
        labelId,
        query,
        pageToken: null,
      });
      if (req !== listSeq) return "stale";

      messages = Array.isArray(page.messages) ? page.messages : [];
      nextPageToken = page.nextPageToken ?? null;
      listSource = page.source ?? null;
      listWarning = page.warning ?? null;
      listLoaded = true;
      loadingList = false;
      listRefreshing = false;
      sessionIssue = null;
      return "ok";
    } catch (err) {
      if (req !== listSeq) return "stale";
      const message = normalizeError(err);
      loadingList = false;
      listRefreshing = false;
      listLoaded = true;
      if (mode === "blocking" || messages.length === 0) {
        messages = [];
        nextPageToken = null;
        listSource = null;
        listWarning = null;
        listError = message;
      } else {
        sessionIssue = message;
      }
      return "error";
    }
  }

  async function loadMoreMessages() {
    if (!nextPageToken || loadingMore || loadingList) return;

    const token = nextPageToken;
    const viewReq = listSeq;
    const moreReq = ++loadMoreSeq;
    const labelId = activeQuery !== null ? null : selectedFolder;
    const query = activeQuery;

    loadingMore = true;
    try {
      const page: MessagePage = await api.listMessages({
        labelId,
        query,
        pageToken: token,
      });
      if (viewReq !== listSeq || moreReq !== loadMoreSeq) return;

      const existing = new Set(messages.map((message) => message.id));
      const incoming = Array.isArray(page.messages) ? page.messages : [];
      const additions = incoming.filter((message) => !existing.has(message.id));
      messages = [...messages, ...additions];
      nextPageToken = page.nextPageToken ?? null;
      if (page.source) listSource = page.source;
      if (page.warning) listWarning = page.warning;
      listError = null;
    } catch (err) {
      if (viewReq === listSeq && moreReq === loadMoreSeq) {
        pushToast(
          "error",
          `Не удалось загрузить ещё письма: ${normalizeError(err)}`,
        );
      }
    } finally {
      if (moreReq === loadMoreSeq) loadingMore = false;
    }
  }

  async function handleRefresh() {
    if (refreshing || loadingList || loggingOut) return;
    const session = sessionSeq;
    refreshing = true;

    try {
      const result = await api.syncNow();
      if (session !== sessionSeq) return;
      const incoming =
        result && Array.isArray(result.newMessages) ? result.newMessages : [];

      const [, loaded] = await Promise.all([
        refreshLabels(false),
        loadView("quiet"),
      ]);
      if (session !== sessionSeq) return;

      if (incoming.length > 0) {
        pushToast("info", formatNewMailToast(incoming));
      } else if (loaded === "ok") {
        pushToast("success", "Почта обновлена");
      } else if (loaded === "error") {
        pushToast("error", "Не удалось загрузить список писем");
      }
    } catch (err) {
      if (session !== sessionSeq) return;
      const message = normalizeError(err);
      sessionIssue = message;
      pushToast("error", `Не удалось обновить почту: ${message}`);
    } finally {
      if (session === sessionSeq) refreshing = false;
    }
  }

  async function handleMailChanged(payload: SyncResult | null | undefined) {
    if (phase !== "app" || loggingOut) return;
    const incoming =
      payload && Array.isArray(payload.newMessages) ? payload.newMessages : [];

    if (incoming.length > 0 && !refreshing) {
      pushToast("info", formatNewMailToast(incoming));
    }

    // Keep labels and the current list fresh without disturbing the reader or
    // an open compose window / focus.
    await Promise.all([refreshLabels(false), loadView("quiet")]);
  }

  function retryList() {
    void refreshLabels(false);
    void loadView("blocking");
  }

  // ---------- Folder / search navigation ----------

  function clearSelection() {
    detailSeq += 1;
    selectedMessageId = null;
    selectedDetail = null;
    detailError = null;
    detailLoading = false;
  }

  async function selectFolder(id: string) {
    const sameFolder = activeQuery === null && selectedFolder === id;
    selectedFolder = id;
    activeQuery = null;
    searchText = "";
    clearSelection();
    await loadView(sameFolder ? "quiet" : "blocking");
  }

  async function submitSearch() {
    const query = searchText.trim();
    if (!query) {
      handleClearSearch();
      return;
    }
    activeQuery = query;
    searchText = query;
    clearSelection();
    await loadView("blocking");
  }

  function handleClearSearch() {
    searchText = "";
    if (activeQuery === null) return;
    activeQuery = null;
    clearSelection();
    void loadView("blocking");
  }

  // ---------- Opening / reading messages ----------

  async function openMessage(id: string) {
    if (!id) return;
    if (
      selectedMessageId === id &&
      !detailError &&
      (detailLoading || selectedDetail?.id === id)
    ) {
      return;
    }

    selectedMessageId = id;
    selectedDetail = null;
    detailError = null;
    detailLoading = true;
    const req = ++detailSeq;

    try {
      const detail = await api.getMessage(id);
      if (req !== detailSeq) return;
      if (!detail || typeof detail !== "object") {
        detailLoading = false;
        detailError = "Сервер вернул пустое письмо.";
        return;
      }
      detailLoading = false;
      selectedDetail = detail;
      detailError = null;

      if (detail.isUnread) {
        void markReadOnOpen(detail.id);
      }
    } catch (err) {
      if (req !== detailSeq) return;
      detailLoading = false;
      detailError = normalizeError(err);
    }
  }

  function retryDetail() {
    if (selectedMessageId) {
      void openMessage(selectedMessageId);
    } else {
      clearSelection();
    }
  }

  // ---------- Local message reconciliation ----------

  function withLabelFlag(
    labelIds: string[] | undefined,
    label: string,
    present: boolean,
  ): string[] {
    const next = new Set(labelIds ?? []);
    if (present) next.add(label);
    else next.delete(label);
    return Array.from(next);
  }

  function updateRowAndDetail(
    id: string,
    updater: (message: MessageSummary) => Partial<MessageSummary>,
  ) {
    const index = messages.findIndex((message) => message.id === id);
    if (index !== -1) {
      const current = messages[index]!;
      messages[index] = { ...current, ...updater(current) };
    }
    if (selectedDetail && selectedDetail.id === id) {
      const current = selectedDetail;
      selectedDetail = { ...current, ...updater(current) };
    }
  }

  function setStarLocal(id: string, starred: boolean) {
    updateRowAndDetail(id, (message) => ({
      isStarred: starred,
      labelIds: withLabelFlag(message.labelIds, "STARRED", starred),
    }));
  }

  function setUnreadLocal(id: string, unread: boolean) {
    updateRowAndDetail(id, (message) => ({
      isUnread: unread,
      labelIds: withLabelFlag(message.labelIds, "UNREAD", unread),
    }));
  }

  function setLabelLocal(id: string, labelId: string, present: boolean) {
    updateRowAndDetail(id, (message) => ({
      labelIds: withLabelFlag(message.labelIds, labelId, present),
    }));
  }

  function removeMessageFromList(id: string, clearReaderIfSelected = true) {
    const before = messages.length;
    messages = messages.filter((message) => message.id !== id);
    if (clearReaderIfSelected && selectedMessageId === id) {
      clearSelection();
    }
    // If the filtered list ran dry but more pages exist, pull the next rows.
    if (messages.length < before && messages.length === 0 && nextPageToken) {
      void loadView("quiet");
    }
  }

  // ---------- Message actions ----------

  async function markReadOnOpen(id: string) {
    const key = `read:${id}`;
    if (pending[key]) return;
    const session = sessionSeq;

    setUnreadLocal(id, false);
    setPending(key, true);
    try {
      const updated = await api.modifyMessage(id, {
        addLabelIds: [],
        removeLabelIds: ["UNREAD"],
      });
      if (session !== sessionSeq) return;
      const finalUnread =
        typeof updated?.isUnread === "boolean" ? updated.isUnread : false;
      setUnreadLocal(id, finalUnread);
      void refreshLabels(false);
    } catch (err) {
      if (session !== sessionSeq) return;
      setUnreadLocal(id, true);
      pushToast(
        "error",
        `Не удалось отметить письмо прочитанным: ${normalizeError(err)}`,
      );
    } finally {
      if (session === sessionSeq) setPending(key, false);
    }
  }

  async function toggleStar(message: MessageSummary) {
    const id = message.id;
    const key = `star:${id}`;
    if (pending[key]) return;
    const session = sessionSeq;

    const reference =
      messages.find((item) => item.id === id) ??
      (selectedDetail?.id === id ? selectedDetail : message);
    const wasStarred = reference.isStarred;
    const target = !wasStarred;

    setStarLocal(id, target);
    setPending(key, true);
    try {
      const updated = await api.modifyMessage(id, {
        addLabelIds: target ? ["STARRED"] : [],
        removeLabelIds: target ? [] : ["STARRED"],
      });
      if (session !== sessionSeq) return;
      const finalStarred =
        typeof updated?.isStarred === "boolean" ? updated.isStarred : target;
      setStarLocal(id, finalStarred);

      if (
        !finalStarred &&
        activeQuery === null &&
        selectedFolder === "STARRED"
      ) {
        removeMessageFromList(id, true);
      }
      void refreshLabels(false);
    } catch (err) {
      if (session !== sessionSeq) return;
      setStarLocal(id, wasStarred);
      pushToast(
        "error",
        `Не удалось изменить пометку: ${normalizeError(err)}`,
      );
    } finally {
      if (session === sessionSeq) setPending(key, false);
    }
  }

  async function toggleUnread(message: MessageSummary) {
    const id = message.id;
    const key = `read:${id}`;
    if (pending[key]) return;
    const session = sessionSeq;

    const reference =
      messages.find((item) => item.id === id) ??
      (selectedDetail?.id === id ? selectedDetail : message);
    const wasUnread = reference.isUnread;
    const targetUnread = !wasUnread;

    setUnreadLocal(id, targetUnread);
    setPending(key, true);
    try {
      const updated = await api.modifyMessage(id, {
        addLabelIds: targetUnread ? ["UNREAD"] : [],
        removeLabelIds: targetUnread ? [] : ["UNREAD"],
      });
      if (session !== sessionSeq) return;
      const finalUnread =
        typeof updated?.isUnread === "boolean"
          ? updated.isUnread
          : targetUnread;
      setUnreadLocal(id, finalUnread);
      void refreshLabels(false);
    } catch (err) {
      if (session !== sessionSeq) return;
      setUnreadLocal(id, wasUnread);
      pushToast(
        "error",
        `Не удалось изменить статус письма: ${normalizeError(err)}`,
      );
    } finally {
      if (session === sessionSeq) setPending(key, false);
    }
  }

  async function archiveMessage(detail: MessageDetail) {
    const id = detail.id;
    const key = `archive:${id}`;
    if (pending[key]) return;
    const session = sessionSeq;

    setPending(key, true);
    try {
      await api.modifyMessage(id, {
        addLabelIds: [],
        removeLabelIds: ["INBOX"],
      });
      if (session !== sessionSeq) return;

      setLabelLocal(id, "INBOX", false);
      if (activeQuery === null && selectedFolder === "INBOX") {
        removeMessageFromList(id, true);
      }
      pushToast("success", "Письмо архивировано");
      void refreshLabels(false);
    } catch (err) {
      if (session !== sessionSeq) return;
      pushToast(
        "error",
        `Не удалось архивировать письмо: ${normalizeError(err)}`,
      );
    } finally {
      if (session === sessionSeq) setPending(key, false);
    }
  }

  async function trashMessage(detail: MessageDetail) {
    const id = detail.id;
    const key = `trash:${id}`;
    if (pending[key]) return;
    const session = sessionSeq;

    setPending(key, true);
    try {
      await api.trashMessage(id);
      if (session !== sessionSeq) return;

      removeMessageFromList(id, true);
      pushToast("success", "Письмо перемещено в корзину");
      void refreshLabels(false);
    } catch (err) {
      if (session !== sessionSeq) return;
      pushToast(
        "error",
        `Не удалось переместить письмо в корзину: ${normalizeError(err)}`,
      );
    } finally {
      if (session === sessionSeq) setPending(key, false);
    }
  }

  async function toggleLabel(
    message: MessageDetail,
    labelId: string,
    add: boolean,
  ) {
    const id = message.id;
    const key = `label:${id}:${labelId}`;
    if (pending[key]) return;
    const session = sessionSeq;

    setPending(key, true);
    try {
      await api.modifyMessage(id, {
        addLabelIds: add ? [labelId] : [],
        removeLabelIds: add ? [] : [labelId],
      });
      if (session !== sessionSeq) return;

      setLabelLocal(id, labelId, add);
      if (!add && activeQuery === null && selectedFolder === labelId) {
        removeMessageFromList(id, true);
      }
      void refreshLabels(false);
    } catch (err) {
      if (session !== sessionSeq) return;
      pushToast("error", `Не удалось изменить метки: ${normalizeError(err)}`);
    } finally {
      if (session === sessionSeq) setPending(key, false);
    }
  }

  async function saveAttachment(
    message: MessageDetail,
    attachment: AttachmentMeta,
  ) {
    const key = `attach:${message.id}:${attachment.id}`;
    if (pending[key]) return;
    const session = sessionSeq;

    setPending(key, true);
    try {
      const saved = await api.saveAttachment(message.id, attachment);
      if (session !== sessionSeq) return;
      const location = saved?.path || saved?.filename || attachment.filename;
      pushToast("success", `Сохранено: ${location}`);
    } catch (err) {
      if (session !== sessionSeq) return;
      pushToast(
        "error",
        `Не удалось сохранить вложение: ${normalizeError(err)}`,
      );
    } finally {
      if (session === sessionSeq) setPending(key, false);
    }
  }

  // ---------- Compose / reply ----------

  function openCompose() {
    composeReplyTo = null;
    composeOpen = true;
  }

  function openReply(message: MessageDetail) {
    composeReplyTo = message;
    composeOpen = true;
  }

  function closeCompose() {
    composeOpen = false;
    composeReplyTo = null;
  }

  function handleSent(_result: SendResult) {
    closeCompose();
    pushToast("success", "Письмо отправлено");
    void refreshLabels(false);
    void loadView("quiet");
  }

  // ---------- Mount ----------

  onMount(() => {
    unmounted = false;
    void init();

    listen<SyncResult>("mail://changed", (event) => {
      void handleMailChanged(event.payload);
    })
      .then((stop) => {
        if (unmounted) {
          stop();
        } else {
          unlisten = stop;
        }
      })
      .catch(() => {
        // Event subscription is unavailable outside Tauri; ignore.
      });

    return () => {
      unmounted = true;
      unlisten?.();
      unlisten = null;
      for (const timer of toastTimers.values()) clearTimeout(timer);
      toastTimers.clear();
    };
  });
</script>

{#if phase === "loading"}
  <div class="boot-screen" role="status" aria-live="polite">
    <div class="boot-mark" aria-hidden="true">
      <Icon name="mail" size={28} strokeWidth={1.8} />
    </div>
    <div class="boot-brand">Mail Launcher</div>
    <div class="boot-loading">
      <span class="spinner" aria-hidden="true"></span>
      <span>Загружаем почту…</span>
    </div>
  </div>
{:else if phase === "boot_error"}
  <main class="boot-screen">
    <div class="boot-error-card" role="alert">
      <div class="boot-mark error" aria-hidden="true">
        <Icon name="alert-triangle" size={26} />
      </div>
      <h1>Не удалось запустить Mail Launcher</h1>
      <p class="boot-error-text">{bootError}</p>
      <button type="button" class="boot-retry" onclick={() => void init()}>
        <Icon name="refresh" size={16} />
        Повторить
      </button>
    </div>
  </main>
{:else if phase === "welcome"}
  <Welcome
    {loginPending}
    {loginError}
    onLogin={() => void handleLogin()}
  />
{:else if phase === "app"}
  <div class="app-root">
    <Sidebar
      {account}
      {labels}
      selectedFolder={selectedFolder}
      searchActive={activeQuery !== null}
      onCompose={openCompose}
      onSelectFolder={(id) => void selectFolder(id)}
      onLogout={handleLogoutRequest}
    />

    <main class="workspace">
      <Topbar
        bind:value={searchText}
        activeQuery={activeQuery}
        refreshing={topbarRefreshing}
        refreshDisabled={topbarRefreshDisabled}
        onSearch={() => void submitSearch()}
        onClear={handleClearSearch}
        onRefresh={() => void handleRefresh()}
      />

      {#if sessionIssue}
        <div
          class="session-banner"
          role="alert"
          bind:clientHeight={sessionBannerHeight}
        >
          <span class="session-banner-icon" aria-hidden="true">
            <Icon name="alert-triangle" size={17} />
          </span>
          <span class="session-banner-text" title={sessionIssue}>
            Не удалось обновить почту: {sessionIssue}
          </span>
          <div class="session-banner-actions">
            <button
              type="button"
              class="banner-btn"
              onclick={() => void handleRefresh()}
              disabled={refreshing || loadingList || loggingOut}
            >
              {#if refreshing}
                <span class="spinner spinner-sm" aria-hidden="true"></span>
              {/if}
              Повторить
            </button>
            <button
              type="button"
              class="banner-btn primary"
              onclick={() => void handleRelogin()}
              disabled={loggingOut}
            >
              {loggingOut ? "Выходим…" : "Войти заново"}
            </button>
          </div>
        </div>
      {/if}

      <div class="panes">
        <MessageList
          activeQuery={activeQuery}
          folderId={selectedFolder}
          folderTitle={currentFolderTitle}
          folderIcon={currentFolderIcon}
          {messages}
          selectedId={selectedMessageId}
          loading={loadingList}
          refreshing={listRefreshing}
          loaded={listLoaded}
          loadingMore={loadingMore}
          error={listError}
          {nextPageToken}
          source={listSource}
          warning={listWarning}
          {pending}
          resetKey={listResetKey}
          onOpen={(id) => void openMessage(id)}
          onStar={(message) => void toggleStar(message)}
          onLoadMore={() => void loadMoreMessages()}
          onRetry={retryList}
          onRelogin={() => void handleRelogin()}
          onClearSearch={handleClearSearch}
        />

        <Reader
          detail={selectedDetail}
          loading={detailLoading}
          error={detailError}
          {pending}
          {userLabels}
          onRetry={retryDetail}
          onArchive={(detail) => void archiveMessage(detail)}
          onTrash={(detail) => void trashMessage(detail)}
          onStar={(message) => void toggleStar(message)}
          onToggleUnread={(message) => void toggleUnread(message)}
          onToggleLabel={(message, labelId, add) =>
            void toggleLabel(message, labelId, add)}
          onReply={openReply}
          onSaveAttachment={(message, attachment) =>
            void saveAttachment(message, attachment)}
        />
      </div>
    </main>
  </div>

  {#if composeOpen}
    <ComposeModal
      replyTo={composeReplyTo}
      onClose={closeCompose}
      onSent={handleSent}
    />
  {/if}

  {#if logoutConfirm}
    <ConfirmDialog
      title="Выйти из аккаунта?"
      message="Почта и сохранённые данные будут скрыты. Для продолжения работы потребуется снова войти через Google."
      confirmLabel="Выйти"
      cancelLabel="Остаться"
      danger={true}
      pending={loggingOut}
      onConfirm={() => void handleLogoutConfirm()}
      onCancel={handleLogoutCancel}
    />
  {/if}
{/if}

<Toasts {toasts} topOffset={toastTopOffset} ondismiss={dismissToast} />

<style>
  .app-root {
    width: 100%;
    height: 100vh;
    height: 100dvh;
    display: flex;
    overflow: hidden;
    background: var(--bg-app);
  }

  .workspace {
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: var(--bg-app);
  }

  .panes {
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    overflow: hidden;
    background: var(--surface);
  }

  /* ---------- Session error banner ---------- */

  .session-banner {
    flex-shrink: 0;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px 10px;
    padding: 9px 14px 9px 18px;
    border-bottom: 1px solid var(--danger-border);
    background: var(--danger-soft);
    color: var(--danger-text);
    font-size: 12.5px;
    line-height: 1.42;
  }

  .session-banner-icon {
    flex-shrink: 0;
    display: inline-flex;
  }

  .session-banner-text {
    flex: 1 1 260px;
    min-width: 0;
    overflow-wrap: anywhere;
    user-select: text;
  }

  .session-banner-actions {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .banner-btn {
    height: 30px;
    padding: 0 10px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    border-radius: 8px;
    border: 1px solid var(--danger-border);
    background: var(--surface);
    color: var(--danger-text);
    font-size: 12px;
    font-weight: 650;
    white-space: nowrap;
    transition:
      background 0.15s ease,
      border-color 0.15s ease;
  }

  .banner-btn:hover:not(:disabled) {
    background: var(--surface-2);
  }

  .banner-btn.primary {
    background: var(--danger);
    border-color: var(--danger);
    color: #ffffff;
  }

  .banner-btn.primary:hover:not(:disabled) {
    background: var(--danger-hover);
    border-color: var(--danger-hover);
  }

  .banner-btn:disabled {
    opacity: 0.62;
  }

  /* ---------- Boot / fatal error screens ---------- */

  .boot-screen {
    width: 100%;
    height: 100vh;
    height: 100dvh;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 11px;
    padding: 32px;
    overflow-y: auto;
    background:
      radial-gradient(
        800px 500px at 50% 32%,
        var(--accent-soft),
        transparent 70%
      ),
      var(--bg-app);
  }

  .boot-mark {
    width: 60px;
    height: 60px;
    display: grid;
    place-items: center;
    border-radius: 18px;
    background: linear-gradient(140deg, #2f6ff0 0%, #1d4ed8 100%);
    color: #ffffff;
    box-shadow: 0 14px 30px rgba(37, 99, 235, 0.28);
  }

  .boot-mark.error {
    width: 52px;
    height: 52px;
    margin-bottom: 2px;
    border-radius: 16px;
    background: var(--danger-soft);
    color: var(--danger);
    box-shadow: inset 0 0 0 1px var(--danger-border);
  }

  .boot-brand {
    font-family: var(--font-display);
    font-size: 22px;
    font-weight: 750;
    letter-spacing: -0.03em;
    color: var(--text);
  }

  .boot-loading {
    display: flex;
    align-items: center;
    gap: 9px;
    margin-top: 4px;
    font-size: 13px;
    color: var(--text-secondary);
  }

  .boot-loading .spinner {
    width: 16px;
    height: 16px;
    color: var(--accent);
  }

  .boot-error-card {
    width: min(470px, 100%);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    padding: 28px 26px 24px;
    border-radius: 20px;
    border: 1px solid var(--border);
    background: var(--surface);
    box-shadow: var(--shadow-lg);
    text-align: center;
  }

  .boot-error-card h1 {
    margin: 0;
    font-family: var(--font-display);
    font-size: 19px;
    font-weight: 700;
    letter-spacing: -0.02em;
    color: var(--text);
  }

  .boot-error-text {
    margin: 0;
    max-width: 100%;
    font-size: 13px;
    line-height: 1.55;
    color: var(--danger-text);
    overflow-wrap: anywhere;
    user-select: text;
  }

  .boot-retry {
    height: 36px;
    margin-top: 10px;
    padding: 0 15px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    border-radius: 9px;
    border: 1px solid var(--accent);
    background: var(--accent);
    color: var(--on-accent);
    font-size: 13px;
    font-weight: 650;
    transition:
      background 0.15s ease,
      border-color 0.15s ease;
  }

  .boot-retry:hover {
    background: var(--accent-hover);
    border-color: var(--accent-hover);
  }
</style>
