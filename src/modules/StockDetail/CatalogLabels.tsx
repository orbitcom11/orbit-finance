import { useMemo } from "react";

import {
  type CatalogTagRef,
  groupCatalog,
  tagTitle
} from "../../types";

interface CatalogLabelsProps {
  count: number; // Jumlah label katalog mentah milik saham (untuk judul dan kondisi tampil).
  tags: CatalogTagRef[]; // Label yang sudah dilengkapi jenis dan keterangannya.
}

export function CatalogLabels({ count, tags }: CatalogLabelsProps) {
  const groups = useMemo(() => groupCatalog(tags), [tags]);
  if (count === 0) return null;

  return (
    <>
      <details className="catalog">
        <summary>Label katalog ({count})</summary>
        {groups.map((g) => (
          <div key={g.key} className="catalog__group">
            <h3>{g.label}</h3>
            <p>
              {g.tags.map((tag) => (
                <span key={`${g.key}-${tag.tag}`} className="badge badge--plain" title={tagTitle(tag)}>
                  {tag.tag}
                </span>
              ))}
            </p>
          </div>
        ))}
      </details>
    </>
  );
}