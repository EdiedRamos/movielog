import { SystemHealthCard } from "@/features/health/components/SystemHealthCard";

export function App() {
  return (
    <main className="relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-zinc-950 px-6 py-12 text-zinc-100">
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-0 bg-[radial-gradient(circle_at_top,rgba(99,102,241,0.12),transparent_55%)]"
      />

      <div className="relative z-10 flex w-full max-w-xl flex-col items-center gap-8">
        <header className="text-center">
          <p className="inline-flex items-center rounded-full border border-indigo-500/25 bg-indigo-500/10 px-3 py-1 text-xs font-medium tracking-wider text-indigo-300 uppercase">
            Offline-First Desktop Foundation
          </p>
          <h1 className="mt-4 text-4xl font-bold tracking-tight text-zinc-50 sm:text-5xl">
            MovieLog
          </h1>
          <p className="mt-3 text-base text-zinc-400">
            Interactive English learning through local .mkv movies.
          </p>
        </header>

        <SystemHealthCard />

        <footer className="text-center text-xs text-zinc-500">
          Phase 1 · Clean Architecture · SQLite WAL · Least-Privilege Security
        </footer>
      </div>
    </main>
  );
}
