import { invoke, isTauri } from "@tauri-apps/api/core";

import { TauriCommandError, isApiErrorPayload } from "@/shared/types/api";

type ResponseValidator<T> = (value: unknown) => value is T;

/**
 * Centralized, strictly typed Tauri IPC client.
 * Validates runtime availability, normalizes backend AppError responses,
 * and verifies deserialized response shapes before returning them to features.
 */
export async function invokeCommand<
  TResponse,
  TArgs extends Record<string, unknown> = Record<string, never>,
>(
  command: string,
  validateResponse: ResponseValidator<TResponse>,
  args?: TArgs,
): Promise<TResponse> {
  if (!isTauri()) {
    throw new TauriCommandError(
      "RUNTIME_UNAVAILABLE",
      "Desktop runtime not detected. Launch MovieLog inside Tauri to connect to the Rust backend and local SQLite database.",
    );
  }

  try {
    const rawResult: unknown = args ? await invoke(command, args) : await invoke(command);

    if (!validateResponse(rawResult)) {
      throw new TauriCommandError(
        "INVALID_RESPONSE",
        `Received an unexpected payload format from command '${command}'.`,
      );
    }

    return rawResult;
  } catch (error: unknown) {
    if (error instanceof TauriCommandError) {
      throw error;
    }

    if (isApiErrorPayload(error)) {
      throw new TauriCommandError(error.code, error.message);
    }

    if (error instanceof Error) {
      throw new TauriCommandError("IPC_ERROR", error.message);
    }

    throw new TauriCommandError(
      "UNKNOWN_ERROR",
      "An unexpected error occurred while communicating with the local backend.",
    );
  }
}
