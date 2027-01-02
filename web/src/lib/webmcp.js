import { convertText } from "./api.js";

/**
 * @typedef {{ registerTool: (tool: { name: string, description: string, inputSchema: object, execute: (input: { text: string }) => Promise<import('./types').ConversionResponse> }) => void }} ModelContext
 */

/** @type {ModelContext | undefined} */
const browserModelContext = /** @type {Navigator & { modelContext?: ModelContext }} */ (
  globalThis.navigator
).modelContext;

/** @param {Partial<ModelContext> | undefined} modelContext */
export function registerWebMcpTool(modelContext = browserModelContext) {
  if (!modelContext || typeof modelContext.registerTool !== "function") return false;

  modelContext.registerTool({
    name: "convert_japanese_orthography",
    description:\n      "日本語文を正字・正かなづかひに變換し、變換先が一つに定まらない字や置換を見送った語句の情報を返します。",
    inputSchema: {
      type: "object",
      properties: {
        text: { type: "string", description: "變換する日本語文（最大10,000文字）" },
      },
      required: ["text"],
    },
    /** @param {{ text: string }} input */
    execute: async ({ text }) => convertText(text),
  });

  return true;
}
