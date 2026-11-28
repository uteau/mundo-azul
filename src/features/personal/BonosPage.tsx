// Listado general de bonos (RF-09): por rango y persona, con edición y
// eliminación confirmada. Ruta /personal/bonos.
import { useState } from "react";
import { Link } from "react-router-dom";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { EmptyState } from "../../components/EmptyState";
import { PageHeader } from "../../components/PageHeader";
import { RangoFiltro } from "../../components/RangoFiltro";
import { rangoDeAtajo, type Rango } from "../../lib/dates";
import { formatearFecha, formatearMonto } from "../../lib/format";
import { mostrarToast } from "../../lib/toast";
import { BonoForm } from "./BonoForm";
import { useBonoEliminar, useBonos, usePersonal, type Bono } from "./api";

export function BonosPage() {
  const [rango, setRango] = useState<Rango>(() => rangoDeAtajo("este_mes"));
  const [personalId, setPersonalId] = useState<number | null>(null);
  // `undefined`: formulario cerrado; `null`: bono nuevo.
  const [editando, setEditando] = useState<Bono | null | undefined>(undefined);
  const [porEliminar, setPorEliminar] = useState<Bono | null>(null);

  const personal = usePersonal(null, true);
  const bonos = useBonos({ ...rango, personal_id: personalId });
  const eliminar = useBonoEliminar();
  const total = (bonos.data ?? []).reduce((s, b) => s + b.monto, 0);

  function alEliminar() {
    if (!porEliminar) return;
    const b = porEliminar;
    eliminar.mutate(b.id, {
      onSuccess: () => {
        mostrarToast("Bono eliminado.", "exito");
        if (editando?.id === b.id) setEditando(undefined);
      },
      onSettled: () => setPorEliminar(null),
    });
  }

  return (
    <>
      <ConfirmDialog
        abierto={porEliminar !== null}
        titulo="Eliminar bono"
        textoConfirmar="Eliminar"
        peligro
        ocupado={eliminar.isPending}
        onConfirmar={alEliminar}
        onCancelar={() => setPorEliminar(null)}
      >
        {porEliminar && (
          <p>
            ¿Eliminar el bono de {formatearMonto(porEliminar.monto)} a {porEliminar.personal_nombre} del{" "}
            {formatearFecha(porEliminar.fecha)}?
          </p>
        )}
      </ConfirmDialog>
      <PageHeader titulo="Bonos">
        <Link
          to="/personal"
          className="rounded-md border border-slate-300 bg-white px-3 py-2 text-sm hover:bg-slate-50"
        >
          Personal
        </Link>
        <button
          type="button"
          onClick={() => setEditando(null)}
          className="rounded-md bg-sky-700 px-3 py-2 text-sm font-medium text-white hover:bg-sky-800"
        >
          Nuevo bono
        </button>
      </PageHeader>

      {editando !== undefined && (
        <BonoForm key={editando?.id ?? "nuevo"} bono={editando} onCerrar={() => setEditando(undefined)} />
      )}

      <div className="mb-4 flex flex-wrap items-center gap-3">
        <RangoFiltro value={rango} onChange={setRango} />
        <select
          aria-label="Persona"
          className="rounded-md border border-slate-300 bg-white px-3 py-2 text-sm"
          value={personalId ?? ""}
          onChange={(e) => setPersonalId(e.target.value ? Number(e.target.value) : null)}
        >
          <option value="">Todo el personal</option>
          {(personal.data ?? [])
            .filter((p) => !p.es_dueno)
            .map((p) => (
              <option key={p.id} value={p.id}>
                {p.nombre}
                {p.activo ? "" : " (desactivado)"}
              </option>
            ))}
        </select>
      </div>

      {bonos.data && bonos.data.length === 0 ? (
        <EmptyState mensaje="No hay bonos con estos filtros." />
      ) : (
        <table className="w-full overflow-hidden rounded-lg border border-slate-200 bg-white text-sm">
          <thead className="bg-slate-100 text-left text-slate-600">
            <tr>
              <th className="px-4 py-2 font-medium">Fecha</th>
              <th className="px-4 py-2 font-medium">Persona</th>
              <th className="px-4 py-2 font-medium">Nota</th>
              <th className="px-4 py-2 text-right font-medium">Monto</th>
              <th className="px-4 py-2" />
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-100">
            {bonos.data?.map((b) => (
              <tr key={b.id}>
                <td className="px-4 py-2 tabular-nums">{formatearFecha(b.fecha)}</td>
                <td className="px-4 py-2">
                  {b.personal_nombre}
                  <span className="ml-1 text-xs text-slate-500">({b.rol === "guia" ? "guía" : "trabajador"})</span>
                </td>
                <td className="px-4 py-2 text-slate-600">{b.nota}</td>
                <td className="px-4 py-2 text-right tabular-nums">{formatearMonto(b.monto)}</td>
                <td className="whitespace-nowrap px-4 py-2 text-right">
                  <button
                    type="button"
                    onClick={() => setEditando(b)}
                    className="rounded px-2 py-1 text-xs font-medium text-sky-700 hover:bg-sky-50"
                  >
                    Editar
                  </button>
                  <button
                    type="button"
                    onClick={() => setPorEliminar(b)}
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
              <td className="px-4 py-2 text-right tabular-nums">{formatearMonto(total)}</td>
              <td />
            </tr>
          </tfoot>
        </table>
      )}
    </>
  );
}
