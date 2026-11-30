import { useEffect, useState } from "react";
import { cerrarToast, suscribirToasts, type Toast } from "../lib/toast";

/** Muestra los toasts activos en la esquina inferior derecha. */
export function Toaster() {
  const [toasts, setToasts] = useState<Toast[]>([]);
  useEffect(() => suscribirToasts(setToasts), []);

  return (
    <div className="fixed bottom-4 right-4 z-50 flex w-96 flex-col gap-2" aria-live="assertive">
      {toasts.map((t) => (
        <div
          key={t.id}
          role={t.tipo === "error" ? "alert" : "status"}
          className={`flex items-start gap-3 rounded-lg px-4 py-3 text-sm text-white shadow-lg ${
            t.tipo === "error" ? "bg-red-600" : "bg-emerald-600"
          }`}
        >
          <p className="flex-1">{t.mensaje}</p>
          <button
            type="button"
            onClick={() => cerrarToast(t.id)}
            className="font-bold opacity-80 hover:opacity-100"
            aria-label="Cerrar"
          >
            ×
          </button>
        </div>
      ))}
    </div>
  );
}
