import { useState } from "react";
import { Link } from "react-router-dom";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { EmptyState } from "../../components/EmptyState";
import { PageHeader } from "../../components/PageHeader";
import { formatearMonto } from "../../lib/format";
import { mostrarToast } from "../../lib/toast";
import { VigenciasEditor } from "../servicios/VigenciasEditor";
import {
  usePersonal,
  usePersonalEliminar,
  usePersonalGuardar,
  usePersonalSetActivo,
  useSueldoEliminar,
  useSueldoGuardar,
  useSueldos,
  type Persona,
  type PersonaInput,
  type Rol,
} from "./api";

const pestanas: { rol: Rol; titulo: string; singular: string }[] = [
  { rol: "guia", titulo: "Guías", singular: "guía" },
  { rol: "trabajador", titulo: "Trabajadores", singular: "trabajador" },
];

export function PersonalPage() {
  const [rol, setRol] = useState<Rol>("guia");
  const pestana = pestanas.find((p) => p.rol === rol)!;

  return (
    <>
      <PageHeader titulo="Personal">
        <Link
          to="/personal/bonos"
          className="rounded-md border border-slate-300 bg-white px-3 py-2 text-sm hover:bg-slate-50"
        >
          Bonos
        </Link>
      </PageHeader>
      <div className="mb-4 flex gap-1 border-b border-slate-200" role="tablist">
        {pestanas.map((p) => (
          <button
            key={p.rol}
            type="button"
            role="tab"
            aria-selected={p.rol === rol}
            onClick={() => setRol(p.rol)}
            className={`-mb-px border-b-2 px-4 py-2 text-sm font-medium ${
              p.rol === rol ? "border-sky-700 text-sky-800" : "border-transparent text-slate-500 hover:text-slate-700"
            }`}
          >
            {p.titulo}
          </button>
        ))}
      </div>
      <ListaPersonal key={rol} rol={rol} singular={pestana.singular} />
    </>
  );
}

