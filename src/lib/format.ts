import type { IconName } from "./icons";
import type { Label, MessageSummary } from "./types";

export const SYSTEM_LABELS: Record<string, string> = {
  INBOX: "Входящие",
  STARRED: "Помеченные",
  SENT: "Отправленные",
  DRAFT: "Черновики",
  SPAM: "Спам",
  TRASH: "Корзина",
  UNREAD: "Непрочитанные",
  IMPORTANT: "Важные",
};

export interface SystemFolderDef {
  id: "INBOX" | "STARRED" | "SENT" | "DRAFT" | "SPAM" | "TRASH";
  label: string;
  icon: IconName;
}

export const SYSTEM_FOLDERS: readonly SystemFolderDef[] = [
  { id: "INBOX", label: "Входящие", icon: "inbox" },
  { id: "STARRED", label: "Помеченные", icon: "star" },
  { id: "SENT", label: "Отправленные", icon: "send" },
  { id: "DRAFT", label: "Черновики", icon: "file-text" },
  { id: "SPAM", label: "Спам", icon: "alert-octagon" },
  { id: "TRASH", label: "Корзина", icon: "trash" },
];

export function folderIconName(id: string): IconName {
  const folder = SYSTEM_FOLDERS.find((item) => item.id === id);
  return folder ? folder.icon : "tag";
}

/** Human folder title. System ids always use the Russian fallback names. */
export function folderTitle(id: string, labels: Label[] = []): string {
  if (SYSTEM_LABELS[id]) return SYSTEM_LABELS[id]!;
  const label = labels.find((item) => item.id === id);
  if (label) return labelDisplayName(label);
  return id || "Письма";
}

export function labelDisplayName(label: Label): string {
  const name = label.name?.trim();
  if (name) return name;
  return SYSTEM_LABELS[label.id] ?? label.id ?? "Метка";
}

/** Unread badge for the sidebar. Drafts show their total count, like Gmail. */
export function folderUnreadCount(id: string, labels: Label[]): number {
  const label = labels.find((item) => item.id === id);
  if (!label) return 0;
  if (id === "DRAFT") return Math.max(0, label.messagesTotal ?? 0);
  if (id === "INBOX" || id === "SPAM") {
    return Math.max(0, label.messagesUnread ?? 0);
  }
  return 0;
}

export function formatCount(value: number): string {
  if (!Number.isFinite(value) || value <= 0) return "0";
  if (value > 9999) return "9999+";
  return Math.floor(value).toLocaleString("ru-RU");
}

export interface ParsedAddress {
  /** Display name, or the raw address when no angle brackets are present. */
  name: string;
  /** Email address when written as "Name <email>", otherwise an empty string. */
  email: string;
}

