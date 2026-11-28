import { EmptyState } from "../../components/EmptyState";
import { PageHeader } from "../../components/PageHeader";

export function VentasPage() {
  return (
    <>
      <PageHeader titulo="Ventas" />
      <EmptyState mensaje="Esta sección aún no está disponible." />
    </>
  );
}
