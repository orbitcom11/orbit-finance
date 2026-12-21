import { 
  ChevronLeft, 
  ChevronRight, 
} from "lucide-react";

interface PaginationProps {
  page: number;
  totalPages: number;
  onPrev: () => void;
  onNext: () => void;
}

export function Pagination({ page, totalPages, onPrev, onNext }: PaginationProps) {
  const hasPrev = page > 1;
  const hasNext = page < totalPages;

  return (
    <footer className="markets__pager">
      <button type="button" data-hidden={!hasPrev || undefined} onClick={onPrev}>
        <ChevronLeft size={16} aria-hidden="true" />
        Sebelumnya
      </button>
      <span>
        Halaman {page} dari {totalPages}
      </span>
      <button type="button" data-hidden={!hasNext || undefined} onClick={onNext}>
        Berikutnya
        <ChevronRight size={16} aria-hidden="true" />
      </button>
    </footer>
  );
}