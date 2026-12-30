export type BadgeTone = "healthy" | "degraded" | "checking" | "error";

interface StatusBadgeProps {
  readonly tone: BadgeTone;
  readonly label: string;
}

const TONE_STYLES: Record<BadgeTone, { container: string; dot: string }> = {
  healthy: {
    container: "border-emerald-500/30 bg-emerald-500/10 text-emerald-300",
    dot: "bg-emerald-400",
  },
  degraded: {
    container: "border-amber-500/30 bg-amber-500/10 text-amber-300",
    dot: "bg-amber-400",
  },
  checking: {
    container: "border-indigo-500/30 bg-indigo-500/10 text-indigo-300",
    dot: "bg-indigo-400 animate-pulse",
  },
  error: {
    container: "border-rose-500/30 bg-rose-500/10 text-rose-300",
    dot: "bg-rose-400",
  },
};

export function StatusBadge({ tone, label }: StatusBadgeProps) {
  const styles = TONE_STYLES[tone];

  return (
    <span
      role="status"
      aria-live="polite"
      className={`inline-flex items-center gap-2 rounded-full border px-3 py-1 text-xs font-medium tracking-wide ${styles.container}`}
    >
      <span className={`h-2 w-2 rounded-full ${styles.dot}`} aria-hidden="true" />
      {label}
    </span>
  );
}
