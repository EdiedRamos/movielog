import type { ReactNode } from "react";

interface CardProps {
  readonly children: ReactNode;
  readonly className?: string;
}

export function Card({ children, className = "" }: CardProps) {
  return (
    <section
      className={`rounded-2xl border border-zinc-800/80 bg-zinc-900/70 p-6 shadow-2xl shadow-black/40 backdrop-blur-sm ${className}`}
    >
      {children}
    </section>
  );
}
