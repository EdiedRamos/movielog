export type HealthStatus = "healthy" | "degraded";

export interface HealthCheckInput {
  readonly requestId?: string;
}

export interface HealthCheckResponse {
  readonly status: HealthStatus;
  readonly databaseConnected: boolean;
  readonly schemaVersion: number;
  readonly journalMode: string;
  readonly appDataDir: string;
  readonly checkedAtUtc: string;
  readonly requestId: string | null;
}

export function isHealthCheckResponse(value: unknown): value is HealthCheckResponse {
  if (typeof value !== "object" || value === null) {
    return false;
  }

  const record = value as Record<string, unknown>;
  const validStatus = record["status"] === "healthy" || record["status"] === "degraded";
  const validRequestId =
    record["requestId"] === null || typeof record["requestId"] === "string";

  return (
    validStatus &&
    typeof record["databaseConnected"] === "boolean" &&
    typeof record["schemaVersion"] === "number" &&
    typeof record["journalMode"] === "string" &&
    typeof record["appDataDir"] === "string" &&
    typeof record["checkedAtUtc"] === "string" &&
    validRequestId
  );
}