export function parseAddress(raw: string): ParsedAddress {
  const value = (raw ?? "").trim();
  if (!value) return { name: "", email: "" };

  const match = value.match(/<([^<>]+)>/);
  if (match) {
    const email = (match[1] ?? "").trim();
    const before = value.slice(0, match.index ?? 0).trim();
    const name = before.replace(/^["']|["']$/g, "").trim();
    return { name: name || email, email };
  }

  return { name: value, email: "" };
}

export function senderDisplayName(raw: string): string {
  const parsed = parseAddress(raw);
  return parsed.name || parsed.email || "Неизвестный отправитель";
}

/** Extract a plain email address for the To field of a reply. */
export function extractEmail(raw: string): string {
  const parsed = parseAddress(raw);
  return (parsed.email || parsed.name).trim();
}

export function makeReplySubject(subject: string): string {
  const trimmed = (subject ?? "").trim();
  if (!trimmed) return "Re:";
  if (/^re:/i.test(trimmed)) return trimmed;
  return `Re: ${trimmed}`;
}

const AVATAR_PALETTE = [
  { bg: "#dbeafe", fg: "#1e40af" },
  { bg: "#ede9fe", fg: "#5b21b6" },
  { bg: "#dcfce7", fg: "#166534" },
  { bg: "#ffedd5", fg: "#9a3412" },
  { bg: "#fce7f3", fg: "#9d174d" },
  { bg: "#cffafe", fg: "#155e75" },
  { bg: "#fef3c7", fg: "#92400e" },
  { bg: "#e0e7ff", fg: "#3730a3" },
  { bg: "#fae8ff", fg: "#86198f" },
  { bg: "#d1fae5", fg: "#065f46" },
  { bg: "#fee2e2", fg: "#991b1b" },
  { bg: "#e2e8f0", fg: "#334155" },
] as const;

const LABEL_PALETTE = [
  "#3b82f6",
  "#8b5cf6",
  "#10b981",
  "#f59e0b",
  "#ec4899",
  "#06b6d4",
  "#ef4444",
  "#6366f1",
  "#14b8a6",
  "#f97316",
] as const;

function hashString(value: string): number {
  let hash = 2166136261;
  for (const char of value) {
    hash ^= char.codePointAt(0) ?? 0;
    hash = Math.imul(hash, 16777619);
  }
  return hash >>> 0;
}

export function avatarColor(seed: string): { bg: string; fg: string } {
  const index = hashString(seed || "mail") % AVATAR_PALETTE.length;
  return AVATAR_PALETTE[index]!;
}

export function labelColor(seed: string): string {
  const index = hashString(seed || "label") % LABEL_PALETTE.length;
  return LABEL_PALETTE[index]!;
}

function firstCharacter(word: string): string {
  return Array.from(word)[0] ?? "";
}

export function initialsFor(raw: string): string {
  const parsed = parseAddress(raw);
  const source = parsed.email ? parsed.email.split("@")[0] || parsed.email : parsed.name;
  if (!source) return "?";

  const words = source
    .replace(/["'«»<>()]/g, " ")
    .split(/[\s._-]+/)
    .filter(Boolean);

  if (words.length >= 2) {
    return (firstCharacter(words[0]!) + firstCharacter(words[1]!)).toUpperCase();
  }

  const single = Array.from(words[0] ?? source).filter((ch) =>
    /[\p{L}\p{N}]/u.test(ch),
  );
  const take = parsed.email ? 2 : 1;
  return single.slice(0, take).join("").toUpperCase() || "?";
}

const MONTHS_SHORT = [
  "янв.",
  "февр.",
  "мар.",
  "апр.",
  "мая",
  "июн.",
  "июл.",
  "авг.",
  "сен.",
  "окт.",
  "нояб.",
  "дек.",
];

const MONTHS_GENITIVE = [
  "января",
  "февраля",
  "марта",
  "апреля",
  "мая",
  "июня",
  "июля",
  "августа",
  "сентября",
  "октября",
  "ноября",
  "декабря",
];

function pad2(value: number): string {
  return value < 10 ? `0${value}` : String(value);
}

/** internalDate (ms) is primary; the raw Date header is the fallback. */
export function resolveDate(internalDate: number, fallbackDate?: string): Date | null {
  if (typeof internalDate === "number" && Number.isFinite(internalDate) && internalDate > 0) {
    const fromInternal = new Date(internalDate);
    if (!Number.isNaN(fromInternal.getTime())) return fromInternal;
  }
  if (fallbackDate) {
    const parsed = Date.parse(fallbackDate);
    if (!Number.isNaN(parsed)) return new Date(parsed);
  }
  return null;
}

function isSameDay(a: Date, b: Date): boolean {
  return (
    a.getFullYear() === b.getFullYear() &&
    a.getMonth() === b.getMonth() &&
    a.getDate() === b.getDate()
  );
}

/**
 * Today -> HH:mm, same year -> day + short Russian month, older -> dd.MM.yyyy.
 */
export function formatMessageDate(
  internalDate: number,
  fallbackDate?: string,
  now: Date = new Date(),
): string {
  const date = resolveDate(internalDate, fallbackDate);
  if (!date) return (fallbackDate ?? "").trim();

  if (isSameDay(date, now)) {
    return `${pad2(date.getHours())}:${pad2(date.getMinutes())}`;
  }
  if (date.getFullYear() === now.getFullYear()) {
    return `${date.getDate()} ${MONTHS_SHORT[date.getMonth()]}`;
  }
  return `${pad2(date.getDate())}.${pad2(date.getMonth() + 1)}.${date.getFullYear()}`;
}

export function formatFullDate(internalDate: number, fallbackDate?: string): string {
  const date = resolveDate(internalDate, fallbackDate);
  if (!date) return (fallbackDate ?? "").trim();
  return `${date.getDate()} ${MONTHS_GENITIVE[date.getMonth()]} ${date.getFullYear()}, ${pad2(date.getHours())}:${pad2(date.getMinutes())}`;
}

export function messageIsoDate(internalDate: number, fallbackDate?: string): string | undefined {
  return resolveDate(internalDate, fallbackDate)?.toISOString();
}

export function formatFileSize(bytes: number): string {
  const units = ["Б", "КБ", "МБ", "ГБ", "ТБ"];
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 Б";

  let value = bytes;
  let unitIndex = 0;
  while (value >= 1024 && unitIndex < units.length - 1) {
    value /= 1024;
    unitIndex += 1;
  }

  if (unitIndex === 0) return `${Math.round(value)} ${units[unitIndex]}`;
  const formatted = value.toLocaleString("ru-RU", { maximumFractionDigits: 1 });
  return `${formatted} ${units[unitIndex]}`;
}

export function formatNewMailToast(messages: MessageSummary[]): string {
  if (messages.length === 1) {
    const subject = messages[0]?.subject?.trim() || "(без темы)";
    return `Новое письмо: ${subject}`;
  }
  return `Новых писем: ${messages.length}`;
}

const EMAIL_FRAME_STYLE = `
      :root { color-scheme: light; }
      html { background: #ffffff; }
      body { margin: 0; padding: 20px 22px 26px; color: #1f2328; background: #ffffff; font-family: "Segoe UI", system-ui, -apple-system, BlinkMacSystemFont, "Helvetica Neue", Arial, sans-serif; font-size: 14px; line-height: 1.56; overflow-wrap: anywhere; word-break: break-word; -webkit-text-size-adjust: 100%; }
      img { max-width: 100%; height: auto; }
      table { max-width: 100%; }
      a { color: #2563eb; }
      pre { white-space: pre-wrap; overflow-wrap: anywhere; font-family: inherit; }
      blockquote { margin: 0 0 0 12px; padding-left: 14px; border-left: 3px solid #d7dce5; color: #4b5563; }
      hr { border: 0; border-top: 1px solid #e5e7eb; }
    `;

/**
 * Wrap untrusted email HTML in a srcdoc document for an iframe with sandbox="".
 * CSP allows inline formatting styles and images, while blocking scripts,
 * frames, objects, forms, and network connections. The base target keeps links
 * from replacing the email; sandboxing without allow-popups makes them inert.
 */
export function buildEmailSrcdoc(html: string): string {
  return [
    "<!doctype html>",
    '<html lang="ru"><head><meta charset="utf-8">',
    '<base target="_blank">',
    '<meta http-equiv="Content-Security-Policy" content="default-src \'none\'; img-src http: https: data: blob: cid:; style-src \'unsafe-inline\'; font-src data:; media-src http: https: data: blob:; frame-src \'none\'; child-src \'none\'; object-src \'none\'; script-src \'none\'; connect-src \'none\'; form-action \'none\'; base-uri \'none\'">',
    '<meta name="referrer" content="no-referrer">',
    '<meta name="color-scheme" content="light">',
    `<style>${EMAIL_FRAME_STYLE}</style>`,
    `</head><body>${html}</body></html>`,
  ].join("");
}
