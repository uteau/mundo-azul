// Editor guía × servicio de las asignaciones del día (RF-15, ADR-0001) con su
// cuadre en vivo. Guarda el conjunto completo: el backend lo reemplaza en una
// transacción y fija las comisiones (ADR-0003).
import { useMemo, useState } from "react";
import { mostrarToast } from "../../lib/toast";
import { usePersonal } from "../personal/api";
import { useServicios } from "../servicios/api";
import { useAsignacionesGuardar, type AsignacionInput, type CuadreServicio, type Dia } from "./api";
import { CuadreServicios, textoDescuadre } from "./CuadreServicios";

const clave = (guia: number, servicio: number) => `${guia}-${servicio}`;

/** Cantidades del editor por par guía × servicio; vacío = sin asignación. */
type Borrador = Record<string, number | null>;

function borradorDesde(dia: Dia): Borrador {
  return Object.fromEntries(dia.asignaciones.map((a) => [clave(a.guia_id, a.servicio_id), a.cantidad]));
}

export function AsignacionesEditor({ dia }: { dia: Dia }) {
  const { data: guiasTodos } = usePersonal("guia", true);
  const { data: serviciosTodos } = useServicios(true);
  const guardar = useAsignacionesGuardar();
  const [borrador, setBorrador] = useState<Borrador>(() => borradorDesde(dia));
  const [extras, setExtras] = useState<number[]>([]);

  // RN-44: se ofrecen los activos y los que ya tienen asignaciones en el día.
  const guias = useMemo(() => {
    const conAsignaciones = new Set(dia.asignaciones.map((a) => a.guia_id));
    return (guiasTodos ?? []).filter((g) => g.activo || conAsignaciones.has(g.id));
  }, [guiasTodos, dia]);

  // Columnas: servicios con ventas o asignaciones en el día, más los agregados.
  const columnas = useMemo(() => {
    const ids = new Set([...dia.cuadre.map((c) => c.servicio_id), ...extras]);
    return (serviciosTodos ?? []).filter((s) => ids.has(s.id));
  }, [serviciosTodos, dia, extras]);
  const agregables = (serviciosTodos ?? []).filter((s) => s.activo && !columnas.some((c) => c.id === s.id));

  const input: AsignacionInput[] = Object.entries(borrador).flatMap(([k, cantidad]) => {
    if (cantidad === null) return [];
    const [guia_id, servicio_id] = k.split("-").map(Number);
    return [{ guia_id, servicio_id, cantidad }];
  });
  const guardado = borradorDesde(dia);
  const cambiado =
    Object.keys({ ...guardado, ...borrador }).some((k) => (guardado[k] ?? null) !== (borrador[k] ?? null));

  // Cuadre en vivo: las que bucearon vienen del día; las asignadas, del borrador.
  const cuadreVivo: CuadreServicio[] = columnas.map((s) => {
    const bucearon = dia.cuadre.find((c) => c.servicio_id === s.id)?.bucearon ?? 0;
    const asignadas = input.filter((a) => a.servicio_id === s.id).reduce((t, a) => t + a.cantidad, 0);
    return { servicio_id: s.id, servicio_nombre: s.nombre, bucearon, asignadas, diferencia: asignadas - bucearon };
  });

  async function enviar() {
    try {
      const cuadre = await guardar.mutateAsync({ fecha: dia.fecha, asignaciones: input });
      const descuadres = cuadre.filter((c) => c.diferencia !== 0);
      mostrarToast(
        descuadres.length === 0
          ? "Asignaciones guardadas. El día cuadra."
          : `Asignaciones guardadas, pero el día queda descuadrado: ${descuadres
              .map((c) => `${c.servicio_nombre} (${textoDescuadre(c)})`)
              .join(", ")}.`,
        "exito",
      );
    } catch {
      // El toast global muestra la regla que no se cumple; el borrador queda.
    }
  }

  return (
    <div className="grid gap-6 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
      <form
        aria-label="Asignaciones del día"
        onSubmit={(e) => {
          e.preventDefault();
          void enviar();
        }}
        onKeyDown={(e) => {
          if (e.key === "Escape" && cambiado) {
            e.preventDefault();
            setBorrador(guardado);
          }
        }}
      >
        {guias.length === 0 ? (
          <p className="text-sm text-slate-500">No hay guías activos. Agrégalos en Personal.</p>
        ) : (
          <div className="overflow-x-auto">
            <table className="text-sm">
              <thead>
                <tr className="text-left text-xs text-slate-500">
                  <th className="py-2 pr-4 font-medium">Guía</th>
                  {columnas.map((s) => (
                    <th key={s.id} className="px-2 py-2 text-center font-medium">
                      {s.nombre}
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {guias.map((g) => (
                  <tr key={g.id} className="border-t border-slate-100">
                    <td className="py-1.5 pr-4 whitespace-nowrap">
                      {g.nombre}
                      {g.es_dueno && <span className="ml-1 text-xs text-slate-500">(dueño, sin comisión)</span>}
                      {!g.activo && <span className="ml-1 text-xs text-slate-400">(inactivo)</span>}
                    </td>
                    {columnas.map((s) => {
                      const k = clave(g.id, s.id);
                      return (
                        <td key={s.id} className="px-2 py-1.5 text-center">
                          <input
                            type="number"
                            min={1}
                            inputMode="numeric"
                            aria-label={`${g.nombre}, ${s.nombre}`}
                            value={borrador[k] ?? ""}
                            onChange={(e) =>
                              setBorrador((b) => ({
                                ...b,
                                [k]: e.target.value === "" ? null : Math.trunc(Number(e.target.value)),
                              }))
                            }
                            className="w-16 rounded-md border border-slate-300 px-2 py-1 text-right tabular-nums"
                          />
                        </td>
                      );
                    })}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}

        <div className="mt-3 flex flex-wrap items-center gap-3">
          {agregables.length > 0 && (
            <select
              aria-label="Agregar servicio a la tabla"
              value=""
              onChange={(e) => e.target.value !== "" && setExtras((x) => [...x, Number(e.target.value)])}
              className="rounded-md border border-slate-300 px-2 py-2 text-sm text-slate-700"
            >
              <option value="">+ Agregar servicio</option>
              {agregables.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.nombre}
                </option>
              ))}
            </select>
          )}
          <div className="ml-auto flex gap-2">
            {cambiado && (
              <button
                type="button"
                onClick={() => setBorrador(guardado)}
                className="rounded-md px-3 py-2 text-sm text-slate-600 hover:bg-slate-100"
                title="Esc"
              >
                Descartar cambios
              </button>
            )}
            <button
              type="submit"
              disabled={!cambiado || guardar.isPending}
              className="rounded-md bg-sky-700 px-4 py-2 text-sm font-medium text-white hover:bg-sky-800 disabled:opacity-50"
            >
              Guardar asignaciones
            </button>
          </div>
        </div>
      </form>

      <div>
        <h3 className="mb-2 text-sm font-semibold text-slate-700">Cuadre por servicio</h3>
        <CuadreServicios cuadre={cuadreVivo} />
      </div>
    </div>
  );
}
