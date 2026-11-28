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
  useCategoriasCosto,
  useCategoriasCostoAcciones,
  useCostoEliminar,
  useCostoGuardar,
  useCostos,
  type Costo,
} from "./api";

export function CostosPage() {
  const [rango, setRango] = useState<Rango>(() => rangoDeAtajo("este_mes"));
  const [categoriaId, setCategoriaId] = useState<number | null>(null);
  // `undefined`: formulario cerrado; `null`: costo nuevo.
  const [editando, setEditando] = useState<Costo | null | undefined>(undefined);
  const [verCategorias, setVerCategorias] = useState(false);
  const [porEliminar, setPorEliminar] = useState<Costo | null>(null);

  const categorias = useCategoriasCosto();
  const acciones = useCategoriasCostoAcciones();
  const listado = useCostos({ ...rango, categoria_id: categoriaId });
  const eliminar = useCostoEliminar();

  function alEliminar() {
    if (!porEliminar) return;
    const c = porEliminar;
    eliminar.mutate(c.id, {
      onSuccess: () => {
        mostrarToast("Costo eliminado.", "exito");
        if (editando?.id === c.id) setEditando(undefined);
      },
      onSettled: () => setPorEliminar(null),
    });
  }

  return (
    <>
      <ConfirmDialog
        abierto={porEliminar !== null}
        titulo="Eliminar costo"
        textoConfirmar="Eliminar"
        peligro
        ocupado={eliminar.isPending}
        onConfirmar={alEliminar}
        onCancelar={() => setPorEliminar(null)}
      >
        {porEliminar && (
          <p>
            ¿Eliminar el costo de {formatearMonto(porEliminar.monto)} ({porEliminar.categoria_nombre}) del{" "}
            {formatearFecha(porEliminar.fecha)}?
          </p>
        )}
      </ConfirmDialog>
      <PageHeader titulo="Costos">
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
          Nuevo costo
        </button>
      </PageHeader>

      {verCategorias && (
        <section className="mb-6">
          <h2 className="mb-2 text-sm font-semibold text-slate-600">Categorías de costo</h2>
          <CatalogoEditor
            elementos={categorias.data ?? []}
            onRenombrar={acciones.renombrar}
            onSetActiva={acciones.setActiva}
            onEliminar={acciones.eliminar}
          />
          <p className="mt-2 text-xs text-slate-500">
            Las categorías nuevas se crean desde el formulario del costo. Una categoría con costos no se
            elimina: se deja fuera de uso.
          </p>
        </section>
      )}

      {editando !== undefined && (
        <CostoForm key={editando?.id ?? "nuevo"} costo={editando} onCerrar={() => setEditando(undefined)} />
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

      {listado.data && listado.data.costos.length === 0 ? (
        <EmptyState mensaje="No hay costos con estos filtros." />
      ) : (
        <table className="w-full overflow-hidden rounded-lg border border-slate-200 bg-white text-sm">
          <thead className="bg-slate-100 text-left text-slate-600">
            <tr>
              <th className="px-4 py-2 font-medium">Fecha de pago</th>
              <th className="px-4 py-2 font-medium">Categoría</th>
              <th className="px-4 py-2 font-medium">Descripción</th>
              <th className="px-4 py-2 text-right font-medium">Monto</th>
              <th className="px-4 py-2" />
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-100">
            {listado.data?.costos.map((c) => (
              <tr key={c.id}>
                <td className="px-4 py-2">{formatearFecha(c.fecha)}</td>
                <td className="px-4 py-2">{c.categoria_nombre}</td>
                <td className="px-4 py-2 text-slate-600">{c.descripcion}</td>
                <td className="px-4 py-2 text-right tabular-nums">{formatearMonto(c.monto)}</td>
                <td className="whitespace-nowrap px-4 py-2 text-right">
                  <button
                    type="button"
                    onClick={() => setEditando(c)}
                    className="rounded px-2 py-1 text-xs font-medium text-sky-700 hover:bg-sky-50"
                  >
                    Editar
                  </button>
                  <button
                    type="button"
                    onClick={() => setPorEliminar(c)}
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
              <td className="px-4 py-2" colSpan={3}>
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

/** Formulario de un costo nuevo (`costo = null`) o existente. */
function CostoForm({ costo, onCerrar }: { costo: Costo | null; onCerrar: () => void }) {
  const categorias = useCategoriasCosto();
  const acciones = useCategoriasCostoAcciones();
  const guardar = useCostoGuardar();

  const [fecha, setFecha] = useState<FechaISO | null>(costo?.fecha ?? hoyISO());
  const [categoriaId, setCategoriaId] = useState<number | null>(costo?.categoria_id ?? null);
  const [monto, setMonto] = useState<number | null>(costo?.monto ?? null);
  const [descripcion, setDescripcion] = useState(costo?.descripcion ?? "");
  const [errores, setErrores] = useState<Record<string, string>>({});

  function alGuardar(e: FormEvent) {
    e.preventDefault();
    const locales: Record<string, string> = {};
    if (!fecha) locales.fecha = "Escriba la fecha de pago (dd-mm-aaaa).";
    if (categoriaId === null) locales.categoria_id = "Elija una categoría.";
    if (!monto || monto <= 0) locales.monto = "El monto debe ser mayor que cero.";
    setErrores(locales);
    if (Object.keys(locales).length > 0 || !fecha || !monto) return;

    guardar.mutate(
      {
        id: costo?.id ?? null,
        fecha,
        categoria_id: categoriaId,
        monto,
        descripcion: descripcion.trim() || null,
      },
      {
        onSuccess: () => {
          mostrarToast(costo ? "Costo actualizado." : "Costo registrado.", "exito");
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
      <h2 className="mb-3 font-semibold">{costo ? "Editar costo" : "Nuevo costo"}</h2>
      <div className="grid grid-cols-[auto_1fr_auto] gap-4">
        <Campo etiqueta="Fecha de pago" htmlFor="costo-fecha" error={errores.fecha}>
          <DateInput id="costo-fecha" valor={fecha} onChange={setFecha} className={errores.fecha ? "border-red-500" : ""} />
        </Campo>
        <Campo etiqueta="Categoría" htmlFor="costo-categoria" error={errores.categoria_id}>
          <CreatableSelect
            id="costo-categoria"
            opciones={categorias.data ?? []}
            value={categoriaId}
            onChange={setCategoriaId}
            onCrear={acciones.crear}
            conservar={costo?.categoria_id ?? null}
            invalido={!!errores.categoria_id}
          />
        </Campo>
        <Campo etiqueta="Monto ($)" htmlFor="costo-monto" error={errores.monto}>
          <MoneyInput
            id="costo-monto"
            valor={monto}
            onChange={setMonto}
            className={`w-36 ${errores.monto ? "border-red-500" : ""}`}
          />
        </Campo>
        <div className="col-span-3">
          <Campo etiqueta="Descripción (opcional)" htmlFor="costo-descripcion">
            <input
              id="costo-descripcion"
              className="w-full rounded-md border border-slate-300 px-3 py-2 text-sm"
              value={descripcion}
              onChange={(e) => setDescripcion(e.target.value)}
            />
          </Campo>
        </div>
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
