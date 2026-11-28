import { useState } from "react";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { EmptyState } from "../../components/EmptyState";
import { PageHeader } from "../../components/PageHeader";
import { formatearMonto } from "../../lib/format";
import { mostrarToast } from "../../lib/toast";
import {
  useServicioEliminar,
  useServicioGuardar,
  useServicios,
  useServicioSetActivo,
  useVigenciasServicio,
  useVigenciaServicioEliminar,
  useVigenciaServicioGuardar,
  type Servicio,
} from "./api";
import { VigenciasEditor } from "./VigenciasEditor";

export function ServiciosPage() {
  const { data: servicios } = useServicios(true);
  const guardar = useServicioGuardar();
  const setActivo = useServicioSetActivo();
  const eliminar = useServicioEliminar();

  // `null`: sin formulario; `{ id: null }`: nuevo; con id: renombrar.
  const [formulario, setFormulario] = useState<{ id: number | null; nombre: string } | null>(null);
  const [seleccionadoId, setSeleccionadoId] = useState<number | null>(null);
  const [aEliminar, setAEliminar] = useState<Servicio | null>(null);

  const seleccionado = servicios?.find((s) => s.id === seleccionadoId);

  async function enviarFormulario() {
    if (!formulario) return;
    try {
      const id = await guardar.mutateAsync(formulario);
      mostrarToast(formulario.id === null ? "Servicio creado." : "Servicio renombrado.", "exito");
      setFormulario(null);
      setSeleccionadoId(id);
    } catch {
      // Error mostrado por el toast global.
    }
  }

  async function confirmarEliminar(s: Servicio) {
    try {
      await eliminar.mutateAsync(s.id);
      mostrarToast(`«${s.nombre}» eliminado.`, "exito");
      if (seleccionadoId === s.id) setSeleccionadoId(null);
    } catch {
      // Con registros, el toast explica que solo se puede desactivar.
    } finally {
      setAEliminar(null);
    }
  }

  return (
    <>
      <PageHeader titulo="Servicios">
        <button
          type="button"
          onClick={() => setFormulario({ id: null, nombre: "" })}
          className="rounded-md bg-sky-700 px-4 py-2 text-sm font-medium text-white hover:bg-sky-800"
        >
          Nuevo servicio
        </button>
      </PageHeader>

      {formulario && (
        <form
          className="mb-6 flex items-end gap-2 rounded-lg border border-slate-200 bg-white p-4"
          onSubmit={(e) => {
            e.preventDefault();
            void enviarFormulario();
          }}
          onKeyDown={(e) => e.key === "Escape" && setFormulario(null)}
        >
          <label className="flex flex-1 flex-col gap-1 text-xs text-slate-500">
            {formulario.id === null ? "Nombre del servicio nuevo" : "Nuevo nombre"}
            <input
              autoFocus
              value={formulario.nombre}
              onChange={(e) => setFormulario({ ...formulario, nombre: e.target.value })}
              className="rounded-md border border-slate-300 px-3 py-2 text-sm text-slate-800"
            />
          </label>
          <button
            type="submit"
            disabled={guardar.isPending || formulario.nombre.trim() === ""}
            className="rounded-md bg-sky-700 px-4 py-2 text-sm font-medium text-white hover:bg-sky-800 disabled:opacity-50"
          >
            Guardar
          </button>
          <button
            type="button"
            onClick={() => setFormulario(null)}
            className="rounded-md border border-slate-300 px-4 py-2 text-sm hover:bg-slate-50"
          >
            Cancelar
          </button>
        </form>
      )}

      {servicios && servicios.length === 0 ? (
        <EmptyState mensaje="Aún no hay servicios. Crea el primero con «Nuevo servicio»." />
      ) : (
        <table className="mb-8 w-full rounded-lg bg-white text-sm shadow-sm">
          <thead>
            <tr className="border-b border-slate-200 text-left text-xs text-slate-500">
              <th className="px-4 py-2 font-medium">Servicio</th>
              <th className="px-4 py-2 text-right font-medium">Precio hoy</th>
              <th className="px-4 py-2 text-right font-medium">Comisión hoy</th>
              <th className="px-4 py-2 font-medium">Estado</th>
              <th className="px-4 py-2" />
            </tr>
          </thead>
          <tbody>
            {servicios?.map((s) => (
              <tr
                key={s.id}
                onClick={() => setSeleccionadoId(s.id)}
                className={`cursor-pointer border-b border-slate-100 ${
                  s.id === seleccionadoId ? "bg-sky-50" : "hover:bg-slate-50"
                } ${s.activo ? "" : "text-slate-400"}`}
              >
                <td className="px-4 py-2 font-medium">{s.nombre}</td>
                <td className="px-4 py-2 text-right tabular-nums">
                  <ValorHoy valor={s.precio_hoy} />
                </td>
                <td className="px-4 py-2 text-right tabular-nums">
                  <ValorHoy valor={s.comision_hoy} />
                </td>
                <td className="px-4 py-2">{s.activo ? "Activo" : "Inactivo"}</td>
                <td className="px-4 py-2 text-right whitespace-nowrap" onClick={(e) => e.stopPropagation()}>
                  <button
                    type="button"
                    onClick={() => setFormulario({ id: s.id, nombre: s.nombre })}
                    className="px-2 text-sky-700 hover:underline"
                  >
                    Renombrar
                  </button>
                  <button
                    type="button"
                    onClick={() => setActivo.mutate({ id: s.id, activo: !s.activo })}
                    className="px-2 text-sky-700 hover:underline"
                  >
                    {s.activo ? "Desactivar" : "Activar"}
                  </button>
                  <button
                    type="button"
                    onClick={() => setAEliminar(s)}
                    className="px-2 text-red-600 hover:underline"
                  >
                    Eliminar
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      {seleccionado ? (
        <VigenciasDeServicio key={seleccionado.id} servicio={seleccionado} />
      ) : (
        servicios &&
        servicios.length > 0 && (
          <p className="text-sm text-slate-500">Elige un servicio para ver y corregir sus precios y comisiones.</p>
        )
      )}

      <ConfirmDialog
        abierto={aEliminar !== null}
        titulo="Eliminar servicio"
        textoConfirmar="Eliminar"
        peligro
        ocupado={eliminar.isPending}
        onCancelar={() => setAEliminar(null)}
        onConfirmar={() => aEliminar && void confirmarEliminar(aEliminar)}
      >
        <p>¿Eliminar «{aEliminar?.nombre}» junto con sus precios y comisiones?</p>
        <p>Si ya tiene ventas o asignaciones no se puede eliminar; en ese caso, desactívalo.</p>
      </ConfirmDialog>
    </>
  );
}

function ValorHoy({ valor }: { valor: number | null }) {
  return valor === null ? <span className="text-amber-700">Sin definir</span> : <>{formatearMonto(valor)}</>;
}

function VigenciasDeServicio({ servicio }: { servicio: Servicio }) {
  const precios = useVigenciasServicio("precio", servicio.id);
  const comisiones = useVigenciasServicio("comision", servicio.id);
  const guardarPrecio = useVigenciaServicioGuardar("precio", servicio.id);
  const eliminarPrecio = useVigenciaServicioEliminar("precio");
  const guardarComision = useVigenciaServicioGuardar("comision", servicio.id);
  const eliminarComision = useVigenciaServicioEliminar("comision");

  return (
    <div>
      <h2 className="mb-3 text-lg font-semibold text-slate-800">{servicio.nombre}</h2>
      <div className="grid gap-4 lg:grid-cols-2">
        <VigenciasEditor
          titulo="Precios"
          etiquetaValor="Precio por persona"
          vigencias={precios.data}
          onGuardar={guardarPrecio.mutateAsync}
          onEliminar={eliminarPrecio.mutateAsync}
        />
        <VigenciasEditor
          titulo="Comisiones"
          etiquetaValor="Comisión por persona"
          vigencias={comisiones.data}
          onGuardar={guardarComision.mutateAsync}
          onEliminar={eliminarComision.mutateAsync}
        />
      </div>
    </div>
  );
}
