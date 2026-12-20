import { useMemo, type ReactNode } from "react";

import { 
  type StockDetail,
  indexTitleMap 
} from "../../types";
import { formatDate } from "../../lib";

import { IndexBadges } from "../Dashboard/IndexBadges";

import { CatalogLabels } from "./CatalogLabels";

function Row({ label, children }: { label: string; children: ReactNode }) {
  if (children == null || children === "") return null;
  return (
    <>
      <div className="prow">
        <dt>{label}</dt>
        <dd>{children}</dd>
      </div>
    </>
  );
}

function formatAddress(a: StockDetail["address"]): string {
  return [a.street, a.city, a.province, a.postalCode, a.country].filter(Boolean).join(", ");
}

export function CompanyProfile({ detail: d }: { detail: StockDetail }) {
  const indexTitles = useMemo(() => indexTitleMap(d.catalogTags ?? []), [d.catalogTags]);

  return (
    <>
      <div className="card">
        <h2>Profil perusahaan</h2>
        <dl className="profile">
          <Row label="Sektor">{d.sector ? (d.sector.name ?? d.sector.code) : null}</Row>
          <Row label="Sub-sektor">{d.subSector}</Row>
          <Row label="Industri">{d.industry}</Row>
          <Row label="Sub-industri">{d.subIndustry}</Row>
          <Row label="Papan pencatatan">{d.listingBoard}</Row>
          <Row label="Tanggal listing">{d.listingDate ? formatDate(d.listingDate) : null}</Row>
          <Row label="Bursa">{d.exchange}</Row>
          <Row label="ISIN">{d.isin ? <span className="mono">{d.isin}</span> : null}</Row>
          <Row label="Simbol penyedia data">
            {d.providerSymbols.length
              ? d.providerSymbols.map((p) => `${p.provider}: ${p.symbol}`).join(", ")
              : null}
          </Row>
          <Row label="Alamat">{formatAddress(d.address)}</Row>
          <Row label="Situs web">{d.website}</Row>
          <Row label="Email">{d.emails.length ? d.emails.join(", ") : null}</Row>
          <Row label="Penjamin emisi (underwriter)">
            {d.underwriters.length ? (
              <ul className="plain-list">
                {d.underwriters.map((u) => (
                  <li key={u}>{u}</li>
                ))}
              </ul>
            ) : null}
          </Row>
          <Row label="Status">{d.status}</Row>
          <Row label="Verifikasi data">
            {d.verifiedAt ? `✓ ${formatDate(d.verifiedAt)}` : "belum diverifikasi"}
          </Row>
          <Row label="Indeks">
            {d.indices.length ? <IndexBadges indices={d.indices} titles={indexTitles} /> : null}
          </Row>
        </dl>
        <CatalogLabels count={d.catalog.length} tags={d.catalogTags ?? []} />
      </div>
    </>
  );
}