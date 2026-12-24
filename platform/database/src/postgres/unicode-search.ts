import type { Queryable } from "./database.ts";

/**
 * In some database locales lower() folds only ASCII. Use root Unicode casing for searches
 * when available, without changing the installation's ordering or requiring ICU at install time.
 */
export function unicodeSearch() {
  let available: boolean | undefined;
  return async (on: Queryable) => {
    if (available === undefined) {
      const { rows } = await on.query<{ available: boolean }>(
        `SELECT to_regcollation('pg_catalog."und-x-icu"') IS NOT NULL AS available`,
      );
      available = rows[0].available;
    }
    return available;
  };
}
