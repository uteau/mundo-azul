// Editor reutilizable de vigencias: precios y comisiones de un servicio y
// sueldos diarios de un trabajador. No conoce de dónde vienen los datos: la
// pantalla le pasa la lista y las funciones para guardar y eliminar.
import { useState } from "react";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { DateInput } from "../../components/DateInput";
import { MoneyInput } from "../../components/MoneyInput";
import { formatearFecha, formatearMonto, hoyISO } from "../../lib/format";
import type { FechaISO } from "../../lib/types";
import type { Vigencia, VigenciaInput } from "./api";

interface Props {
  /** "Precios", "Comisiones", "Sueldo diario". */
  titulo: string;
  /** Encabezado de la columna del valor: "Precio", "Comisión por persona". */
  etiquetaValor: string;
  /** Vigencias de la más reciente a la más antigua, como las devuelve el backend. */
  vigencias: Vigencia[] | undefined;
  onGuardar: (input: VigenciaInput) => Promise<unknown>;
  onEliminar: (id: number) => Promise<unknown>;
  /** Fecha para marcar la vigencia que rige; por defecto, hoy. */
  hoy?: FechaISO;
}

/** ADR-0003: los registros guardan el valor que se usó al registrarlos. */
const AVISO_SOLO_NUEVOS =
  "Este cambio solo afecta los registros que hagas después. Lo ya registrado conserva el valor con que se guardó.";

/** RN-25: la vigencia más reciente cuyo inicio es ≤ `fecha`. */
export function vigenteA(vigencias: Vigencia[], fecha: FechaISO): Vigencia | undefined {
  return vigencias
    .filter((v) => v.vigente_desde <= fecha)
    .reduce<Vigencia | undefined>((max, v) => (!max || v.vigente_desde > max.vigente_desde ? v : max), undefined);
}

interface Borrador {
  id: number | null;
  desde: FechaISO | null;
  valor: number | null;
}

const vacio: Borrador = { id: null, desde: null, valor: null };

