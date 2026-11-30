import type { ReactNode } from "react";

export function PageHeader({ titulo, children }: { titulo: string; children?: ReactNode }) {
  return (
    <header className="mb-6 flex items-center justify-between">
      <h1 className="text-2xl font-semibold text-slate-800">{titulo}</h1>
      {children && <div className="flex gap-2">{children}</div>}
    </header>
  );
}
