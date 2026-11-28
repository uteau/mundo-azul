// Envoltorios tipados de los comandos de costos (patrón para cada feature):
// el tipo espeja la struct de Rust y cada consulta tiene su `useQuery`.
import { useQuery } from "@tanstack/react-query";
import { llamar } from "../../lib/api";

export interface CategoriaCosto {
  id: number;
  nombre: string;
  fija: boolean;
  activa: boolean;
}

export const categoriasCostoListar = () => llamar<CategoriaCosto[]>("categorias_costo_listar");

export function useCategoriasCosto() {
  return useQuery({ queryKey: ["costos", "categorias"], queryFn: categoriasCostoListar });
}
