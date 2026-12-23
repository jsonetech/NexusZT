// S8 Verificador público (DESIGN.md §13, §24): the account-free verification
// screen. A holder of an evidence bundle drops or chooses the JSON file, the
// gateway's public `POST /v1/verify` decides it, and the answer is rendered per
// check under the Seal `lg` with what the bundle proves and does not prove.
//
// §24: the empty state is the drop zone, the loading state is the checks one
// by one, the error state names the concrete reason. Nothing is claimed before
// the gateway answers, and the screen never says the file stays on the device:
// the verification runs on the gateway.
//
// Pure view: createElement and textContent only, the five states of §11.11.

import { SEAL_TEXT, createSeal, sealSymbol } from "../design/seal.js";
import { element } from "../widgets/history.table/view.js";

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/** The check ids of the gateway verdict, in their fixed order. */
export const CHECK_ORDER = Object.freeze([
  "receipt_signature",
  "chain_prev_hash",
  "merkle_inclusion",
  "checkpoint_root",
  "tsa_token",
]);

/** Human label and fallback of each check. */
const CHECK_TEXT = Object.freeze({
  receipt_signature: ["verify.check.signature", "Receipt signature"],
  chain_prev_hash: ["verify.check.chain", "Chain link"],
  merkle_inclusion: ["verify.check.inclusion", "Included in the tree"],
  checkpoint_root: ["verify.check.root", "Checkpoint root"],
  tsa_token: ["verify.check.tsa", "Timestamp (TSA)"],
});

/** Written form of each check status (never colour alone, §15). */
const STATUS_TEXT = Object.freeze({
  ok: ["verify.status.ok", "Passed"],
  failed: ["verify.status.failed", "Failed"],
  not_checked: ["verify.status.not_checked", "Not checked"],
  not_present: ["verify.status.not_present", "Not in the bundle"],
});

const STATUS_TONE = Object.freeze({
  ok: "ok",
  failed: "danger",
  not_checked: "warn",
  not_present: "neutral",
});

/** The S8 state of one verifier answer: `state` plus the verdict or a reason. */
export function verifierView(response) {
  if (!response) return { state: "offline", code: "", detail: "", retryAfter: null, verdict: null };
  if (!response.ok) {
    if (response.status === 429) {
      return {
        state: "forbidden",
        code: "HTTP 429",
        detail: "",
        retryAfter: response.headers?.get?.("Retry-After") ?? null,
        verdict: null,
      };
    }
    if (!response.status) return { state: "offline", code: "", detail: "", retryAfter: null, verdict: null };
    const detail = String(response.json?.detail ?? response.json?.error ?? response.text ?? "");
    return {
      state: "error",
      code: `HTTP ${response.status}`,
      detail,
      retryAfter: null,
      verdict: null,
    };
  }
  const verdict = response.json;
  if (!verdict || typeof verdict.valid !== "boolean" || !Array.isArray(verdict.checks)) {
    return {
      state: "error",
      code: "MALFORMED_VERDICT",
      detail: "the gateway answered without a verdict",
      retryAfter: null,
      verdict: null,
    };
  }
  return { state: "data", code: "", detail: "", retryAfter: null, verdict };
}

/**
 * Builds S8 into the element it returns. Options: `document`, `vocab`,
 * `api` (`{ verifyBundle }`), `readFile` (injectable for tests; defaults to
 * the File text).
 *
 * Returns `{ element, load, verify, state, verdict, destroy }`: `load(file)`
 * reads and verifies a File, `verify(bundle)` posts one already-parsed bundle.
 */
