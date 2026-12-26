import { officeLocaleCapabilities, type DocumentLocaleSettings } from "@open-workspace/core/office-locale";
import { callCapability } from "@open-workspace/client-core/capabilities";
import { translate } from "@open-workspace/client-core/i18n";
import { sharingHere } from "@open-workspace/client-core/storage";

// The first editor to open a shared file may be someone other than its creator.
export async function starterLocale(id: string, locale: string) {
  if (!sharingHere()) return { uiLocale: locale, formatLocale: locale };
  const settings = await callCapability<DocumentLocaleSettings>(officeLocaleCapabilities.get, { id });
  return { uiLocale: settings.contentLanguage, formatLocale: settings.calculationLocale };
}

export async function prepareStarter<T>(locale: string, prepare: () => Promise<T>) {
  try {
    return await prepare();
  } catch (cause) {
    // The editor shell offers retry on the same file and keeps diagnostics in the console.
    throw new Error(translate("office.starter.failed", locale), { cause });
  }
}
