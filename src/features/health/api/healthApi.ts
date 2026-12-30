import { invokeCommand } from "@/shared/api/tauriClient";
import {
  type HealthCheckInput,
  type HealthCheckResponse,
  isHealthCheckResponse,
} from "@/features/health/types/health";

/**
 * Invokes the Rust backend `health_check` command to verify SQLite connectivity,
 * active schema migration version, WAL mode, and sanitized app data path.
 */
export async function fetchSystemHealth(
  input?: HealthCheckInput,
): Promise<HealthCheckResponse> {
  return invokeCommand<HealthCheckResponse, { input?: HealthCheckInput }>(
    "health_check",
    isHealthCheckResponse,
    input ? { input } : undefined,
  );
}
