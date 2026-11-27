import i18n from "../i18n";

/** "3 h 20 min", "45 min" ou "menos de 1 min". */
export function formatarTempo(segundos: number): string {
  const minutos = Math.floor(segundos / 60);
  if (minutos < 1) return i18n.t("jogo.menosDeUmMinuto");
  const horas = Math.floor(minutos / 60);
  return horas > 0
    ? i18n.t("jogo.horasMinutos", { h: horas, m: minutos % 60 })
    : i18n.t("jogo.minutos", { m: minutos });
}

/** Data de lançamento por extenso ("12 de março de 2020"), em UTC como o IGDB a dá. */
export function formatarLancamento(segundosUnix: number): string {
  return new Date(segundosUnix * 1000).toLocaleDateString(i18n.language, { dateStyle: "long", timeZone: "UTC" });
}

/** Data da última partida por extenso no idioma atual ("hoje", "ontem" ou "12 de março"). */
export function formatarData(segundosUnix: number): string {
  const data = new Date(segundosUnix * 1000);
  const dias = Math.round((new Date().setHours(0, 0, 0, 0) - new Date(data).setHours(0, 0, 0, 0)) / 86_400_000);
  if (dias <= 1) {
    return new Intl.RelativeTimeFormat(i18n.language, { numeric: "auto" }).format(-dias, "day");
  }
  return data.toLocaleDateString(i18n.language, { day: "numeric", month: "long" });
}

const UNIDADES = ["byte", "kilobyte", "megabyte", "gigabyte", "terabyte"] as const;

/** Tamanho em bytes no idioma atual ("734 MB", "1,4 GB"), em base 1024 como o Explorer. */
export function formatarBytes(bytes: number): string {
  let valor = bytes;
  let i = 0;
  while (valor >= 1024 && i < UNIDADES.length - 1) {
    valor /= 1024;
    i++;
  }
  return new Intl.NumberFormat(i18n.language, {
    style: "unit",
    unit: UNIDADES[i],
    unitDisplay: "short",
    maximumFractionDigits: i === 0 ? 0 : 1,
  }).format(valor);
}

/** Data e hora curtas ("26/11/2026 14:30"). */
export function formatarDataHora(segundosUnix: number): string {
  return new Date(segundosUnix * 1000).toLocaleString(i18n.language, { dateStyle: "short", timeStyle: "short" });
}