function ListaPersonal({ rol, singular }: { rol: Rol; singular: string }) {
  const { data: personas } = usePersonal(rol, true);
  const guardar = usePersonalGuardar();
  const setActivo = usePersonalSetActivo();
  const eliminar = usePersonalEliminar();
  const esGuia = rol === "guia";

  // `null`: sin formulario; `{ id: null }`: nueva persona; con id: editar.
  const [formulario, setFormulario] = useState<PersonaInput | null>(null);
  const [seleccionadoId, setSeleccionadoId] = useState<number | null>(null);
  const [aEliminar, setAEliminar] = useState<Persona | null>(null);

  const seleccionado = personas?.find((p) => p.id === seleccionadoId);

  async function enviarFormulario() {
    if (!formulario) return;
    try {
      const id = await guardar.mutateAsync(formulario);
      mostrarToast(formulario.id === null ? "Persona creada." : "Cambios guardados.", "exito");
      setFormulario(null);
      setSeleccionadoId(id);
    } catch {
      // Error mostrado por el toast global.
    }
  }

  async function confirmarEliminar(p: Persona) {
    try {
      await eliminar.mutateAsync(p.id);
      mostrarToast(`«${p.nombre}» eliminado.`, "exito");
      if (seleccionadoId === p.id) setSeleccionadoId(null);
    } catch {
      // Con registros, el toast explica que solo se puede desactivar.
    } finally {
      setAEliminar(null);
    }
  }

  const editar = (p: Persona) => setFormulario({ id: p.id, nombre: p.nombre, rol: p.rol, es_dueno: p.es_dueno });

  return (
    <>
      <div className="mb-4 flex justify-end">
        <button
          type="button"
          onClick={() => setFormulario({ id: null, nombre: "", rol, es_dueno: false })}
          className="rounded-md bg-sky-700 px-4 py-2 text-sm font-medium text-white hover:bg-sky-800"
        >
          Nuevo {singular}
        </button>
      </div>

      {formulario && (
        <form
          className="mb-6 flex flex-wrap items-end gap-3 rounded-lg border border-slate-200 bg-white p-4"
          onSubmit={(e) => {
            e.preventDefault();
            void enviarFormulario();
          }}
          onKeyDown={(e) => e.key === "Escape" && setFormulario(null)}
        >
          <label className="flex flex-1 flex-col gap-1 text-xs text-slate-500">
            {formulario.id === null ? `Nombre del ${singular} nuevo` : "Nombre"}
            <input
              autoFocus
              value={formulario.nombre}
              onChange={(e) => setFormulario({ ...formulario, nombre: e.target.value })}
              className="rounded-md border border-slate-300 px-3 py-2 text-sm text-slate-800"
            />
          </label>
          {esGuia && (
            <label className="flex items-center gap-2 py-2 text-sm text-slate-700">
              <input
                type="checkbox"
                checked={formulario.es_dueno}
                onChange={(e) => setFormulario({ ...formulario, es_dueno: e.target.checked })}
              />
              Es el dueño
            </label>
          )}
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
          <p className="w-full text-xs text-slate-500">
            El rol no cambia después de crear la persona.
            {esGuia &&
              " El dueño no recibe comisión ni bonos; la marca solo se cambia en un guía sin asignaciones ni bonos."}
          </p>
        </form>
      )}

      {personas && personas.length === 0 ? (
        <EmptyState
          mensaje={`Aún no hay ${esGuia ? "guías" : "trabajadores"}. Crea el primero con «Nuevo ${singular}».`}
        />
      ) : (
        <table className="mb-8 w-full rounded-lg bg-white text-sm shadow-sm">
          <thead>
            <tr className="border-b border-slate-200 text-left text-xs text-slate-500">
              <th className="px-4 py-2 font-medium">Nombre</th>
              {!esGuia && <th className="px-4 py-2 text-right font-medium">Sueldo diario hoy</th>}
              <th className="px-4 py-2 font-medium">Estado</th>
              <th className="px-4 py-2" />
            </tr>
          </thead>
          <tbody>
            {personas?.map((p) => (
              <tr
                key={p.id}
                onClick={() => !esGuia && setSeleccionadoId(p.id)}
                className={`border-b border-slate-100 ${esGuia ? "" : "cursor-pointer"} ${
                  p.id === seleccionadoId ? "bg-sky-50" : "hover:bg-slate-50"
                } ${p.activo ? "" : "text-slate-400"}`}
              >
                <td className="px-4 py-2 font-medium">
                  {p.nombre}
                  {p.es_dueno && (
                    <span className="ml-2 rounded bg-amber-100 px-1.5 py-0.5 text-xs font-medium text-amber-800">
                      Dueño
                    </span>
                  )}
                </td>
                {!esGuia && (
                  <td className="px-4 py-2 text-right tabular-nums">
                    {p.sueldo_hoy === null ? (
                      <span className="text-amber-700">Sin definir</span>
                    ) : (
                      formatearMonto(p.sueldo_hoy)
                    )}
                  </td>
                )}
                <td className="px-4 py-2">{p.activo ? "Activo" : "Inactivo"}</td>
                <td className="px-4 py-2 text-right whitespace-nowrap" onClick={(e) => e.stopPropagation()}>
                  <button type="button" onClick={() => editar(p)} className="px-2 text-sky-700 hover:underline">
                    Editar
                  </button>
                  <button
                    type="button"
                    onClick={() => setActivo.mutate({ id: p.id, activo: !p.activo })}
                    className="px-2 text-sky-700 hover:underline"
                  >
                    {p.activo ? "Desactivar" : "Activar"}
                  </button>
                  <button type="button" onClick={() => setAEliminar(p)} className="px-2 text-red-600 hover:underline">
                    Eliminar
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      {!esGuia &&
        (seleccionado ? (
          <SueldosDeTrabajador key={seleccionado.id} trabajador={seleccionado} />
        ) : (
          personas &&
          personas.length > 0 && (
            <p className="text-sm text-slate-500">Elige un trabajador para ver y corregir su sueldo diario.</p>
          )
        ))}

      <ConfirmDialog
        abierto={aEliminar !== null}
        titulo={`Eliminar ${singular}`}
        textoConfirmar="Eliminar"
        peligro
        ocupado={eliminar.isPending}
        onCancelar={() => setAEliminar(null)}
        onConfirmar={() => aEliminar && void confirmarEliminar(aEliminar)}
      >
        <p>
          ¿Eliminar «{aEliminar?.nombre}»{esGuia ? "" : " junto con su histórico de sueldo"}?
        </p>
        <p>
          Si ya tiene {esGuia ? "asignaciones o bonos" : "días trabajados o bonos"} no se puede eliminar; en ese caso,
          desactívalo.
        </p>
      </ConfirmDialog>
    </>
  );
}

function SueldosDeTrabajador({ trabajador }: { trabajador: Persona }) {
  const sueldos = useSueldos(trabajador.id);
  const guardar = useSueldoGuardar(trabajador.id);
  const eliminar = useSueldoEliminar();

  return (
    <div className="max-w-xl">
      <h2 className="mb-3 text-lg font-semibold text-slate-800">{trabajador.nombre}</h2>
      <VigenciasEditor
        titulo="Sueldo diario"
        etiquetaValor="Sueldo diario"
        vigencias={sueldos.data}
        onGuardar={guardar.mutateAsync}
        onEliminar={eliminar.mutateAsync}
      />
    </div>
  );
}
