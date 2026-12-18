interface PaginationProps {
  page: number;
  totalPages: number;
  onPrev: () => void;
  onNext: () => void;
}

export function Pagination({ page, totalPages, onPrev, onNext }: PaginationProps) {
  return (
    <footer className="markets__pager">
      <button disabled={page <= 1} onClick={onPrev}>
        ← Sebelumnya
      </button>
      <span>
        Halaman {page} dari {totalPages}
      </span>
      <button disabled={page >= totalPages} onClick={onNext}>
        Berikutnya →
      </button>
    </footer>
  );
}