// Pemformatan angka dan waktu untuk tampilan (locale Indonesia).
const nf = (opts: Intl.NumberFormatOptions) => new Intl.NumberFormat("id-ID", opts);

// Harga: rupiah tanpa desimal (tick size IDX berupa bilangan bulat), mata uang lain 2 desimal.
export function formatPrice(value: number, currency: string): string {
  const digits = currency === "IDR" ? 0 : 2;
  return nf({ minimumFractionDigits: digits, maximumFractionDigits: digits }).format(value);
}

// Selisih bertanda: +30, -12,5. 
// Nol tanpa tanda.
export function formatSigned(value: number, maxDigits = 2): string {
  return nf({ signDisplay: "exceptZero", maximumFractionDigits: maxDigits }).format(value);
}

// Volume ringkas: 81,2 jt */
export function formatVolume(value: number): string {
  return nf({ notation: "compact", maximumFractionDigits: 1 }).format(value);
}

// "2026-12-13" -> "13 Des 2026" 
export function formatDate(iso: string | null): string {
  if (!iso) return "-";
  return new Date(`${iso}T00:00:00`).toLocaleDateString("id-ID", {
    day: "numeric",
    month: "short",
    year: "numeric",
  });
}

// Waktu dari database ("YYYY-MM-DD HH:MM:SS", UTC) -> jam lokal "14.32"
export function formatClock(utcSql: string): string {
  const d = new Date(`${utcSql.replace(" ", "T")}Z`);
  if (Number.isNaN(d.getTime())) return "-";
  return d.toLocaleTimeString("id-ID", { hour: "2-digit", minute: "2-digit" });
}