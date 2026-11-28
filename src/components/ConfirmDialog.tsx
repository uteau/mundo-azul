import { useEffect, type ReactNode } from "react";

interface Props {
  abierto: boolean;
  titulo: string;
  children: ReactNode;
  textoConfirmar?: string;
  /** Botón de confirmar en rojo (eliminaciones). */
  peligro?: boolean;
  ocupado?: boolean;
  onConfirmar: () => void;
  onCancelar: () => void;
}

/** Diálogo de confirmación. Toda eliminación pasa por aquí (§6.4). `Esc` cancela. */
export function ConfirmDialog({
  abierto,
  titulo,
  children,
  textoConfirmar = "Confirmar",
  peligro = false,
  ocupado = false,
  onConfirmar,
  onCancelar,
}: Props) {
  useEffect(() => {
    if (!abierto) return;
    const alTeclear = (e: KeyboardEvent) => {
      if (e.key === "Escape") onCancelar();
    };
    window.addEventListener("keydown", alTeclear);
    return () => window.removeEventListener("keydown", alTeclear);
  }, [abierto, onCancelar]);

  if (!abierto) return null;
  return (
    <div className="fixed inset-0 z-40 flex items-center justify-center bg-slate-900/40" onClick={onCancelar}>
      <div
        role="alertdialog"
        aria-modal="true"
        aria-label={titulo}
        className="w-full max-w-md rounded-lg bg-white p-6 shadow-xl"
        onClick={(e) => e.stopPropagation()}
      >
        <h2 className="mb-3 text-lg font-semibold text-slate-800">{titulo}</h2>
        <div className="mb-6 space-y-2 text-sm text-slate-600">{children}</div>
        <div className="flex justify-end gap-2">
          <button
            type="button"
            onClick={onCancelar}
            className="rounded-md border border-slate-300 px-4 py-2 text-sm hover:bg-slate-50"
          >
            Cancelar
          </button>
          <button
            type="button"
            autoFocus
            disabled={ocupado}
            onClick={onConfirmar}
            className={`rounded-md px-4 py-2 text-sm font-medium text-white disabled:opacity-50 ${
              peligro ? "bg-red-600 hover:bg-red-700" : "bg-sky-700 hover:bg-sky-800"
            }`}
          >
            {textoConfirmar}
          </button>
        </div>
      </div>
    </div>
  );
}
