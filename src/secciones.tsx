import { DashboardPage } from "./features/dashboard/DashboardPage";
import { DiaPage } from "./features/dia/DiaPage";
import { VentasPage } from "./features/ventas/VentasPage";
import { CostosPage } from "./features/costos/CostosPage";
import { OtrosIngresosPage } from "./features/otros-ingresos/OtrosIngresosPage";
import { RemuneracionesPage } from "./features/remuneraciones/RemuneracionesPage";
import { PersonalPage } from "./features/personal/PersonalPage";
import { ServiciosPage } from "./features/servicios/ServiciosPage";
import { RespaldoPage } from "./features/respaldo/RespaldoPage";

/** Secciones de la barra lateral, en orden (docs/02-diseno.md §6.2). */
export const secciones = [
  { ruta: "/dashboard", titulo: "Dashboard", pagina: <DashboardPage /> },
  { ruta: "/dia", titulo: "Día", pagina: <DiaPage /> },
  { ruta: "/ventas", titulo: "Ventas", pagina: <VentasPage /> },
  { ruta: "/costos", titulo: "Costos", pagina: <CostosPage /> },
  { ruta: "/otros-ingresos", titulo: "Otros ingresos", pagina: <OtrosIngresosPage /> },
  { ruta: "/remuneraciones", titulo: "Remuneraciones", pagina: <RemuneracionesPage /> },
  { ruta: "/personal", titulo: "Personal", pagina: <PersonalPage /> },
  { ruta: "/servicios", titulo: "Servicios", pagina: <ServiciosPage /> },
  { ruta: "/respaldo", titulo: "Respaldo", pagina: <RespaldoPage /> },
];
