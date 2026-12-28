import assert from "node:assert/strict";
import test from "node:test";
import { convertText, MAX_TEXT_CODE_POINTS, textLength } from "../src/lib/api.js";

test("textLength counts Unicode code points", () => {
  assert.equal(textLength("あ😀い"), 3);
});

test("convertText posts the request and returns the server response", async () => {
  /** @type {{ url: string, options: RequestInit } | undefined} */
  let request;
  const result = await convertText("国語を学ぶ", async (url, options) => {
    request = { url, options };
    return new Response(JSON.stringify({ result: "國語を學ぶ", report: {} }), { status: 200 });
  });

  assert.ok(request);
  assert.equal(request.url, "/api/convert");
  assert.equal(request.options.method, "POST");
  assert.deepEqual(JSON.parse(String(request.options.body)), { text: "国語を学ぶ" });
  assert.deepEqual(result, { result: "國語を學ぶ", report: {} });
});

test("convertText reports API errors", async () => {
  await assert.rejects(
    convertText(
      "test",
      async () => new Response(JSON.stringify({ error: "too long" }), { status: 413 }),
    ),
    /too long/,
  );
});

test("convertText refuses input above the code point limit", async () => {
  let called = false;
  await assert.rejects(
    convertText("あ".repeat(MAX_TEXT_CODE_POINTS + 1), async () => {
      called = true;
      return new Response();
    }),
    /10,000文字以内/,
  );
  assert.equal(called, false);
});
