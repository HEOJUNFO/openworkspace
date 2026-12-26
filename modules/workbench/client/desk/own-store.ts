/*
 * The person's own picture, made smaller, kept on this device. Drive records every reading of a file's bytes as a
 * download and lets nothing keep them, so a page that read the picture each time it opens would move megabytes and fill
 * the record. One picture is kept, for one person in one organization. It goes when they sign out or change either, when
 * the desk no longer has it, and when Drive no longer lets them read it.
 */
import type { Tones } from "./own";

export interface Kept { file: string; version: number; image: Blob; blur: string; tones: Tones }

/** Whose picture is kept, so that a page without one need not open the store. The manifest reads it too. */
export const KEPT = "open-workspace.workbench.picture";
const [STORE, ONLY] = ["pictures", "desk"];

async function access<T>(mode: IDBTransactionMode, run: (store: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  const db = await new Promise<IDBDatabase>((resolve, reject) => {
    const request = indexedDB.open("open-workspace-workbench", 1);
    request.onupgradeneeded = () => { request.result.createObjectStore(STORE); };
    request.onerror = () => reject(request.error);
    request.onsuccess = () => resolve(request.result);
  });
  try {
    return await new Promise<T>((resolve, reject) => {
      const transaction = db.transaction(STORE, mode);
      const request = run(transaction.objectStore(STORE));
      transaction.oncomplete = () => resolve(request.result);
      transaction.onabort = transaction.onerror = () => reject(transaction.error);
    });
  } finally {
    db.close();
  }
}

export async function keptPicture(scope: string, file: string, version: number): Promise<Kept | undefined> {
  try {
    if (localStorage.getItem(KEPT) !== scope) return;
    const kept: Kept | undefined = await access("readonly", store => store.get(ONLY));
    return kept?.file === file && kept.version === version ? kept : undefined;
  } catch { /* Storage is off: the picture is read again. */ }
}

export async function keepPicture(scope: string, picture: Kept) {
  try {
    localStorage.setItem(KEPT, scope);
    await access("readwrite", store => store.put(picture, ONLY));
  } catch { /* Storage is off or full: the picture is read again next time. */ }
}

export async function dropPicture() {
  try {
    if (localStorage.getItem(KEPT) === null) return;
    await access("readwrite", store => store.delete(ONLY));
    localStorage.removeItem(KEPT);
  } catch { /* Nothing was kept. */ }
}
