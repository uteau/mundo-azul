import { useState, type FormEvent, type ReactNode } from "react";
import { CatalogoEditor } from "../../components/CatalogoEditor";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { CreatableSelect } from "../../components/CreatableSelect";
import { DateInput } from "../../components/DateInput";
import { EmptyState } from "../../components/EmptyState";
import { MoneyInput } from "../../components/MoneyInput";
import { PageHeader } from "../../components/PageHeader";
import { RangoFiltro } from "../../components/RangoFiltro";
import { AppError } from "../../lib/api";
import { rangoDeAtajo, type Rango } from "../../lib/dates";
import { formatearFecha, formatearMonto, hoyISO } from "../../lib/format";
import { mostrarToast } from "../../lib/toast";
import type { FechaISO } from "../../lib/types";
import {
  useCategoriasOtroIngreso,
  useCategoriasOtroIngresoAcciones,
  useOtroIngresoEliminar,
  useOtroIngresoGuardar,
  useOtrosIngresos,
  type OtroIngreso,
} from "./api";

export function OtrosIngresosPage() {
  const [rango, setRango] = useState<Rango>(() => rangoDeAtajo("este_mes"));
  const [categoriaId, setCategoriaId] = useState<number | null>(null);
  // `undefined`: formulario cerrado; `null`: otro ingreso nuevo.
  const [editando, setEditando] = useState<OtroIngreso | null | undefined>(undefined);
  const [verCategorias, setVerCategorias] = useState(false);
  const [porEliminar, setPorEliminar] = useState<OtroIngreso | null>(null);

  const categorias = useCategoriasOtroIngreso();
  const acciones = useCategoriasOtroIngresoAcciones();
  const listado = useOtrosIngresos({ ...rango, categoria_id: categoriaId });
  const eliminar = useOtroIngresoEliminar();

  function alEliminar() {
    if (!porEliminar) return;
    const o = porEliminar;
    eliminar.mutate(o.id, {
      onSuccess: () => {
        mostrarToast("Otro ingreso eliminado.", "exito");
        if (editando?.id === o.id) setEditando(undefined);
      },
      onSettled: () => setPorEliminar(null),
    });
  }

  return (
    <>
      <ConfirmDialog
        abierto={porEliminar !== null}
        titulo="Eliminar otro ingreso"
        textoConfirmar="Eliminar"
        peligro
        ocupado={eliminar.isPending}
        onConfirmar={alEliminar}
        onCancelar={() => setPorEliminar(null)}
      >
        {porEliminar && (
          <p>
            ¿Eliminar el otro ingreso de {formatearMonto(porEliminar.monto)} ({porEliminar.categoria_nombre}) del{" "}
            {formatearFecha(porEliminar.fecha)}?
          </p>
        )}
      </ConfirmDialog>
      <PageHeader titulo="Otros ingresos">
        <button
          type="button"
          onClick={() => setVerCategorias((v) => !v)}
          className="rounded-md border border-slate-300 bg-white px-3 py-2 text-sm hover:bg-slate-50"
        >
          {verCategorias ? "Ocultar categorías" : "Categorías"}
        </button>
        <button
          type="button"
          onClick={() => setEditando(null)}
          className="rounded-md bg-sky-700 px-3 py-2 text-sm font-medium text-white hover:bg-sky-800"
        >
          Nuevo otro ingreso
        </button>
      </PageHeader>

      {verCategorias && (
        <section className="mb-6">
          <h2 className="mb-2 text-sm font-semibold text-slate-600">Categorías de otro ingreso</h2>
          {(categorias.data ?? []).length === 0 ? (
            <EmptyState mensaje="Aún no hay categorías." />
          ) : (
            <CatalogoEditor
              elementos={categorias.data ?? []}
              onRenombrar={acciones.renombrar}
              onSetActiva={acciones.setActiva}
              onEliminar={acciones.eliminar}
            />
          )}
          <p className="mt-2 text-xs text-slate-500">
            Las categorías nuevas se crean desde el formulario del otro ingreso. Una categoría con otros
            ingresos no se elimina: se deja fuera de uso.
          </p>
        </section>
      )}

      {editando !== undefined && (
        <OtroIngresoForm
          key={editando?.id ?? "nuevo"}
          otroIngreso={editando}
          onCerrar={() => setEditando(undefined)}
        />
      )}

      <div className="mb-4 flex flex-wrap items-center gap-3">
        <RangoFiltro value={rango} onChange={setRango} />
        <select
          aria-label="Categoría"
          className="rounded-md border border-slate-300 bg-white px-3 py-2 text-sm"
          value={categoriaId ?? ""}
          onChange={(e) => setCategoriaId(e.target.value ? Number(e.target.value) : null)}
        >
          <option value="">Todas las categorías</option>
          {(categorias.data ?? []).map((c) => (
            <option key={c.id} value={c.id}>
              {c.nombre}
              {c.activa ? "" : " (fuera de uso)"}
            </option>
          ))}
        </select>
      </div>

      {listado.data && listado.data.otros_ingresos.length === 0 ? (
        <EmptyState mensaje="No hay otros ingresos con estos filtros." />
      ) : (
        <table className="w-full overflow-hidden rounded-lg border border-slate-200 bg-white text-sm">
          <thead className="bg-slate-100 text-left text-slate-600">
            <tr>
              <th className="px-4 py-2 font-medium">Fecha</th>
              <th className="px-4 py-2 font-medium">Categoría</th>
              <th className="px-4 py-2 text-right font-medium">Monto</th>
              <th className="px-4 py-2" />
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-100">
            {listado.data?.otros_ingresos.map((o) => (
              <tr key={o.id}>
                <td className="px-4 py-2">{formatearFecha(o.fecha)}</td>
                <td className="px-4 py-2">{o.categoria_nombre}</td>
                <td className="px-4 py-2 text-right tabular-nums">{formatearMonto(o.monto)}</td>
                <td className="whitespace-nowrap px-4 py-2 text-right">
                  <button
                    type="button"
                    onClick={() => setEditando(o)}
                    className="rounded px-2 py-1 text-xs font-medium text-sky-700 hover:bg-sky-50"
                  >
                    Editar
                  </button>
                  <button
                    type="button"
                    onClick={() => setPorEliminar(o)}
                    className="rounded px-2 py-1 text-xs font-medium text-red-600 hover:bg-red-50"
                  >
                    Eliminar
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
          <tfoot className="border-t border-slate-200 bg-slate-50 font-semibold">
            <tr>
              <td className="px-4 py-2" colSpan={2}>
                Total
              </td>
              <td className="px-4 py-2 text-right tabular-nums">{formatearMonto(listado.data?.total ?? 0)}</td>
              <td />
            </tr>
          </tfoot>
        </table>
      )}
    </>
  );
}

/** Formulario de un otro ingreso nuevo (`otroIngreso = null`) o existente. */
function OtroIngresoForm({ otroIngreso, onCerrar }: { otroIngreso: OtroIngreso | null; onCerrar: () => void }) {
  const categorias = useCategoriasOtroIngreso();
  const acciones = useCategoriasOtroIngresoAcciones();
  const guardar = useOtroIngresoGuardar();

  const [fecha, setFecha] = useState<FechaISO | null>(otroIngreso?.fecha ?? hoyISO());
  const [categoriaId, setCategoriaId] = useState<number | null>(otroIngreso?.categoria_id ?? null);
  const [monto, setMonto] = useState<number | null>(otroIngreso?.monto ?? null);
  const [errores, setErrores] = useState<Record<string, string>>({});

  function alGuardar(e: FormEvent) {
    e.preventDefault();
    const locales: Record<string, string> = {};
    if (!fecha) locales.fecha = "Escriba la fecha (dd-mm-aaaa).";
    if (categoriaId === null) locales.categoria_id = "Elija una categoría.";
    if (!monto || monto <= 0) locales.monto = "El monto debe ser mayor que cero.";
    setErrores(locales);
    if (Object.keys(locales).length > 0 || !fecha || !monto) return;

    guardar.mutate(
      { id: otroIngreso?.id ?? null, fecha, categoria_id: categoriaId, monto },
      {
        onSuccess: () => {
          mostrarToast(otroIngreso ? "Otro ingreso actualizado." : "Otro ingreso registrado.", "exito");
          onCerrar();
        },
        onError: (err) => {
          if (err instanceof AppError && err.field) setErrores({ [err.field]: err.message });
        },
      },
    );
  }

  return (
    <form onSubmit={alGuardar} className="mb-6 rounded-lg border border-slate-200 bg-white p-4 shadow-sm">
      <h2 className="mb-3 font-semibold">{otroIngreso ? "Editar otro ingreso" : "Nuevo otro ingreso"}</h2>
      <div className="grid grid-cols-[auto_1fr_auto] gap-4">
        <Campo etiqueta="Fecha" htmlFor="otro-ingreso-fecha" error={errores.fecha}>
          <DateInput
            id="otro-ingreso-fecha"
            valor={fecha}
            onChange={setFecha}
            className={errores.fecha ? "border-red-500" : ""}
          />
        </Campo>
        <Campo etiqueta="Categoría" htmlFor="otro-ingreso-categoria" error={errores.categoria_id}>
          <CreatableSelect
            id="otro-ingreso-categoria"
            opciones={categorias.data ?? []}
            value={categoriaId}
            onChange={setCategoriaId}
            onCrear={acciones.crear}
            conservar={otroIngreso?.categoria_id ?? null}
            invalido={!!errores.categoria_id}
          />
        </Campo>
        <Campo etiqueta="Monto ($)" htmlFor="otro-ingreso-monto" error={errores.monto}>
          <MoneyInput
            id="otro-ingreso-monto"
            valor={monto}
            onChange={setMonto}
            className={`w-36 ${errores.monto ? "border-red-500" : ""}`}
          />
        </Campo>
      </div>
      <div className="mt-4 flex justify-end gap-2">
        <button
          type="button"
          onClick={onCerrar}
          className="rounded-md border border-slate-300 px-3 py-2 text-sm hover:bg-slate-50"
        >
          Cancelar
        </button>
        <button
          type="submit"
          disabled={guardar.isPending}
          className="rounded-md bg-sky-700 px-3 py-2 text-sm font-medium text-white hover:bg-sky-800 disabled:opacity-60"
        >
          Guardar
        </button>
      </div>
    </form>
  );
}

function Campo({
  etiqueta,
  htmlFor,
  error,
  children,
}: {
  etiqueta: string;
  htmlFor: string;
  error?: string;
  children: ReactNode;
}) {
  return (
    <div className="flex flex-col gap-1">
      <label htmlFor={htmlFor} className="text-xs font-medium text-slate-600">
        {etiqueta}
      </label>
      {children}
      {error && <p className="text-xs text-red-600">{error}</p>}
    </div>
  );
}
