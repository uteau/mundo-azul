// Sección "Trabajadores y bonos" de la pantalla Día (§6.3, ticket 08).
//
// Trabajadores: una casilla por trabajador activo (y por quien ya tenga día
// trabajado en la fecha). El monto se precarga con el sueldo vigente a la
// fecha y se puede editar antes o después de marcar. Desmarcar pide
// confirmación y elimina el día trabajado.
//
// Bonos: los del día, con nuevo/editar/eliminar; la fecha es la del día.
import { useState } from "react";
import { Link } from "react-router-dom";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { MoneyInput } from "../../components/MoneyInput";
import { formatearFecha, formatearMonto } from "../../lib/format";
import { mostrarToast } from "../../lib/toast";
import { BonoForm } from "../personal/BonoForm";
import {
  useBonoEliminar,
  useDiaTrabajadoActualizar,
  useDiaTrabajadoEliminar,
  useDiasTrabajadosRegistrar,
  type Bono,
  type DiaTrabajado,
} from "../personal/api";
import type { Dia } from "./api";

export function TrabajadoresYBonos({ dia }: { dia: Dia }) {
  return (
    <div className="grid gap-6 lg:grid-cols-2">
      <div>
        <h3 className="mb-2 text-sm font-semibold text-slate-600">Trabajadores</h3>
        <DiasTrabajados dia={dia} />
      </div>
      <div>
        <h3 className="mb-2 text-sm font-semibold text-slate-600">Bonos</h3>
        <BonosDelDia dia={dia} />
      </div>
    </div>
  );
}

interface Fila {
  personal_id: number;
  nombre: string;
  propuesto: number | null;
  registro: DiaTrabajado | null;
}

function DiasTrabajados({ dia }: { dia: Dia }) {
  const filas: Fila[] = dia.trabajadores.map((t) => ({
    personal_id: t.personal_id,
    nombre: t.nombre,
    propuesto: t.monto_propuesto,
    registro: dia.dias_trabajados.find((d) => d.personal_id === t.personal_id) ?? null,
  }));
  // Quien ya trabajó ese día aunque hoy esté desactivado.
  for (const d of dia.dias_trabajados) {
    if (!filas.some((f) => f.personal_id === d.personal_id)) {
      filas.push({ personal_id: d.personal_id, nombre: d.personal_nombre, propuesto: null, registro: d });
    }
  }
  const [porDesmarcar, setPorDesmarcar] = useState<DiaTrabajado | null>(null);
  const eliminar = useDiaTrabajadoEliminar();

  if (filas.length === 0) {
    return (
      <p className="text-sm text-slate-500">
        No hay trabajadores activos. Agrégalos en{" "}
        <Link to="/personal" className="text-sky-700 hover:underline">
          Personal
        </Link>
        .
      </p>
    );
  }

  const total = dia.dias_trabajados.reduce((s, d) => s + d.monto, 0);
  return (
    <>
      <ConfirmDialog
        abierto={porDesmarcar !== null}
        titulo="Desmarcar día trabajado"
        textoConfirmar="Desmarcar"
        peligro
        ocupado={eliminar.isPending}
        onConfirmar={() =>
          porDesmarcar &&
          eliminar.mutate(porDesmarcar.id, {
            onSuccess: () => mostrarToast("Día trabajado eliminado.", "exito"),
            onSettled: () => setPorDesmarcar(null),
          })
        }
        onCancelar={() => setPorDesmarcar(null)}
      >
        {porDesmarcar && (
          <p>
            ¿Eliminar el día trabajado de {porDesmarcar.personal_nombre} del {formatearFecha(porDesmarcar.fecha)} (
            {formatearMonto(porDesmarcar.monto)})?
          </p>
        )}
      </ConfirmDialog>
      <table className="w-full text-sm">
        <tbody>
          {filas.map((f) => (
            <FilaTrabajador
              key={`${f.personal_id}-${f.registro?.id ?? "nuevo"}-${f.registro?.monto ?? ""}`}
              fila={f}
              fecha={dia.fecha}
              onDesmarcar={setPorDesmarcar}
            />
          ))}
        </tbody>
        <tfoot>
          <tr className="text-xs text-slate-500">
            <td className="py-1.5" colSpan={2}>
              {dia.dias_trabajados.length} {dia.dias_trabajados.length === 1 ? "trabajó" : "trabajaron"}
            </td>
            <td className="py-1.5 text-right font-semibold tabular-nums text-slate-700">{formatearMonto(total)}</td>
            <td />
          </tr>
        </tfoot>
      </table>
    </>
  );
}

