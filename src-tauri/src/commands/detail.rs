//! Command Tauri untuk halaman detail saham.
//! Lokasi file: src-tauri/src/commands/detail.rs
use rusqlite::{params, Connection};
use tauri::State;

use crate::models::{
    StockDetail,
    SectorRef,
    AddressInfo,
    CatalogTagRef,
    ProviderSymbol,
};
use crate::commands::stocks::{
    read_quote,
    QUOTE_COLUMNS,
};
use crate::db::Db;

/// Satu label `catalog` beserta klasifikasinya di file referensi. 
/// Label yang punya beberapa jenis (misalnya "Bank") muncul sebagai beberapa entri; yang belum terdaftar punya `kind` = None.
#[tauri::command]
pub fn get_stock_detail(db: State<'_, Db>, asset_id: i64) -> Result<StockDetail, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    query_detail(&conn, asset_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("saham dengan id {asset_id} tidak ditemukan"))
}

fn json_list(s: Option<String>) -> Vec<String> {
    s.and_then(|v| serde_json::from_str(&v).ok()).unwrap_or_default()
}

pub fn query_detail(conn: &Connection, id: i64) -> rusqlite::Result<Option<StockDetail>> {
    let sql = format!(
        "SELECT a.id, a.symbol, a.name, a.short_name, a.aliases, a.isin, a.exchange_code,
                a.currency, a.status, a.verified_at,
                sp.sector_code, sp.sector_name, sp.sub_sector, sp.listing_board, sp.listing_date,
                sp.website, sp.street, sp.city, sp.province, sp.postal_code, sp.country,
                sp.emails, sp.catalog, sp.industry, sp.sub_industry, sp.underwriters,
                {QUOTE_COLUMNS}
         FROM assets a
         JOIN stock_profiles sp ON sp.asset_id = a.id
         LEFT JOIN quotes_latest ql ON ql.asset_id = a.id
         WHERE a.id = ?1 AND a.asset_type = 'stock'"
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut rows = stmt.query(params![id])?;
    let Some(r) = rows.next()? else {
        return Ok(None);
    };

    let sector = match r.get::<_, Option<String>>(10)? {
        Some(code) => Some(SectorRef { code, name: r.get(11)? }),
        None => None,
    };

    let mut detail = StockDetail {
        id: r.get(0)?,
        symbol: r.get(1)?,
        name: r.get(2)?,
        short_name: r.get(3)?,
        aliases: json_list(r.get(4)?),
        isin: r.get(5)?,
        exchange: r.get(6)?,
        currency: r.get(7)?,
        status: r.get(8)?,
        verified_at: r.get(9)?,
        sector,
        sub_sector: r.get(12)?,
        listing_board: r.get(13)?,
        listing_date: r.get(14)?,
        website: r.get(15)?,
        address: AddressInfo {
            street: r.get(16)?,
            city: r.get(17)?,
            province: r.get(18)?,
            postal_code: r.get(19)?,
            country: r.get(20)?,
        },
        emails: json_list(r.get(21)?),
        catalog: json_list(r.get(22)?),
        industry: r.get(23)?,
        sub_industry: r.get(24)?,
        underwriters: json_list(r.get(25)?),
        quote: read_quote(r, 26)?,
        catalog_tags: Vec::new(),
        indices: Vec::new(),
        provider_symbols: Vec::new(),
    };

    detail.indices = conn
        .prepare("SELECT index_code FROM asset_indices WHERE asset_id = ?1 ORDER BY index_code")?
        .query_map(params![id], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    {
        let mut stmt = conn.prepare(
            "SELECT kind, name, launched_at, description FROM catalog_tags
             WHERE tag = ?1 ORDER BY kind", // kolom `tag` NOCASE: huruf besar/kecil tidak berpengaruh
        )?;
        for tag in &detail.catalog {
            let entries = stmt
                .query_map(params![tag], |r| {
                    Ok(CatalogTagRef {
                        tag: tag.clone(),
                        kind: Some(r.get(0)?),
                        name: r.get(1)?,
                        launched_at: r.get(2)?,
                        description: r.get(3)?,
                    })
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            if entries.is_empty() {
                detail.catalog_tags.push(CatalogTagRef {
                    tag: tag.clone(),
                    kind: None,
                    name: None,
                    launched_at: None,
                    description: None,
                });
            } else {
                detail.catalog_tags.extend(entries);
            }
        }
    }
    detail.provider_symbols = conn
        .prepare("SELECT provider, symbol FROM provider_symbols WHERE asset_id = ?1 ORDER BY provider")?
        .query_map(params![id], |r| Ok(ProviderSymbol { provider: r.get(0)?, symbol: r.get(1)? }))?
        .collect::<rusqlite::Result<_>>()?;

    Ok(Some(detail))
}