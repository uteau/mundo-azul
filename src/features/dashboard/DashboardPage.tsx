import { useState } from "react";
import { PageHeader } from "../../components/PageHeader";
import { useServicios } from "../servicios/api";
import { FiltrosBar, filtrosIniciales, type FiltroContextual, type Filtros } from "./FiltrosBar";
import { MargenServicioWidget } from "./widgets/MargenServicioWidget";
import { UtilidadWidget } from "./widgets/UtilidadWidget";
import { VentasServicioWidget } from "./widgets/VentasServicioWidget";

// Los filtros son de la pantalla: todos los widgets leen el mismo rango y
// período; cada uno usa además los filtros contextuales que le correspondan
// (el de servicio, solo los widgets por servicio).
export function DashboardPage() {
  const [filtros, setFiltros] = useState<Filtros>(filtrosIniciales);
  // Los inactivos también: tienen ventas pasadas que analizar (RN-44).
  const servicios = useServicios(true);

  const contextuales: FiltroContextual[] = [
    {
      dimension: "servicios",
      titulo: "Servicio",
      opciones: (servicios.data ?? []).map((s) => ({ id: s.id, nombre: s.nombre })),
    },
  ];

  return (
    <>
      <PageHeader titulo="Dashboard" />
      <FiltrosBar value={filtros} onChange={setFiltros} contextuales={contextuales} />
      <UtilidadWidget filtros={filtros} />
      <VentasServicioWidget filtros={filtros} />
      <MargenServicioWidget filtros={filtros} />
    </>
  );
}