function FilaTrabajador({
  fila,
  fecha,
  onDesmarcar,
}: {
  fila: Fila;
  fecha: string;
  onDesmarcar: (d: DiaTrabajado) => void;
}) {
  const [monto, setMonto] = useState<number | null>(fila.registro?.monto ?? fila.propuesto);
  const registrar = useDiasTrabajadosRegistrar();
  const actualizar = useDiaTrabajadoActualizar();
  const marcado = fila.registro !== null;
  const sinSueldo = !marcado && fila.propuesto === null;
  const cambiado = marcado && monto !== null && monto !== fila.registro!.monto;

  function alMarcar() {
    if (fila.registro) {
      onDesmarcar(fila.registro);
      return;
    }
    registrar.mutate(
      { fecha, entradas: [{ personal_id: fila.personal_id, monto: monto ?? 0 }] },
      { onSuccess: () => mostrarToast(`${fila.nombre}: día trabajado registrado.`, "exito") },
    );
  }

  return (
    <tr className="border-b border-slate-100">
      <td className="w-8 py-1.5">
        <input
          type="checkbox"
          aria-label={`${fila.nombre} trabajó`}
          checked={marcado}
          disabled={sinSueldo || registrar.isPending}
          onChange={alMarcar}
          className="h-4 w-4"
        />
      </td>
      <td className="py-1.5 pr-4">
        {fila.nombre}
        {sinSueldo && (
          <span className="ml-2 text-xs text-amber-700">
            Sin sueldo vigente al {formatearFecha(fecha)}; defínelo en Personal.
          </span>
        )}
      </td>
      <td className="py-1.5 text-right">
        {!sinSueldo && (
          <MoneyInput
            aria-label={`Monto de ${fila.nombre}`}
            valor={monto}
            onChange={setMonto}
            className="w-32 py-1"
          />
        )}
      </td>
      <td className="w-20 py-1.5 text-right">
        {cambiado && (
          <button
            type="button"
            disabled={actualizar.isPending}
            onClick={() =>
              actualizar.mutate(
                { id: fila.registro!.id, monto: monto! },
                { onSuccess: () => mostrarToast("Monto actualizado.", "exito") },
              )
            }
            className="px-2 text-sky-700 hover:underline"
          >
            Guardar
          </button>
        )}
      </td>
    </tr>
  );
}

function BonosDelDia({ dia }: { dia: Dia }) {
  // `undefined`: formulario cerrado; `null`: bono nuevo.
  const [editando, setEditando] = useState<Bono | null | undefined>(undefined);
  const [porEliminar, setPorEliminar] = useState<Bono | null>(null);
  const eliminar = useBonoEliminar();

  return (
    <>
      <ConfirmDialog
        abierto={porEliminar !== null}
        titulo="Eliminar bono"
        textoConfirmar="Eliminar"
        peligro
        ocupado={eliminar.isPending}
        onConfirmar={() =>
          porEliminar &&
          eliminar.mutate(porEliminar.id, {
            onSuccess: () => {
              mostrarToast("Bono eliminado.", "exito");
              if (editando?.id === porEliminar.id) setEditando(undefined);
            },
            onSettled: () => setPorEliminar(null),
          })
        }
        onCancelar={() => setPorEliminar(null)}
      >
        {porEliminar && (
          <p>
            ¿Eliminar el bono de {formatearMonto(porEliminar.monto)} a {porEliminar.personal_nombre}?
          </p>
        )}
      </ConfirmDialog>
      {editando !== undefined && (
        <BonoForm
          key={editando?.id ?? "nuevo"}
          bono={editando}
          fechaFija={dia.fecha}
          onCerrar={() => setEditando(undefined)}
        />
      )}
      {dia.bonos.length === 0 ? (
        <p className="text-sm text-slate-500">No hay bonos el {formatearFecha(dia.fecha)}.</p>
      ) : (
        <table className="w-full text-sm">
          <tbody>
            {dia.bonos.map((b) => (
              <tr key={b.id} className="border-b border-slate-100">
                <td className="py-1.5 pr-4">{b.personal_nombre}</td>
                <td className="max-w-48 truncate py-1.5 pr-4 text-slate-500" title={b.nota ?? undefined}>
                  {b.nota}
                </td>
                <td className="py-1.5 pr-4 text-right tabular-nums">{formatearMonto(b.monto)}</td>
                <td className="whitespace-nowrap py-1.5 text-right">
                  <button type="button" onClick={() => setEditando(b)} className="px-2 text-sky-700 hover:underline">
                    Editar
                  </button>
                  <button
                    type="button"
                    onClick={() => setPorEliminar(b)}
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
      <div className="mt-3 flex items-center gap-4">
        <button
          type="button"
          onClick={() => setEditando(null)}
          className="rounded-md bg-sky-700 px-4 py-2 text-sm font-medium text-white hover:bg-sky-800"
        >
          Nuevo bono
        </button>
        <Link to="/personal/bonos" className="text-sm text-sky-700 hover:underline">
          Ver todos los bonos
        </Link>
      </div>
    </>
  );
}
