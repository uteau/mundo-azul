import { useEffect, useState } from "react";
import { CatalogoEditor } from "../../components/CatalogoEditor";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { EmptyState } from "../../components/EmptyState";
import { PageHeader } from "../../components/PageHeader";
import { RangoFiltro } from "../../components/RangoFiltro";
import { rangoDeAtajo } from "../../lib/dates";
import { formatearFecha, formatearMonto } from "../../lib/format";
import { mostrarToast } from "../../lib/toast";
import { useServicios } from "../servicios/api";
import {
  useMotivos,
  useMotivosAcciones,
  useVentaEliminar,
  useVentas,
  type FiltrosVentas,
  type Venta,
} from "./api";
import { VentaForm } from "./VentaForm";

const detalle = (v: Venta) =>
  v.items
    .map((i) => `${i.servicio_nombre} × ${i.cantidad}${i.inasistencias > 0 ? ` (${i.inasistencias} inasist.)` : ""}`)
    .join(", ");

/** Opciones de los filtros «con / sin» (inasistencias, descuento). */
const opcionesInasistencias = { todas: null, con: true, sin: false } as const;
type OpcionInasistencias = keyof typeof opcionesInasistencias;
const opcionDe = (valor: boolean | null): OpcionInasistencias =>
  valor === null ? "todas" : valor ? "con" : "sin";

