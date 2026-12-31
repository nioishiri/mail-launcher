import { invoke } from "@tauri-apps/api/core";
import type {
  AccountProfile,
  AttachmentMeta,
  Bootstrap,
  Label,
  MessageDetail,
  MessagePage,
  MessageSummary,
  SavedAttachment,
  SendMessageInput,
  SendResult,
  SyncResult,
} from "./types";

/** Turn whatever Tauri rejected with into a readable Russian-facing string. */
export function normalizeError(error: unknown): string {
  if (typeof error === "string") {
    return error.trim() || "Неизвестная ошибка";
  }
  if (error instanceof Error) {
    return error.message.trim() || "Неизвестная ошибка";
  }
  if (error && typeof error === "object") {
    const maybe = error as { message?: unknown; error?: unknown };
    if (typeof maybe.message === "string" && maybe.message.trim()) {
      return maybe.message.trim();
    }
    if (typeof maybe.error === "string" && maybe.error.trim()) {
      return maybe.error.trim();
    }
    try {
      const serialized = JSON.stringify(error);
      if (serialized && serialized !== "{}") return serialized;
    } catch {
      // Fall through to String().
    }
  }
  const text = String(error ?? "").trim();
  return text || "Неизвестная ошибка";
}

export interface ListMessagesArgs {
  labelId?: string | null;
  query?: string | null;
  pageToken?: string | null;
}

export interface ModifyMessageArgs {
  addLabelIds?: string[];
  removeLabelIds?: string[];
}

/**
 * Typed wrappers around the Tauri backend commands. Payload keys are camelCase
 * and match the documented backend contract exactly.
 */
export const api = {
  bootstrap(): Promise<Bootstrap> {
    return invoke<Bootstrap>("bootstrap");
  },

  startLogin(): Promise<AccountProfile> {
    return invoke<AccountProfile>("start_login");
  },

  logout(): Promise<null> {
    return invoke<null>("logout");
  },

  listLabels(): Promise<Label[]> {
    return invoke<Label[]>("list_labels");
  },

  listMessages(args: ListMessagesArgs = {}): Promise<MessagePage> {
    return invoke<MessagePage>("list_messages", {
      labelId: args.labelId ?? null,
      query: args.query ?? null,
      pageToken: args.pageToken ?? null,
    });
  },

  getMessage(messageId: string): Promise<MessageDetail> {
    return invoke<MessageDetail>("get_message", { messageId });
  },

  sendMessage(input: SendMessageInput): Promise<SendResult> {
    return invoke<SendResult>("send_message", { input });
  },

  modifyMessage(
    messageId: string,
    args: ModifyMessageArgs = {},
  ): Promise<MessageSummary> {
    return invoke<MessageSummary>("modify_message", {
      messageId,
      addLabelIds: args.addLabelIds ?? [],
      removeLabelIds: args.removeLabelIds ?? [],
    });
  },

  trashMessage(messageId: string): Promise<null> {
    return invoke<null>("trash_message", { messageId });
  },

  saveAttachment(
    messageId: string,
    attachment: Pick<AttachmentMeta, "id" | "filename">,
  ): Promise<SavedAttachment> {
    return invoke<SavedAttachment>("save_attachment", {
      messageId,
      attachmentId: attachment.id,
      filename: attachment.filename,
    });
  },

  syncNow(): Promise<SyncResult> {
    return invoke<SyncResult>("sync_now");
  },
};
