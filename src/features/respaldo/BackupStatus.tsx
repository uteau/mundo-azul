import { Link } from "react-router-dom";
import { formatearFechaHora, useEstadoRespaldo, useRespaldarAhora } from "./api";

/** Pie de la barra lateral: estado del último respaldo y "Respaldar ahora". */
export function BackupStatus() {
  const { data: estado } = useEstadoRespaldo();
  const respaldar = useRespaldarAhora();

  if (!estado) return null;

  return (
    <div className="m-3 rounded-md bg-sky-950/60 p-3 text-xs">
      {estado.carpeta === null ? (
        <p className="font-semibold text-amber-300">
          Sin carpeta de respaldo.{" "}
          <Link to="/respaldo" className="underline">
            Configurar
          </Link>
        </p>
      ) : (
        <>
          {estado.ultimo_error && (
            <p className="mb-1 font-semibold text-red-300" title={estado.ultimo_error.mensaje}>
              El último respaldo falló ({formatearFechaHora(estado.ultimo_error.fecha)}).
            </p>
          )}
          <p className="text-sky-200">
            Último respaldo:{" "}
            {estado.ultimo_ok ? formatearFechaHora(estado.ultimo_ok) : "nunca"}
          </p>
          <button
            type="button"
            onClick={() => respaldar.mutate()}
            disabled={respaldar.isPending}
            className="mt-2 w-full rounded bg-sky-700 px-2 py-1 font-semibold text-white hover:bg-sky-600 disabled:opacity-60"
          >
            {respaldar.isPending ? "Respaldando…" : "Respaldar ahora"}
          </button>
        </>
      )}
    </div>
  );
}