export function VentasPage() {
  const [filtros, setFiltros] = useState<FiltrosVentas>(() => ({
    ...rangoDeAtajo("este_mes"),
    servicio_id: null,
    con_inasistencias: null,
    con_descuento: null,
  }));
  const [verMotivos, setVerMotivos] = useState(false);
  const motivos = useMotivos();
  const accionesMotivo = useMotivosAcciones();
  // `undefined`: sin formulario; `null`: venta nueva; una venta: editarla.
  const [formulario, setFormulario] = useState<Venta | null | undefined>(undefined);
  const [aEliminar, setAEliminar] = useState<Venta | null>(null);
  const { data: ventas } = useVentas(filtros);
  const { data: servicios } = useServicios(true);
  const eliminar = useVentaEliminar();

  // Ctrl+N: nueva venta (§6.4).
  useEffect(() => {
    const alTeclear = (e: KeyboardEvent) => {
      if (e.ctrlKey && e.key.toLowerCase() === "n") {
        e.preventDefault();
        setFormulario(null);
      }
    };
    window.addEventListener("keydown", alTeclear);
    return () => window.removeEventListener("keydown", alTeclear);
  }, []);

  async function confirmarEliminar(v: Venta) {
    try {
      await eliminar.mutateAsync(v.id);
      mostrarToast("Venta eliminada.", "exito");
      if (formulario?.id === v.id) setFormulario(undefined);
    } catch {
      // Error mostrado por el toast global.
    } finally {
      setAEliminar(null);
    }
  }

  const total = (ventas ?? []).reduce((s, v) => s + v.montos.ingreso, 0);

  return (
    <>
      <PageHeader titulo="Ventas">
        <button
          type="button"
          onClick={() => setVerMotivos((v) => !v)}
          className="rounded-md border border-slate-300 bg-white px-3 py-2 text-sm hover:bg-slate-50"
        >
          {verMotivos ? "Ocultar motivos" : "Motivos de descuento"}
        </button>
        <button
          type="button"
          onClick={() => setFormulario(null)}
          title="Ctrl+N"
          className="rounded-md bg-sky-700 px-4 py-2 text-sm font-medium text-white hover:bg-sky-800"
        >
          Nueva venta
        </button>
      </PageHeader>

      {verMotivos && (
        <section className="mb-6">
          <h2 className="mb-2 text-sm font-semibold text-slate-600">Motivos de descuento</h2>
          <CatalogoEditor
            elementos={motivos.data ?? []}
            onRenombrar={accionesMotivo.renombrar}
            onSetActiva={accionesMotivo.setActiva}
            onEliminar={accionesMotivo.eliminar}
          />
          <p className="mt-2 text-xs text-slate-500">
            Los motivos nuevos se crean desde el formulario de la venta. Un motivo con ventas no se elimina: se
            deja fuera de uso.
          </p>
        </section>
      )}

      {formulario !== undefined && (
        <VentaForm key={formulario?.id ?? "nueva"} venta={formulario} onCerrar={() => setFormulario(undefined)} />
      )}

      <div className="mb-4 flex flex-wrap items-center gap-3">
        <RangoFiltro
          value={{ desde: filtros.desde, hasta: filtros.hasta }}
          onChange={(r) => setFiltros((f) => ({ ...f, ...r }))}
        />
        <label className="flex items-center gap-1 text-sm text-slate-600">
          Servicio
          <select
            value={filtros.servicio_id ?? ""}
            onChange={(e) =>
              setFiltros((f) => ({ ...f, servicio_id: e.target.value === "" ? null : Number(e.target.value) }))
            }
            className="rounded-md border border-slate-300 px-2 py-2 text-sm text-slate-800"
          >
            <option value="">Todos</option>
            {servicios?.map((s) => (
              <option key={s.id} value={s.id}>
                {s.nombre}
              </option>
            ))}
          </select>
        </label>
        <label className="flex items-center gap-1 text-sm text-slate-600">
          Inasistencias
          <select
            value={opcionDe(filtros.con_inasistencias)}
            onChange={(e) =>
              setFiltros((f) => ({
                ...f,
                con_inasistencias: opcionesInasistencias[e.target.value as OpcionInasistencias],
              }))
            }
            className="rounded-md border border-slate-300 px-2 py-2 text-sm text-slate-800"
          >
            <option value="todas">Todas</option>
            <option value="con">Con inasistencias</option>
            <option value="sin">Sin inasistencias</option>
          </select>
        </label>
        <label className="flex items-center gap-1 text-sm text-slate-600">
          Descuento
          <select
            value={opcionDe(filtros.con_descuento)}
            onChange={(e) =>
              setFiltros((f) => ({
                ...f,
                con_descuento: opcionesInasistencias[e.target.value as OpcionInasistencias],
              }))
            }
            className="rounded-md border border-slate-300 px-2 py-2 text-sm text-slate-800"
          >
            <option value="todas">Todas</option>
            <option value="con">Con descuento</option>
            <option value="sin">Sin descuento</option>
          </select>
        </label>
      </div>

      {ventas && ventas.length === 0 ? (
        <EmptyState mensaje="No hay ventas con estos filtros." />
      ) : (
        <table className="w-full rounded-lg bg-white text-sm shadow-sm">
          <thead>
            <tr className="border-b border-slate-200 text-left text-xs text-slate-500">
              <th className="px-4 py-2 font-medium">Fecha</th>
              <th className="px-4 py-2 font-medium">Servicios</th>
              <th className="px-4 py-2 text-right font-medium">Bruto</th>
              <th className="px-4 py-2 text-right font-medium">Descuento</th>
              <th className="px-4 py-2 text-right font-medium">Neto</th>
              <th className="px-4 py-2 text-right font-medium">Ingreso</th>
              <th className="px-4 py-2 font-medium">Nota</th>
              <th className="px-4 py-2" />
            </tr>
          </thead>
          <tbody>
            {ventas?.map((v) => (
              <tr key={v.id} className="border-b border-slate-100 hover:bg-slate-50">
                <td className="px-4 py-2 tabular-nums">{formatearFecha(v.fecha)}</td>
                <td className="px-4 py-2">{detalle(v)}</td>
                <td className="px-4 py-2 text-right tabular-nums">{formatearMonto(v.montos.bruto)}</td>
                <td
                  className="px-4 py-2 text-right tabular-nums text-slate-600"
                  title={v.motivo_descuento_nombre ?? undefined}
                >
                  {v.descuento > 0 ? `−${formatearMonto(v.descuento)}` : "—"}
                </td>
                <td className="px-4 py-2 text-right tabular-nums">{formatearMonto(v.montos.neto)}</td>
                <td className="px-4 py-2 text-right font-medium tabular-nums">{formatearMonto(v.montos.ingreso)}</td>
                <td className="max-w-48 truncate px-4 py-2 text-slate-500" title={v.nota ?? undefined}>
                  {v.nota}
                </td>
                <td className="px-4 py-2 text-right whitespace-nowrap">
                  <button type="button" onClick={() => setFormulario(v)} className="px-2 text-sky-700 hover:underline">
                    Editar
                  </button>
                  <button type="button" onClick={() => setAEliminar(v)} className="px-2 text-red-600 hover:underline">
                    Eliminar
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
          {ventas && ventas.length > 0 && (
            <tfoot>
              <tr className="text-xs text-slate-500">
                <td className="px-4 py-2" colSpan={5}>
                  {ventas.length} {ventas.length === 1 ? "venta" : "ventas"}
                </td>
                <td className="px-4 py-2 text-right font-semibold tabular-nums text-slate-700">
                  {formatearMonto(total)}
                </td>
                <td colSpan={2} />
              </tr>
            </tfoot>
          )}
        </table>
      )}

      <ConfirmDialog
        abierto={aEliminar !== null}
        titulo="Eliminar venta"
        textoConfirmar="Eliminar"
        peligro
        ocupado={eliminar.isPending}
        onCancelar={() => setAEliminar(null)}
        onConfirmar={() => aEliminar && void confirmarEliminar(aEliminar)}
      >
        {aEliminar && (
          <p>
            ¿Eliminar la venta del {formatearFecha(aEliminar.fecha)} ({detalle(aEliminar)}) por{" "}
            {formatearMonto(aEliminar.montos.ingreso)}?
          </p>
        )}
      </ConfirmDialog>
    </>
  );
}
