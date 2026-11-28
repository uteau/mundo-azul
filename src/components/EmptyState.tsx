export function EmptyState({ mensaje }: { mensaje: string }) {
  return (
    <div className="rounded-lg border border-dashed border-slate-300 p-10 text-center text-slate-500">
      {mensaje}
    </div>
  );
}
