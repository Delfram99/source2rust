export function ResultSkeleton() {
  return <div className="result-skeleton" aria-hidden="true">
    <div className="skeleton-columns"><span>S2SDK declaration</span><span>Rust API</span></div>
    <div className="skeleton-group"><span /></div>
    {Array.from({ length: 5 }, (_, index) => (
      <div className="skeleton-row" key={index}><span /><span /></div>
    ))}
  </div>;
}

export function CatalogLoading() {
  return <div className="catalog-shell not-prose" role="status" aria-label="Loading catalogue">
    <div className="skeleton-overview" aria-hidden="true"><span /><span /><span /></div>
    <div className="skeleton-controls" aria-hidden="true"><span /><span /></div>
    <div className="table-container"><ResultSkeleton /></div>
  </div>;
}
