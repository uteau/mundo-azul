import { EmptyState } from "../../components/EmptyState";
import { PageHeader } from "../../components/PageHeader";

export function CostosPage() {
  return (
    <>
      <PageHeader titulo="Costos" />
      <EmptyState mensaje="Esta sección aún no está disponible." />
    </>
  );
}