export function createPublicVerifier(options = {}) {
  const document = options.document ?? globalThis.document;
  const vocab = options.vocab ?? DEFAULT_VOCAB;
  const api = options.api ?? {};
  const readFile = options.readFile ?? ((file) => file.text());
  // The widget's configSchema (verify.upload) narrows what the input accepts
  // and how large a bundle may be; the defaults are the public verifier's.
  const accept = Array.isArray(options.accept) && options.accept.length ? options.accept.join(",") : "application/json,.json";
  const maxSizeMb = Number.isFinite(Number(options.maxSizeMb)) ? Number(options.maxSizeMb) : null;
  // The manifest's optional showDetails: false keeps the checks but drops the
  // two proof-limit lists.
  const showDetails = options.showDetails !== false;
  const text = (key, fallback) => vocab(key, fallback);

  let state = "empty";
  let lastBundle = null;
  let lastVerdict = null;
  let lastFileName = "";
  let destroyed = false;

  const root = element(document, "section", "nx-verify");
  root.dataset.testid = "public-verifier";
  root.dataset.state = "empty";
  root.setAttribute("aria-labelledby", "nx-verify-title");

  // The §13 S8 frame: the symbol and the brand, centered, max 640 px.
  const brand = element(document, "p", "nx-verify__brand");
  brand.append(sealSymbol("sealed", document), element(document, "span", "nx-verify__brand-name", "NEXUS·ZT"));
  const title = element(document, "h1", "nx-verify__title", text("verify.title", "Check a record"));
  title.id = "nx-verify-title";
  const subtitle = element(
    document,
    "p",
    "nx-verify__subtitle",
    text("verify.subtitle", "No account needed: the bundle is checked against the gateway's public verifier."),
  );

  const dropZone = element(document, "div", "nx-verify__drop");
  dropZone.dataset.testid = "verify-drop";
  const dropTitle = element(document, "p", "nx-verify__drop-title", text("verify.drop", "Drop the bundle here"));
  const fileInput = document.createElement("input");
  fileInput.type = "file";
  fileInput.accept = accept;
  fileInput.setAttribute("aria-label", text("verify.choose", "Choose file"));
  fileInput.hidden = true;
  fileInput.id = "nx-verify-file";
  const chooseButton = element(document, "button", "nx-button", text("verify.choose", "Choose file"));
  chooseButton.type = "button";
  chooseButton.dataset.variant = "primary";
  chooseButton.addEventListener("click", () => fileInput.click());
  const chosen = element(document, "p", "nx-verify__file");
  chosen.hidden = true;
  dropZone.append(dropTitle, chooseButton, fileInput, chosen);

  const privacy = element(
    document,
    "p",
    "nx-verify__privacy",
    text("verify.privacy", "The bundle is sent to this gateway to verify it; it is not stored."),
  );

  const stateHost = element(document, "div", "nx-verify__state");
  const resultHost = element(document, "div", "nx-verify__result");
  const live = element(document, "p", "nx-verify__live nx-sr-only");
  live.setAttribute("aria-live", "polite");

  root.append(brand, title, subtitle, dropZone, privacy, stateHost, resultHost, live);

  // ------------------------------------------------------------- the file

  fileInput.addEventListener("change", () => {
    const file = fileInput.files?.[0];
    if (file) void load(file);
  });
  dropZone.addEventListener("dragover", (event) => {
    event.preventDefault?.();
    dropZone.dataset.over = "true";
  });
  dropZone.addEventListener("dragleave", () => {
    dropZone.dataset.over = "false";
  });
  dropZone.addEventListener("drop", (event) => {
    event.preventDefault?.();
    dropZone.dataset.over = "false";
    const file = event.dataTransfer?.files?.[0];
    if (file) void load(file);
  });

  /** Reads `file` as a bundle and verifies it; returns the state name. */
  async function load(file) {
    lastFileName = String(file?.name ?? "");
    chosen.hidden = false;
    chosen.textContent = lastFileName;
    if (maxSizeMb !== null && Number(file?.size) > maxSizeMb * 1024 * 1024) {
      lastBundle = null;
      return setState("error", {
        code: "FILE_TOO_LARGE",
        detail: `${text("verify.file_too_large", "The bundle is larger than the configured limit")} (${maxSizeMb} MB).`,
      });
    }
    let raw;
    try {
      raw = await readFile(file);
    } catch {
      lastBundle = null;
      return setState("error", {
        code: "FILE_UNREADABLE",
        detail: text("verify.file_unreadable", "The file could not be read."),
      });
    }
    let bundle;
    try {
      bundle = JSON.parse(raw);
    } catch {
      lastBundle = null;
      return setState("error", {
        code: "INVALID_JSON",
        detail: text("verify.invalid_json", "The file is not a JSON evidence bundle."),
      });
    }
    return verify(bundle);
  }

  /** Posts one parsed bundle to the verifier; returns the state name. */
  async function verify(bundle) {
    lastBundle = bundle;
    setState("loading");
    let response = null;
    if (typeof api.verifyBundle === "function") {
      try {
        response = await api.verifyBundle(bundle);
      } catch {
        response = { ok: false, status: 0, json: null, text: "" };
      }
    } else {
      response = { ok: false, status: 0, json: null, text: "VERIFY_API_MISSING" };
    }
    if (destroyed) return state;
    const view = verifierView(response);
    if (view.state === "data") {
      lastVerdict = view.verdict;
      setState("data", { verdict: view.verdict });
    } else {
      setState(view.state, view);
    }
    return state;
  }

  // ------------------------------------------------------------- the states

  /**
   * Paints one of the five states of §11.11 (plus `data`). The drop zone is
   * the empty state itself; the others answer in the state host.
   */
  function setState(next, payload = {}) {
    state = next;
    root.dataset.state = next;
    stateHost.replaceChildren();
    if (next !== "data") resultHost.replaceChildren();
    if (next === "empty") {
      live.textContent = "";
      return next;
    }
    if (next === "loading") {
      live.textContent = text("verify.loading", "Checking the bundle...");
      const block = element(document, "div", "nx-state");
      block.dataset.state = "loading";
      block.setAttribute("role", "status");
      block.append(element(document, "p", "nx-state__title", text("verify.loading", "Checking the bundle...")));
      const list = element(document, "ol", "nx-verify__checks nx-verify__checks--pending");
      for (const id of CHECK_ORDER) {
        const item = element(document, "li", "nx-verify__check");
        item.dataset.check = id;
        item.dataset.status = "pending";
        item.append(element(document, "span", "nx-verify__check-label", checkLabel(id)));
        item.append(element(document, "span", "nx-badge", text("verify.status.pending", "Checking")));
        list.append(item);
      }
      block.append(list);
      stateHost.append(block);
      return next;
    }
    if (next === "data") {
      renderVerdict(payload.verdict);
      live.textContent = payload.verdict?.valid
        ? text("verify.done_valid", "Bundle checked: every check passed, the issuer is not confirmed.")
        : text("verify.done_invalid", "Bundle checked: at least one check failed.");
      return next;
    }
    const block = element(document, "div", "nx-state");
    block.dataset.state = next === "forbidden" ? "forbidden" : next;
    block.setAttribute("role", "status");
    const actions = element(document, "div", "nx-state__actions");
    if (next === "offline") {
      live.textContent = text("verify.offline", "Offline");
      block.append(element(document, "p", "nx-state__title", text("verify.offline", "Offline")));
      block.append(
        element(
          document,
          "p",
          "nx-state__body",
          text("verify.offline_body", "The verifier needs the gateway: check the connection and retry. Nothing is cached here as a verdict."),
        ),
      );
      if (lastBundle) actions.append(retryButton());
    } else if (next === "forbidden") {
      live.textContent = text("verify.limited", "Too many attempts");
      block.append(element(document, "p", "nx-state__title", text("verify.limited", "Too many attempts from this address")));
      const wait = payload.retryAfter
        ? ` ${text("verify.retry_after", "Retry after")} ${payload.retryAfter}s.`
        : "";
      block.append(
        element(
          document,
          "p",
          "nx-state__body",
          `${text("verify.limited_body", "The verifier is rate limited like sign-in. Wait for the window to end and retry.")}${wait}`,
        ),
      );
    } else {
      live.textContent = text("verify.error", "The bundle could not be checked");
      block.append(element(document, "p", "nx-state__title", text("verify.error", "The bundle could not be checked")));
      block.append(
        element(
          document,
          "p",
          "nx-state__body",
          payload.detail || text("error.generic", "Not completed. Retry or copy the code"),
        ),
      );
      if (payload.code) {
        const code = element(document, "code", "nx-verify__code", payload.code);
        block.append(code);
      }
      if (lastBundle) actions.append(retryButton());
    }
    if (actions.childNodes.length) block.append(actions);
    stateHost.append(block);
    return next;
  }

  function retryButton() {
    const retry = element(document, "button", "nx-button", text("verify.retry", "Retry"));
    retry.type = "button";
    retry.dataset.variant = "secondary";
    retry.addEventListener("click", () => {
      if (lastBundle) void verify(lastBundle);
    });
    return retry;
  }

  function checkLabel(id) {
    const [key, fallback] = CHECK_TEXT[id] ?? ["verify.check.other", id];
    return text(key, fallback);
  }

  /** The verdict: Seal `lg`, the checks one by one, the proof limits. */
  function renderVerdict(verdict) {
    resultHost.replaceChildren();
    // The embedded key proves consistency, not who issued the receipt: a
    // passing bundle is `unknown_issuer`, never the green `verified`.
    const sealState = verdict.valid ? "unknown_issuer" : "invalid";
    const sealText = text(`state.${sealState}`, SEAL_TEXT[sealState]);
    const passed = verdict.checks.filter((check) => check.status === "ok").length;
    const seal = createSeal(
      {
        state: sealState,
        verdict: sealText,
        meta: `${passed}/${verdict.checks.length} ${text("verify.checks_passed", "checks passed")}`,
        size: "lg",
      },
      document,
    );

    const list = element(document, "ol", "nx-verify__checks");
    for (const check of verdict.checks) {
      const status = String(check.status ?? "not_checked");
      const item = element(document, "li", "nx-verify__check");
      item.dataset.check = String(check.id ?? "");
      item.dataset.status = status;
      item.append(element(document, "span", "nx-verify__check-label", checkLabel(String(check.id ?? ""))));
      const [key, fallback] = STATUS_TEXT[status] ?? STATUS_TEXT.not_checked;
      const badge = element(document, "span", "nx-badge", text(key, fallback));
      const tone = STATUS_TONE[status];
      if (tone) badge.dataset.tone = tone;
      item.append(badge);
      if (check.detail) item.append(element(document, "p", "nx-verify__check-detail", String(check.detail)));
      list.append(item);
    }

    const claims = element(document, "div", "nx-verify__claims");
    claims.append(
      claimList("proves", text("verify.proves", "What it proves"), verdict.proves),
      claimList("not-proves", text("verify.not_proves", "What it does not prove"), verdict.doesNotProve),
    );

    resultHost.append(seal, list);
    if (showDetails) resultHost.append(claims);
  }

  function claimList(kind, heading, items) {
    const block = element(document, "section", "nx-verify__claim");
    block.dataset.claim = kind;
    block.append(element(document, "h2", "nx-verify__claim-title", heading));
    const list = element(document, "ul");
    for (const item of Array.isArray(items) ? items : []) list.append(element(document, "li", null, String(item)));
    block.append(list);
    return block;
  }

  return {
    element: root,
    load,
    verify,
    state: () => state,
    verdict: () => lastVerdict,
    file: () => lastFileName,
    destroy() {
      destroyed = true;
      root.remove();
    },
  };
}