export function VigenciasEditor({ titulo, etiquetaValor, vigencias, onGuardar, onEliminar, hoy = hoyISO() }: Props) {
  const [nuevo, setNuevo] = useState<Borrador>(vacio);
  const [edicion, setEdicion] = useState<Borrador | null>(null);
  const [aEliminar, setAEliminar] = useState<Vigencia | null>(null);
  const [ocupado, setOcupado] = useState(false);

  const lista = vigencias ?? [];
  const actual = vigenteA(lista, hoy);

  async function guardar(b: Borrador, alTerminar: () => void) {
    if (b.desde === null || b.valor === null) return;
    setOcupado(true);
    try {
      await onGuardar({ id: b.id, vigente_desde: b.desde, valor: b.valor });
      alTerminar();
    } catch {
      // El toast global ya muestra el error; el borrador queda para corregirlo.
    } finally {
      setOcupado(false);
    }
  }

  async function eliminar(v: Vigencia) {
    setOcupado(true);
    try {
      await onEliminar(v.id);
      setAEliminar(null);
    } catch {
      // Error mostrado por el toast global.
    } finally {
      setOcupado(false);
    }
  }

  const completo = (b: Borrador) => b.desde !== null && b.valor !== null;

  return (
    <section className="rounded-lg border border-slate-200 bg-white p-4">
      <h3 className="mb-3 font-semibold text-slate-700">{titulo}</h3>

      <form
        className="mb-4 flex flex-wrap items-end gap-2"
        onSubmit={(e) => {
          e.preventDefault();
          void guardar(nuevo, () => setNuevo(vacio));
        }}
      >
        <label className="flex flex-col gap-1 text-xs text-slate-500">
          Rige desde
          <DateInput valor={nuevo.desde} onChange={(desde) => setNuevo({ ...nuevo, desde })} />
        </label>
        <label className="flex flex-col gap-1 text-xs text-slate-500">
          {etiquetaValor}
          <MoneyInput valor={nuevo.valor} onChange={(valor) => setNuevo({ ...nuevo, valor })} className="w-32" />
        </label>
        <button
          type="submit"
          disabled={ocupado || !completo(nuevo)}
          className="rounded-md bg-sky-700 px-4 py-2 text-sm font-medium text-white hover:bg-sky-800 disabled:opacity-50"
        >
          Agregar vigencia
        </button>
      </form>

      {lista.length === 0 ? (
        <p className="text-sm text-amber-700">
          Sin vigencias: no se podrá registrar nada que necesite este valor hasta definirlo.
        </p>
      ) : (
        <table className="w-full text-sm">
          <thead>
            <tr className="border-b border-slate-200 text-left text-xs text-slate-500">
              <th className="py-2 font-medium">Rige desde</th>
              <th className="py-2 text-right font-medium">{etiquetaValor}</th>
              <th className="py-2" />
              <th className="py-2" />
            </tr>
          </thead>
          <tbody>
            {lista.map((v) =>
              edicion?.id === v.id ? (
                <tr key={v.id} className="border-b border-slate-100 bg-amber-50">
                  <td className="py-2" colSpan={4}>
                    <form
                      className="flex flex-wrap items-center gap-2"
                      onSubmit={(e) => {
                        e.preventDefault();
                        void guardar(edicion, () => setEdicion(null));
                      }}
                    >
                      <DateInput
                        aria-label="Rige desde"
                        valor={edicion.desde}
                        onChange={(desde) => setEdicion({ ...edicion, desde })}
                      />
                      <MoneyInput
                        aria-label={etiquetaValor}
                        valor={edicion.valor}
                        onChange={(valor) => setEdicion({ ...edicion, valor })}
                        className="w-32"
                      />
                      <button
                        type="submit"
                        disabled={ocupado || !completo(edicion)}
                        className="rounded-md bg-sky-700 px-3 py-1.5 text-sm text-white hover:bg-sky-800 disabled:opacity-50"
                      >
                        Guardar
                      </button>
                      <button
                        type="button"
                        onClick={() => setEdicion(null)}
                        className="rounded-md border border-slate-300 px-3 py-1.5 text-sm hover:bg-white"
                      >
                        Cancelar
                      </button>
                      <p className="w-full text-xs text-amber-800">{AVISO_SOLO_NUEVOS}</p>
                    </form>
                  </td>
                </tr>
              ) : (
                <tr key={v.id} className="border-b border-slate-100">
                  <td className="py-2 tabular-nums">{formatearFecha(v.vigente_desde)}</td>
                  <td className="py-2 text-right tabular-nums">{formatearMonto(v.valor)}</td>
                  <td className="py-2 pl-3 text-xs">
                    {v.id === actual?.id && (
                      <span className="rounded bg-emerald-100 px-2 py-0.5 text-emerald-800">Vigente hoy</span>
                    )}
                    {v.vigente_desde > hoy && (
                      <span className="rounded bg-sky-100 px-2 py-0.5 text-sky-800">Futura</span>
                    )}
                  </td>
                  <td className="py-2 text-right whitespace-nowrap">
                    <button
                      type="button"
                      onClick={() => setEdicion({ id: v.id, desde: v.vigente_desde, valor: v.valor })}
                      className="px-2 text-sky-700 hover:underline"
                    >
                      Corregir
                    </button>
                    <button
                      type="button"
                      onClick={() => setAEliminar(v)}
                      className="px-2 text-red-600 hover:underline"
                    >
                      Eliminar
                    </button>
                  </td>
                </tr>
              ),
            )}
          </tbody>
        </table>
      )}

      <ConfirmDialog
        abierto={aEliminar !== null}
        titulo="Eliminar vigencia"
        textoConfirmar="Eliminar"
        peligro
        ocupado={ocupado}
        onCancelar={() => setAEliminar(null)}
        onConfirmar={() => aEliminar && void eliminar(aEliminar)}
      >
        {aEliminar && (
          <p>
            ¿Eliminar la vigencia de {formatearMonto(aEliminar.valor)} desde el{" "}
            {formatearFecha(aEliminar.vigente_desde)}?
          </p>
        )}
        <p className="text-amber-800">{AVISO_SOLO_NUEVOS}</p>
      </ConfirmDialog>
    </section>
  );
}
