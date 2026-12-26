import { interfaceLanguageTag } from "@open-workspace/core/localization";

type Load<T> = (locale: string) => Promise<{ default: T }>;

// Starter text is file content. Never substitute a different language after a download failure.
export function starterTexts<T>(load: Load<T>) {
  const requests = new Map<string, Promise<T>>();
  return (locale: string) => {
    const tag = interfaceLanguageTag(locale);
    let request = requests.get(tag);
    if (!request) {
      request = load(tag).then(module => module.default).catch(error => {
        requests.delete(tag);
        throw error;
      });
      requests.set(tag, request);
    }
    return request;
  };
}
