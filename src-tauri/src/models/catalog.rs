use serde::Serialize;

// ---------------------------------------------------------------
// Referensi label katalog (idx_catalog_tags.json)
// ---------------------------------------------------------------
pub const SUPPORTED_TAGS_VERSION: u32 = 3;
pub const TAG_KINDS: [&str; 8] = [
    "index", 
    "sector", 
    "board", 
    "sub_sector", 
    "industry",
    "sub_industry",
    "feature", 
    "other",
];

// Satu label `catalog` beserta klasifikasinya. 
// Label yang punya beberapa jenis (misalnya "Bank") muncul sebagai beberapa entri; `kind` null = belum diklasifikasikan di file referensi.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogTagRef {
    pub tag: String, /// Ejaan seperti yang tertulis di catalog saham.
    pub kind: Option<String>,
    pub name: Option<String>,
    pub launched_at: Option<String>, /// Tanggal peluncuran (YYYY-MM-DD).
    pub description: Option<String>,
}