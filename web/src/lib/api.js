export const MAX_TEXT_CODE_POINTS = 10_000;

/** @param {string} text */
export function textLength(text) {
  return Array.from(text).length;
}

/**
 * @param {string} text
 * @param {(url: string, options: RequestInit) => Promise<Response>} fetcher
 * @returns {Promise<import('./types').ConversionResponse>}
 */
export async function convertText(text, fetcher = fetch) {
  if (textLength(text) > MAX_TEXT_CODE_POINTS) {
    throw new Error(
      `入力は${MAX_TEXT_CODE_POINTS.toLocaleString("ja-JP")}文字以内にしてください。`,
    );
  }

  const response = await fetcher("/api/convert", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ text }),
  });
  const body = await response.json().catch(() => ({}));

  if (!response.ok) {
    throw new Error(body.error || `變換に失敗しました（HTTP ${response.status}）。`);
  }

  return /** @type {import('./types').ConversionResponse} */ (body);
}
