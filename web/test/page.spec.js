import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/svelte";
import { afterEach, expect, test, vi } from "vitest";
import Page from "../src/routes/+page.svelte";

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

test("shows the loading, result, report, and edited-input states", async () => {
  /** @type {(response: { ok: boolean, json: () => Promise<object> }) => void} */
  let resolveFetch = () => {};
  vi.stubGlobal(
    "fetch",
    vi.fn(
      () =>
        new Promise((resolve) => {
          resolveFetch = resolve;
        }),
    ),
  );
  render(Page);

  const input = /** @type {HTMLTextAreaElement} */ (screen.getByRole("textbox", { name: "原文" }));
  const convertButton = /** @type {HTMLButtonElement} */ (
    screen.getByRole("button", { name: /變換する/ })
  );
  const clearButton = /** @type {HTMLButtonElement} */ (
    screen.getByRole("button", { name: "消去" })
  );
  expect(convertButton.disabled).toBe(true);

  await fireEvent.input(input, { target: { value: "国語を学ぶ" } });
  expect(convertButton.disabled).toBe(false);
  await fireEvent.click(convertButton);

  expect(input.disabled).toBe(false);
  expect(clearButton.disabled).toBe(false);
  expect(convertButton.disabled).toBe(true);
  expect(screen.getByRole("status").textContent).toContain("變換してゐます");

  resolveFetch({
    ok: true,
    json: async () => ({
      result: "國語を學ぶ",
      report: {
        unresolved_ambiguous_characters: [],
        boundary_skipped_compound_replacements: [],
        unresolved_bunka_replacements: [{ source: "例", target: "例", count: 1 }],
      },
    }),
  });

  await waitFor(() => expect(screen.getByText("國語を學ぶ")).toBeTruthy());
  expect(screen.getByRole("status").textContent).toContain("變換が完了");
  expect(\n    screen.getByRole("heading", { name: "變換先が一つに定まらない字・置換を見送った語句" }),\n  ).toBeTruthy();
  expect(screen.getByText("例 → 例（1件）")).toBeTruthy();

  await fireEvent.input(input, { target: { value: "別の文章" } });
  expect(screen.queryByText("國語を學ぶ")).toBeNull();
  expect(screen.getByRole("status").textContent).toContain("入力が變はりました");
});

test("shows API errors and lets the user clear the input", async () => {
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => ({
      ok: false,
      json: async () => ({ error: "requestが多すぎます。" }),
    })),
  );
  render(Page);

  const input = /** @type {HTMLTextAreaElement} */ (screen.getByRole("textbox", { name: "原文" }));
  await fireEvent.input(input, { target: { value: "国語を学ぶ" } });
  await fireEvent.click(screen.getByRole("button", { name: /變換する/ }));

  expect((await screen.findByRole("alert")).textContent).toContain("requestが多すぎます");
  await fireEvent.click(screen.getByRole("button", { name: "消去" }));
  expect(input.value).toBe("");
  expect(screen.getByRole("status").textContent).toContain("入力を消去しました");
  expect(
    /** @type {HTMLButtonElement} */ (screen.getByRole("button", { name: /變換する/ })).disabled,
  ).toBe(true);
});

test("converts after input settles and ignores an obsolete response", async () => {
  vi.useFakeTimers();
  /** @type {Array<(response: { ok: boolean, json: () => Promise<object> }) => void>} */
  const pendingResponses = [];
  const fetchMock = vi.fn(
    () =>
      new Promise((resolve) => {
        pendingResponses.push(resolve);
      }),
  );
  vi.stubGlobal("fetch", fetchMock);
  render(Page);

  const input = /** @type {HTMLTextAreaElement} */ (screen.getByRole("textbox", { name: "原文" }));
  await fireEvent.input(input, { target: { value: "最初の文章" } });
  await vi.advanceTimersByTimeAsync(400);
  expect(fetchMock).toHaveBeenCalledTimes(0);

  await fireEvent.input(input, { target: { value: "新しい文章" } });
  await vi.advanceTimersByTimeAsync(499);
  expect(fetchMock).toHaveBeenCalledTimes(0);
  await vi.advanceTimersByTimeAsync(1);
  expect(fetchMock).toHaveBeenCalledTimes(1);

  await fireEvent.input(input, { target: { value: "最後の文章" } });
  await vi.advanceTimersByTimeAsync(500);
  expect(fetchMock).toHaveBeenCalledTimes(2);

  vi.useRealTimers();
  pendingResponses[1]({
    ok: true,
    json: async () => ({
      result: "新しい結果",
      report: {
        unresolved_ambiguous_characters: [],
        boundary_skipped_compound_replacements: [],
        unresolved_bunka_replacements: [],
      },
    }),
  });
  await screen.findByText("新しい結果");

  let signalOldJsonRead = /** @type {() => void} */ (() => {});
  const oldJsonRead = /** @type {Promise<void>} */ (
    new Promise((resolve) => {
      signalOldJsonRead = () => resolve(undefined);
    })
  );
  pendingResponses[0]({
    ok: true,
    json: async () => {
      signalOldJsonRead();
      return {
        result: "古い結果",
        report: {
          unresolved_ambiguous_characters: [],
          boundary_skipped_compound_replacements: [],
          unresolved_bunka_replacements: [],
        },
      };
    },
  });
  await oldJsonRead;
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(screen.queryByText("古い結果")).toBeNull();
});

test("waits for IME composition to finish before scheduling conversion", async () => {
  vi.useFakeTimers();
  const fetchMock = vi.fn(async () => ({
    ok: true,
    json: async () => ({
      result: "かな",
      report: {
        unresolved_ambiguous_characters: [],
        boundary_skipped_compound_replacements: [],
        unresolved_bunka_replacements: [],
      },
    }),
  }));
  vi.stubGlobal("fetch", fetchMock);
  render(Page);

  const input = /** @type {HTMLTextAreaElement} */ (screen.getByRole("textbox", { name: "原文" }));
  await fireEvent.compositionStart(input);
  await fireEvent.input(input, { target: { value: "かな" } });
  await vi.advanceTimersByTimeAsync(600);
  expect(fetchMock).toHaveBeenCalledTimes(0);

  await fireEvent.compositionEnd(input);
  await vi.advanceTimersByTimeAsync(499);
  expect(fetchMock).toHaveBeenCalledTimes(0);
  await vi.advanceTimersByTimeAsync(1);
  expect(fetchMock).toHaveBeenCalledTimes(1);
  vi.useRealTimers();
});
