import { imageEmojiUrl } from "@open-workspace/chat-contracts";
import { MESSAGE_LIMIT, textColors } from "@open-workspace/chat-contracts/text";
import type { RichDraft } from "./rich-draft.ts";

// Template contents stay inert. Only text, safe link destinations and Chat's own marks leave the template.
export function pastedRich(fragment: DocumentFragment): RichDraft | undefined {
  const draft: RichDraft = { text: "", styles: [], picked: [] };
  const counters = new WeakMap<HTMLElement, number>();
  function append(value: string, style = "") {
    value = value.slice(0, MESSAGE_LIMIT + 1 - draft.text.length);
    draft.text += value;
    for (let i = 0; i < value.length; i++) draft.styles.push(style);
  }
  function line() { if (draft.text && !draft.text.endsWith("\n")) append("\n"); }
  function visit(node: Node, style = "", depth = 0, preserveLines = false) {
    if (depth > 64 || draft.text.length > MESSAGE_LIMIT) return;
    if (node.nodeType === Node.TEXT_NODE) {
      const text = (node.textContent ?? "").replaceAll("\u00a0", " ");
      if (style === "pre" || preserveLines) append(text, style);
      else if (!text.includes("\n")) append(text, style);
      else if (text.trim()) append(text.split("\n").map((line, index, lines) => {
        if (index) line = line.trimStart();
        return index === lines.length - 1 ? line : line.trimEnd();
      }).join(" "), style);
      return;
    }
    if (!(node instanceof HTMLElement)) return;
    const tag = node.localName;
    const css = node.style;
    if (["style", "script", "noscript", "iframe", "object", "template", "head", "title", "xml"].includes(tag) || node.hidden || css.display === "none" || css.visibility === "hidden") return;
    if (tag === "br") { append("\n"); return; }
    if (tag === "img") {
      const alt = node.getAttribute("alt") ?? "";
      if (imageEmojiUrl(alt) || /\p{Extended_Pictographic}/u.test(alt)) append(alt, style);
      return;
    }
    const block = /^(p|div|pre|blockquote|li|ul|ol|h[1-6]|tr)$/.test(tag);
    if (block) line();
    if (tag === "blockquote" && node.firstElementChild?.localName !== "p") append("> ");
    if (tag === "p" && node.parentElement?.localName === "blockquote") append("> ");
    if (tag === "li") {
      const list = node.parentElement;
      if (list?.localName === "ol") {
        const number = (counters.get(list) ?? 0) + 1;
        counters.set(list, number);
        append(number + ". ");
      } else append("- ");
    }
    if ((tag === "td" || tag === "th") && node.previousElementSibling) append("\t");
    if (tag === "pre" || (tag === "code" && node.classList.contains("ch-code-block"))) style = "pre";
    if (style !== "pre") {
      if (/^(b|strong|th|h[1-6])$/.test(tag) || css.fontWeight === "bold" || Number(css.fontWeight) >= 600) style += "*";
      const color = Object.entries(textColors).find(([, name]) => name === node.dataset.chatColor);
      if (color) style += color[0];
      if (tag === "u" || css.textDecoration.includes("underline") || css.textDecorationLine.includes("underline")) style += "U";
      if (tag === "em" || tag === "i" || css.fontStyle === "italic") style += "_";
      if (/^(s|strike|del)$/.test(tag) || css.textDecoration.includes("line-through") || css.textDecorationLine.includes("line-through")) style += "~";
      if (tag === "code" || style.includes("`")) style = "`";
      style = [...new Set(style)].join("");
    }
    const keepLines = preserveLines || css.whiteSpace.startsWith("pre") || css.whiteSpace === "break-spaces";
    for (const child of node.childNodes) visit(child, style, depth + 1, keepLines);
    if (tag === "a") {
      const url = node.getAttribute("href") ?? "";
      if (/^https?:\/\/[^\s<>]+$/i.test(url) && url !== node.textContent?.trim()) append(" " + url);
    }
    if (block) line();
  }
  for (const node of fragment.childNodes) visit(node);
  draft.text = draft.text.trimEnd();
  draft.styles.length = draft.text.length;
  if (draft.text && draft.text.length <= MESSAGE_LIMIT) return draft;
}
