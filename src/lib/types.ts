export type LabelType = "system" | "user";

export interface Label {
  id: string;
  name: string;
  type: LabelType;
  messagesTotal: number;
  messagesUnread: number;
}

export interface AccountProfile {
  email: string;
  messagesTotal: number;
  threadsTotal: number;
  historyId: string;
}

export interface MessageSummary {
  id: string;
  threadId: string;
  from: string;
  to: string;
  subject: string;
  snippet: string;
  date: string;
  internalDate: number;
  labelIds: string[];
  isUnread: boolean;
  isStarred: boolean;
  hasAttachments: boolean;
}

export interface AttachmentMeta {
  id: string;
  filename: string;
  mimeType: string;
  size: number;
}

export interface MessageDetail extends MessageSummary {
  cc: string;
  bcc: string;
  messageIdHeader: string;
  references: string;
  bodyText: string;
  bodyHtml: string | null;
  attachments: AttachmentMeta[];
}

export interface MessagePage {
  messages: MessageSummary[];
  nextPageToken: string | null;
  source: "network" | "cache";
  warning: string | null;
}

export interface Bootstrap {
  signedIn: boolean;
  account: AccountProfile | null;
  labels: Label[];
  messages: MessageSummary[];
}

export interface SendAttachmentInput {
  filename: string;
  mimeType: string;
  dataBase64: string;
}

export interface SendMessageInput {
  to: string;
  cc: string;
  bcc: string;
  subject: string;
  body: string;
  threadId: string | null;
  inReplyTo: string | null;
  references: string | null;
  attachments: SendAttachmentInput[];
}

export interface SendResult {
  id: string;
  threadId: string;
}

export interface SavedAttachment {
  path: string;
  filename: string;
}

export interface SyncResult {
  newMessages: MessageSummary[];
}

export type ToastKind = "success" | "error" | "info";

export interface Toast {
  id: number;
  kind: ToastKind;
  message: string;
}

export type ListSource = "network" | "cache" | null;
