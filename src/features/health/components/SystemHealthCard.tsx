import { useHealthCheck } from "@/features/health/hooks/useHealthCheck";
import { Card } from "@/shared/components/Card";
import { type BadgeTone, StatusBadge } from "@/shared/components/StatusBadge";

function resolveBadgeState(
  isLoading: boolean,
  hasError: boolean,
  status?: "healthy" | "degraded",
): { tone: BadgeTone; label: string } {
  if (isLoading) {
    return { tone: "checking", label: "Checking connection..." };
  }
  if (hasError) {
    return { tone: "error", label: "Connection unavailable" };
  }
  if (status === "healthy") {
    return { tone: "healthy", label: "Backend & SQLite Connected" };
  }
  return { tone: "degraded", label: "Degraded" };
}

export function SystemHealthCard() {
  const { data, error, isLoading, recheck } = useHealthCheck();
  const badge = resolveBadgeState(isLoading, error !== null, data?.status);

  return (
    <Card className="w-full max-w-xl">
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-zinc-800/80 pb-4">
        <div>
          <h2 className="text-sm font-semibold tracking-wide text-zinc-200 uppercase">
            System Status
          </h2>
          <p className="mt-0.5 text-xs text-zinc-400">
            Live local IPC &amp; SQLite connectivity check
          </p>
        </div>
        <StatusBadge tone={badge.tone} label={badge.label} />
      </div>

      {error ? (
        <div
          role="alert"
          className="mt-4 rounded-xl border border-rose-500/25 bg-rose-950/30 p-4 text-sm text-rose-200"
        >
          <p className="font-medium text-rose-300">{error.code}</p>
          <p className="mt-1 text-xs leading-relaxed text-rose-200/85">{error.message}</p>
        </div>
      ) : (
        <dl className="mt-4 grid grid-cols-1 gap-3 sm:grid-cols-2">
          <div className="rounded-xl border border-zinc-800/70 bg-zinc-950/60 p-3.5">
            <dt className="text-xs font-medium text-zinc-400">SQLite Connection</dt>
            <dd className="mt-1 text-sm font-semibold text-zinc-100">
              {isLoading ? "Verifying..." : data?.databaseConnected ? "Online (SELECT 1)" : "Offline"}
            </dd>
          </div>

          <div className="rounded-xl border border-zinc-800/70 bg-zinc-950/60 p-3.5">
            <dt className="text-xs font-medium text-zinc-400">Schema &amp; Journal</dt>
            <dd className="mt-1 text-sm font-semibold text-zinc-100">
              {isLoading
                ? "Checking..."
                : data
                  ? `v${data.schemaVersion} · ${data.journalMode.toUpperCase()}`
                  : "—"}
            </dd>
          </div>

          <div className="rounded-xl border border-zinc-800/70 bg-zinc-950/60 p-3.5 sm:col-span-2">
            <dt className="text-xs font-medium text-zinc-400">Local Data Directory</dt>
            <dd
              title={data?.appDataDir ?? undefined}
              className="mt-1 truncate font-mono text-xs text-zinc-300"
            >
              {isLoading ? "Resolving..." : data?.appDataDir ?? "—"}
            </dd>
          </div>
        </dl>
      )}

      <div className="mt-5 flex items-center justify-between gap-4 border-t border-zinc-800/70 pt-4">
        <p className="text-xs text-zinc-500">
          {data ? `Last checked (UTC): ${data.checkedAtUtc}` : "Awaiting diagnostics response"}
        </p>
        <button
          type="button"
          onClick={recheck}
          disabled={isLoading}
          className="inline-flex cursor-pointer items-center justify-center rounded-lg border border-zinc-700/80 bg-zinc-800/80 px-3.5 py-1.5 text-xs font-medium text-zinc-100 transition hover:border-indigo-400/50 hover:bg-zinc-800 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-400 disabled:cursor-not-allowed disabled:opacity-50"
        >
          {isLoading ? "Checking..." : "Re-check"}
        </button>
      </div>
    </Card>
  );
}
