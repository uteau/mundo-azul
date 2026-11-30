import { EmptyState } from "../../components/EmptyState";
import { PageHeader } from "../../components/PageHeader";

export function DashboardPage() {
  return (
    <>
      <PageHeader titulo="Dashboard" />
      <EmptyState mensaje="Esta sección aún no está disponible." />
    </>
  );
}
