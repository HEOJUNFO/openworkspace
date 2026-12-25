/*
 * Which currency people pay in where a format region points, to start a new amount with (GLB-039). `Intl` knows how to
 * write a currency and not where it is used, so the regions are data here: each currency in use as ISO 4217 lists it,
 * with the regions of CLDR 48 that use it now. Where a region has two, the one it issues itself is taken. Funds, metals
 * and currencies that were replaced (HRK, BGN, ANG) are left out, because nobody files a new amount in one.
 */
const regionsOf: Record<string, string> = {
  AED: "AE", AFN: "AF", ALL: "AL", AMD: "AM", AOA: "AO", ARS: "AR", AUD: "AU CC CX HM KI NF NR TV", AWG: "AW", AZN: "AZ",
  BAM: "BA", BBD: "BB", BDT: "BD", BHD: "BH", BIF: "BI", BMD: "BM", BND: "BN", BOB: "BO", BRL: "BR", BSD: "BS", BTN: "BT",
  BWP: "BW", BYN: "BY", BZD: "BZ", CAD: "CA", CDF: "CD", CHF: "CH LI", CLP: "CL", CNY: "CN", COP: "CO", CRC: "CR", CUP: "CU",
  CVE: "CV", CZK: "CZ", DJF: "DJ", DKK: "DK FO GL", DOP: "DO", DZD: "DZ", EGP: "EG", ERN: "ER", ETB: "ET",
  EUR: "AD AT AX BE BG BL CY DE EA EE ES FI FR GF GP GR HR IC IE IT LT LU LV MC ME MF MQ MT NL PM PT RE SI SK SM TF VA XK YT",
  FJD: "FJ", FKP: "FK", GBP: "GB GG GS IM JE TA", GEL: "GE", GHS: "GH", GIP: "GI", GMD: "GM", GNF: "GN", GTQ: "GT", GYD: "GY",
  HKD: "HK", HNL: "HN", HTG: "HT", HUF: "HU", IDR: "ID", ILS: "IL PS", INR: "IN", IQD: "IQ", IRR: "IR", ISK: "IS", JMD: "JM",
  JOD: "JO", JPY: "JP", KES: "KE", KGS: "KG", KHR: "KH", KMF: "KM", KPW: "KP", KRW: "KR", KWD: "KW", KYD: "KY", KZT: "KZ",
  LAK: "LA", LBP: "LB", LKR: "LK", LRD: "LR", LSL: "LS", LYD: "LY", MAD: "EH MA", MDL: "MD", MGA: "MG", MKD: "MK", MMK: "MM",
  MNT: "MN", MOP: "MO", MRU: "MR", MUR: "MU", MVR: "MV", MWK: "MW", MXN: "MX", MYR: "MY", MZN: "MZ", NAD: "NA", NGN: "NG",
  NIO: "NI", NOK: "BV NO SJ", NPR: "NP", NZD: "CK NU NZ PN TK", OMR: "OM", PAB: "PA", PEN: "PE", PGK: "PG", PHP: "PH", PKR: "PK",
  PLN: "PL", PYG: "PY", QAR: "QA", RON: "RO", RSD: "RS", RUB: "RU", RWF: "RW", SAR: "SA", SBD: "SB", SCR: "SC", SDG: "SD",
  SEK: "SE", SGD: "SG", SHP: "AC SH", SLE: "SL", SOS: "SO", SRD: "SR", SSP: "SS", STN: "ST", SYP: "SY", SZL: "SZ", THB: "TH",
  TJS: "TJ", TMT: "TM", TND: "TN", TOP: "TO", TRY: "TR", TTD: "TT", TWD: "TW", TZS: "TZ", UAH: "UA", UGX: "UG",
  USD: "AS BQ DG EC FM GU IO MH MP PR PW SV TC TL UM US VG VI", UYU: "UY", UZS: "UZ", VES: "VE", VND: "VN", VUV: "VU", WST: "WS",
  XAF: "CF CG CM GA GQ TD", XCD: "AG AI DM GD KN LC MS VC", XCG: "CW SX", XOF: "BF BJ CI GW ML NE SN TG", XPF: "NC PF WF",
  YER: "YE", ZAR: "ZA", ZMW: "ZM", ZWG: "ZW",
};

const currencyOf = new Map(Object.entries(regionsOf).flatMap(([currency, regions]) => regions.split(" ").map((region) => [region, currency])));

/** Every currency in use, by its ISO 4217 code. */
export const currencies: readonly string[] = Object.keys(regionsOf);

/** The code in capitals when it is a currency in use, whatever the case it was typed in. */
export function currencyCode(value: string): string | undefined {
  const code = value.trim().toUpperCase();
  return Object.hasOwn(regionsOf, code) ? code : undefined;
}

/** The currency of a tag's region, or of the region its language is most used in: `zh` is `CNY`, `es-419` has none. */
export function currencyOfLocale(tag: string): string | undefined {
  try {
    return currencyOf.get(new Intl.Locale(tag).maximize().region ?? "");
  } catch {
    return undefined;
  }
}
