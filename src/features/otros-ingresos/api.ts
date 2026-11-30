// Envoltorios tipados de los comandos de otros ingresos.
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { llamar } from "../../lib/api";
import type { FechaISO } from "../../lib/types";
import type { ElementoCatalogo } from "../../components/CreatableSelect";

/** `services::categorias::Categoria`. */
export type CategoriaOtroIngreso = ElementoCatalogo;

export interface OtroIngreso {
  id: number;
  fecha: FechaISO;
  categoria_id: number;
  categoria_nombre: string;
  monto: number;
}

export interface OtroIngresoInput {
  id: number | null;
  fecha: FechaISO;
  categoria_id: number | null;
  monto: number;
}

export interface FiltrosOtrosIngresos {
  desde: FechaISO | null;
  hasta: FechaISO | null;
  categoria_id: number | null;
}

export interface ListadoOtrosIngresos {
  otros_ingresos: OtroIngreso[];
  total: number;
}

export const categoriasOtroIngresoListar = () =>
  llamar<CategoriaOtroIngreso[]>("categorias_otro_ingreso_listar");
export const categoriaOtroIngresoGuardar = (id: number | null, nombre: string) =>
  llamar<CategoriaOtroIngreso>("categoria_otro_ingreso_guardar", { id, nombre });
export const categoriaOtroIngresoSetActiva = (id: number, activa: boolean) =>
  llamar<CategoriaOtroIngreso>("categoria_otro_ingreso_set_activa", { id, activa });
export const categoriaOtroIngresoEliminar = (id: number) =>
  llamar<void>("categoria_otro_ingreso_eliminar", { id });
export const otrosIngresosListar = (filtros: FiltrosOtrosIngresos) =>
  llamar<ListadoOtrosIngresos>("otros_ingresos_listar", { filtros });
export const otroIngresoGuardar = (otroIngreso: OtroIngresoInput) =>
  llamar<OtroIngreso>("otro_ingreso_guardar", { otroIngreso });
export const otroIngresoEliminar = (id: number) => llamar<void>("otro_ingreso_eliminar", { id });

const CLAVE_CATEGORIAS = ["otros-ingresos", "categorias"];

export function useCategoriasOtroIngreso() {
  return useQuery({ queryKey: CLAVE_CATEGORIAS, queryFn: categoriasOtroIngresoListar });
}

export function useOtrosIngresos(filtros: FiltrosOtrosIngresos) {
  return useQuery({
    queryKey: ["otros-ingresos", "listado", filtros],
    queryFn: () => otrosIngresosListar(filtros),
  });
}

/** Tras cualquier cambio: categorías (su `en_uso`), listados, día y reportes. */
function useInvalidarOtrosIngresos() {
  const qc = useQueryClient();
  return () => {
    qc.invalidateQueries({ queryKey: ["otros-ingresos"] });
    qc.invalidateQueries({ queryKey: ["dia"] });
    qc.invalidateQueries({ queryKey: ["reportes"] });
  };
}

export function useOtroIngresoGuardar() {
  const invalidar = useInvalidarOtrosIngresos();
  return useMutation({ mutationFn: otroIngresoGuardar, onSuccess: invalidar });
}

export function useOtroIngresoEliminar() {
  const invalidar = useInvalidarOtrosIngresos();
  return useMutation({ mutationFn: otroIngresoEliminar, onSuccess: invalidar });
}

/** Operaciones sobre las categorías, en la forma que piden `CreatableSelect` y `CatalogoEditor`. */
export function useCategoriasOtroIngresoAcciones() {
  const invalidar = useInvalidarOtrosIngresos();
  const conInvalidar =
    <A extends unknown[], R>(f: (...a: A) => Promise<R>) =>
    async (...a: A) => {
      const r = await f(...a);
      invalidar();
      return r;
    };
  return {
    crear: conInvalidar((nombre: string) => categoriaOtroIngresoGuardar(null, nombre)),
    renombrar: conInvalidar((id: number, nombre: string) => categoriaOtroIngresoGuardar(id, nombre)),
    setActiva: conInvalidar(categoriaOtroIngresoSetActiva),
    eliminar: conInvalidar(categoriaOtroIngresoEliminar),
  };
}
