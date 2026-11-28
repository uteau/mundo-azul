import { EmptyState } from "../../components/EmptyState";
import { PageHeader } from "../../components/PageHeader";

export function ServiciosPage() {
  return (
    <>
      <PageHeader titulo="Servicios" />
      <EmptyState mensaje="Esta sección aún no está disponible." />
    </>
  );
}
