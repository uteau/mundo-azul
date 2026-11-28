// Envoltorios tipados de los comandos de costos (patrón para cada feature):
// el tipo espeja la struct de Rust y cada consulta tiene su `useQuery`.
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { llamar } from "../../lib/api";
import type { FechaISO } from "../../lib/types";
import type { ElementoCatalogo } from "../../components/CreatableSelect";

/** `services::categorias::Categoria`. */
export type CategoriaCosto = ElementoCatalogo;

export interface Costo {
  id: number;
  fecha: FechaISO;
  categoria_id: number;
  categoria_nombre: string;
  monto: number;
  descripcion: string | null;
}

export interface CostoInput {
  id: number | null;
  fecha: FechaISO;
  categoria_id: number | null;
  monto: number;
  descripcion: string | null;
}

export interface FiltrosCostos {
  desde: FechaISO | null;
  hasta: FechaISO | null;
  categoria_id: number | null;
}

export interface ListadoCostos {
  costos: Costo[];
  total: number;
}

export const categoriasCostoListar = () => llamar<CategoriaCosto[]>("categorias_costo_listar");
export const categoriaCostoGuardar = (id: number | null, nombre: string) =>
  llamar<CategoriaCosto>("categoria_costo_guardar", { id, nombre });
export const categoriaCostoSetActiva = (id: number, activa: boolean) =>
  llamar<CategoriaCosto>("categoria_costo_set_activa", { id, activa });
export const categoriaCostoEliminar = (id: number) => llamar<void>("categoria_costo_eliminar", { id });
export const costosListar = (filtros: FiltrosCostos) => llamar<ListadoCostos>("costos_listar", { filtros });
export const costoGuardar = (costo: CostoInput) => llamar<Costo>("costo_guardar", { costo });
export const costoEliminar = (id: number) => llamar<void>("costo_eliminar", { id });

const CLAVE_CATEGORIAS = ["costos", "categorias"];

export function useCategoriasCosto() {
  return useQuery({ queryKey: CLAVE_CATEGORIAS, queryFn: categoriasCostoListar });
}

export function useCostos(filtros: FiltrosCostos) {
  return useQuery({ queryKey: ["costos", "listado", filtros], queryFn: () => costosListar(filtros) });
}

/** Tras cualquier cambio: categorías (su `en_uso`), listados, día y reportes. */
function useInvalidarCostos() {
  const qc = useQueryClient();
  return () => {
    qc.invalidateQueries({ queryKey: ["costos"] });
    qc.invalidateQueries({ queryKey: ["dia"] });
    qc.invalidateQueries({ queryKey: ["reportes"] });
  };
}

export function useCostoGuardar() {
  const invalidar = useInvalidarCostos();
  return useMutation({ mutationFn: costoGuardar, onSuccess: invalidar });
}

export function useCostoEliminar() {
  const invalidar = useInvalidarCostos();
  return useMutation({ mutationFn: costoEliminar, onSuccess: invalidar });
}

/** Operaciones sobre las categorías, en la forma que piden `CreatableSelect` y `CatalogoEditor`. */
export function useCategoriasCostoAcciones() {
  const invalidar = useInvalidarCostos();
  const conInvalidar =
    <A extends unknown[], R>(f: (...a: A) => Promise<R>) =>
    async (...a: A) => {
      const r = await f(...a);
      invalidar();
      return r;
    };
  return {
    crear: conInvalidar((nombre: string) => categoriaCostoGuardar(null, nombre)),
    renombrar: conInvalidar((id: number, nombre: string) => categoriaCostoGuardar(id, nombre)),
    setActiva: conInvalidar(categoriaCostoSetActiva),
    eliminar: conInvalidar(categoriaCostoEliminar),
  };
}
