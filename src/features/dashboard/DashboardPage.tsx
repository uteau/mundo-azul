import { useState } from "react";
import { PageHeader } from "../../components/PageHeader";
import { FiltrosBar, filtrosIniciales, type Filtros } from "./FiltrosBar";
import { UtilidadWidget } from "./widgets/UtilidadWidget";

// Los filtros son de la pantalla: todos los widgets leen el mismo rango y
// período; cada uno usa además los filtros contextuales que le correspondan.
export function DashboardPage() {
  const [filtros, setFiltros] = useState<Filtros>(filtrosIniciales);

  return (
    <>
      <PageHeader titulo="Dashboard" />
      <FiltrosBar value={filtros} onChange={setFiltros} />
      <UtilidadWidget filtros={filtros} />
    </>
  );
}
