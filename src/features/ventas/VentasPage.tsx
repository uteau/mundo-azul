import { useEffect, useState } from "react";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { DateInput } from "../../components/DateInput";
import { EmptyState } from "../../components/EmptyState";
import { PageHeader } from "../../components/PageHeader";
import { formatearFecha, formatearMonto, hoyISO } from "../../lib/format";
import { mostrarToast } from "../../lib/toast";
import { useServicios } from "../servicios/api";
import { useVentaEliminar, useVentas, type FiltrosVentas, type Venta } from "./api";
import { VentaForm } from "./VentaForm";

const inicioDeMes = () => `${hoyISO().slice(0, 8)}01`;
const detalle = (v: Venta) => v.items.map((i) => `${i.servicio_nombre} × ${i.cantidad}`).join(", ");

export function VentasPage() {
  const [filtros, setFiltros] = useState<FiltrosVentas>(() => ({
    desde: inicioDeMes(),
    hasta: null,
    servicio_id: null,
  }));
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
          onClick={() => setFormulario(null)}
          title="Ctrl+N"
          className="rounded-md bg-sky-700 px-4 py-2 text-sm font-medium text-white hover:bg-sky-800"
        >
          Nueva venta
        </button>
      </PageHeader>

      {formulario !== undefined && (
        <VentaForm key={formulario?.id ?? "nueva"} venta={formulario} onCerrar={() => setFormulario(undefined)} />
      )}

      <div className="mb-4 flex flex-wrap items-end gap-3 text-xs text-slate-500">
        <label className="flex flex-col gap-1">
          Desde
          <DateInput valor={filtros.desde} onChange={(desde) => setFiltros((f) => ({ ...f, desde }))} />
        </label>
        <label className="flex flex-col gap-1">
          Hasta
          <DateInput valor={filtros.hasta} onChange={(hasta) => setFiltros((f) => ({ ...f, hasta }))} />
        </label>
        <label className="flex flex-col gap-1">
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
                <td className="px-4 py-2" colSpan={4}>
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
