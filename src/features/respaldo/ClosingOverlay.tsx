import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";

/** Evento que emite el backend al empezar el respaldo al cerrar. */
const EVENTO_RESPALDO_AL_CERRAR = "respaldo-al-cerrar";

/**
 * Cubre la ventana mientras corre el respaldo al cerrar. No tiene botón: la
 * aplicación se cierra sola al terminar el respaldo o al vencer el tiempo
 * límite (30 s).
 */
export function ClosingOverlay() {
  const [visible, setVisible] = useState(false);

  useEffect(() => {
    const dejarDeEscuchar = listen(EVENTO_RESPALDO_AL_CERRAR, () => setVisible(true));
    return () => {
      void dejarDeEscuchar.then((dejar) => dejar());
    };
  }, []);

  if (!visible) return null;

  return (
    <div
      role="alertdialog"
      aria-live="assertive"
      aria-label="Respaldando antes de cerrar"
      className="fixed inset-0 z-50 flex items-center justify-center bg-slate-900/70"
    >
      <div className="flex items-center gap-4 rounded-lg bg-white px-8 py-6 shadow-xl">
        <span className="h-6 w-6 animate-spin rounded-full border-4 border-sky-200 border-t-sky-700" />
        <div>
          <p className="text-lg font-semibold text-slate-800">Respaldando…</p>
          <p className="text-sm text-slate-500">La aplicación se cerrará al terminar.</p>
        </div>
      </div>
    </div>
  );
}
