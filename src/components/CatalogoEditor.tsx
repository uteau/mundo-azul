import { useState } from "react";
import { mensajeDeError } from "../lib/api";
import { mostrarToast } from "../lib/toast";
import { ConfirmDialog } from "./ConfirmDialog";
import type { ElementoCatalogo } from "./CreatableSelect";

interface Props {
  elementos: ElementoCatalogo[];
  onRenombrar: (id: number, nombre: string) => Promise<unknown>;
  onSetActiva: (id: number, activa: boolean) => Promise<unknown>;
  onEliminar: (id: number) => Promise<unknown>;
}

/**
 * Administra un catálogo creable (RN-37, RN-42): renombrar, desactivar o
 * activar, y eliminar solo los que no tienen registros. Los fijos no se
 * renombran ni eliminan. Los elementos nuevos se crean desde el
 * `CreatableSelect` del formulario.
 */
export function CatalogoEditor({ elementos, onRenombrar, onSetActiva, onEliminar }: Props) {
  const [editando, setEditando] = useState<{ id: number; nombre: string } | null>(null);
  const [porEliminar, setPorEliminar] = useState<ElementoCatalogo | null>(null);

  async function intentar(f: () => Promise<unknown>, exito: string) {
    try {
      await f();
      mostrarToast(exito, "exito");
      return true;
    } catch (e) {
      mostrarToast(mensajeDeError(e));
      return false;
    }
  }

  async function guardarNombre() {
    if (!editando) return;
    const ok = await intentar(() => onRenombrar(editando.id, editando.nombre), "Nombre actualizado.");
    if (ok) setEditando(null);
  }

  async function eliminar() {
    if (!porEliminar) return;
    const e = porEliminar;
    setPorEliminar(null);
    await intentar(() => onEliminar(e.id), `Se eliminó «${e.nombre}».`);
  }

  return (
    <>
      <ConfirmDialog
        abierto={porEliminar !== null}
        titulo="Eliminar"
        textoConfirmar="Eliminar"
        peligro
        onConfirmar={() => void eliminar()}
        onCancelar={() => setPorEliminar(null)}
      >
        <p>¿Eliminar «{porEliminar?.nombre}»? Esta acción no se puede deshacer.</p>
      </ConfirmDialog>
      <ul className="divide-y divide-slate-200 rounded-lg border border-slate-200 bg-white">
        {elementos.map((e) => (
          <li key={e.id} className="flex items-center gap-3 px-4 py-2 text-sm">
            {editando?.id === e.id ? (
              <input
                autoFocus
                className="flex-1 rounded-md border border-slate-300 px-2 py-1"
                value={editando.nombre}
                onChange={(ev) => setEditando({ id: e.id, nombre: ev.target.value })}
                onKeyDown={(ev) => {
                  if (ev.key === "Enter") void guardarNombre();
                  if (ev.key === "Escape") setEditando(null);
                }}
              />
            ) : (
              <span className={`flex-1 ${e.activa ? "" : "text-slate-400 line-through"}`}>
                {e.nombre}
                {e.fija && <span className="ml-2 rounded bg-slate-100 px-1.5 text-xs text-slate-600">fija</span>}
                {!e.activa && <span className="ml-2 text-xs text-slate-500 no-underline">(fuera de uso)</span>}
              </span>
            )}
            {editando?.id === e.id ? (
              <>
                <Boton onClick={() => void guardarNombre()}>Guardar</Boton>
                <Boton onClick={() => setEditando(null)}>Cancelar</Boton>
              </>
            ) : (
              <>
                {!e.fija && <Boton onClick={() => setEditando({ id: e.id, nombre: e.nombre })}>Renombrar</Boton>}
                <Boton
                  onClick={() =>
                    void intentar(
                      () => onSetActiva(e.id, !e.activa),
                      e.activa ? `«${e.nombre}» quedó fuera de uso.` : `«${e.nombre}» vuelve a estar en uso.`,
                    )
                  }
                >
                  {e.activa ? "Desactivar" : "Activar"}
                </Boton>
                {!e.fija && !e.en_uso && (
                  <Boton peligro onClick={() => setPorEliminar(e)}>
                    Eliminar
                  </Boton>
                )}
              </>
            )}
          </li>
        ))}
      </ul>
    </>
  );
}

function Boton({
  children,
  onClick,
  peligro = false,
}: {
  children: string;
  onClick: () => void;
  peligro?: boolean;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`rounded px-2 py-1 text-xs font-medium ${
        peligro ? "text-red-600 hover:bg-red-50" : "text-sky-700 hover:bg-sky-50"
      }`}
    >
      {children}
    </button>
  );
}
