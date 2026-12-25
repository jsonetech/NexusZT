// S8 Verificador público (DESIGN.md §13, §24): the account-free verification
// screen. A holder of an evidence bundle drops or chooses the JSON file, and
// the bundle is verified IN THE BROWSER by the committed WebAssembly module
// built from `crates/nexus-verify-wasm` (the same checks and Verdict JSON as the
// Rust library and CLI). No byte of the bundle is ever POSTed to the gateway:
// the only network request S8 may make is the static GET of the WASM module.
//
// §24: the empty state is the drop zone, the loading state is the checks one
// by one, the error state names the concrete reason. If the module cannot be
// loaded or WebAssembly is unavailable, S8 fails closed with a written message:
// it never falls back to POST /v1/verify.
//
// Pure view: createElement and textContent only, the five states of §11.11.

import { SEAL_TEXT, createSeal, sealSymbol } from "../design/seal.js";
import { element } from "../widgets/history.table/view.js";

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/** Static asset path of the zero-import verifier WASM module. */
export const VERIFY_WASM_URL = "/ui/wasm/nexus_verify_wasm.wasm";

/** The C-ABI exports `ui/layout/verify.js` relies on. */
export const REQUIRED_WASM_EXPORTS = Object.freeze([
  "memory",
  "wasm_alloc",
  "wasm_dealloc",
  "wasm_verify_bundle_json",
  "wasm_verify_with_policy_note_json",
  "wasm_result_ptr",
  "wasm_result_len",
]);

/** The check ids of the legacy gateway verdict (S11 keeps its own skeleton). */
export const CHECK_ORDER = Object.freeze([
  "receipt_signature",
  "chain_prev_hash",
  "merkle_inclusion",
  "checkpoint_root",
  "tsa_token",
]);

/** The seven check ids of the local WASM verdict, in their fixed order. */
export const LOCAL_CHECK_ORDER = Object.freeze([
  ...CHECK_ORDER,
  "key_directory",
  "payload_redaction",
]);

/** Human label and fallback of each check. */
const CHECK_TEXT = Object.freeze({
  receipt_signature: ["verify.check.signature", "Receipt signature"],
  chain_prev_hash: ["verify.check.chain", "Chain link"],
  merkle_inclusion: ["verify.check.inclusion", "Included in the tree"],
  checkpoint_root: ["verify.check.root", "Checkpoint root"],
  tsa_token: ["verify.check.tsa", "Timestamp (TSA)"],
  key_directory: ["verify.check.key_directory", "Key directory"],
  payload_redaction: ["verify.check.redaction", "Selective redaction"],
  pq_signature: ["verify.check.pq_signature", "Post-quantum signature (ML-DSA)"],
  witness_quorum: ["verify.check.witness_quorum", "Witness quorum (D2)"],
});

/** Written form of each check status (never colour alone, §15). */
const STATUS_TEXT = Object.freeze({
  ok: ["verify.status.ok", "Passed"],
  failed: ["verify.status.failed", "Failed"],
  not_checked: ["verify.status.not_checked", "Not checked"],
  not_present: ["verify.status.not_present", "Not in the bundle"],
  redacted: ["verify.status.redacted", "Redacted by producer"],
});

const STATUS_TONE = Object.freeze({
  ok: "ok",
  failed: "danger",
  not_checked: "warn",
  not_present: "neutral",
  redacted: "warn",
});

/** A typed failure of the local verifier, carrying one of the five states. */
export class LocalVerifierError extends Error {
  constructor(code, detail, state = "error") {
    super(detail);
    this.name = "LocalVerifierError";
    this.code = code;
    this.detail = detail;
    this.state = state;
  }
}

/**
 * Loads and instantiates the verifier WASM module with an empty import object.
 * No wasm-bindgen CLI or generated JS glue is needed at runtime.
 *
 * `bytes` may be injected for tests; otherwise the static asset is fetched by
 * GET (never the bundle). Any failure throws `LocalVerifierError`.
 */
export async function loadVerifyWasm(bytes = null) {
  if (typeof WebAssembly === "undefined") {
    throw new LocalVerifierError(
      "WASM_UNAVAILABLE",
      "WebAssembly is not available in this browser, so the bundle cannot be verified locally. Nothing was sent to the gateway.",
      "forbidden",
    );
  }
  let moduleBytes = bytes;
  if (!moduleBytes) {
    let response;
    try {
      response = await fetch(VERIFY_WASM_URL);
    } catch {
      throw new LocalVerifierError(
        "WASM_OFFLINE",
        "The local verifier module could not be loaded: check the connection and retry. No bundle was sent to the gateway.",
        "offline",
      );
    }
    if (!response.ok) {
      throw new LocalVerifierError(
        "WASM_FETCH_FAILED",
        `The local verifier module could not be loaded (HTTP ${response.status}). No bundle was sent to the gateway.`,
        "error",
      );
    }
    moduleBytes = await response.arrayBuffer();
  }
  let exports;
  try {
    ({ instance: { exports } } = await WebAssembly.instantiate(moduleBytes, {}));
  } catch {
    throw new LocalVerifierError(
      "WASM_LOAD_FAILED",
      "The local verifier module could not be instantiated. No bundle was sent to the gateway.",
      "forbidden",
    );
  }
  for (const name of REQUIRED_WASM_EXPORTS) {
    const kind = name === "memory" ? "memory" : "function";
    if (exports[name] === undefined || (kind === "function" && typeof exports[name] !== "function")) {
      throw new LocalVerifierError(
        "WASM_ABI_MISSING",
        `The local verifier module is missing ${name}. No bundle was sent to the gateway.`,
        "forbidden",
      );
    }
  }
  return {
    /** Verifies one UTF-8 bundle JSON string; returns `null` for malformed bundles. */
    verifyJson(jsonText) {
      const encoded = new TextEncoder().encode(jsonText);
      const ptr = exports.wasm_alloc(encoded.length);
      try {
        new Uint8Array(exports.memory.buffer, ptr, encoded.length).set(encoded);
        const ok = exports.wasm_verify_bundle_json(ptr, encoded.length);
        if (ok !== 1) return null;
        const outPtr = exports.wasm_result_ptr();
        const outLen = exports.wasm_result_len();
        return new TextDecoder().decode(new Uint8Array(exports.memory.buffer, outPtr, outLen));
      } finally {
        exports.wasm_dealloc(ptr, encoded.length);
      }
    },

    /** Verifies a bundle against a policy JSON and a D2 checkpoint note. */
    verifyWithPolicyAndNote(bundleJson, policyJson, noteText) {
      const bundle = new TextEncoder().encode(bundleJson);
      const policy = new TextEncoder().encode(policyJson);
      const note = new TextEncoder().encode(noteText);
      const bundlePtr = exports.wasm_alloc(bundle.length);
      const policyPtr = exports.wasm_alloc(policy.length);
      const notePtr = exports.wasm_alloc(note.length);
      try {
        new Uint8Array(exports.memory.buffer, bundlePtr, bundle.length).set(bundle);
        new Uint8Array(exports.memory.buffer, policyPtr, policy.length).set(policy);
        new Uint8Array(exports.memory.buffer, notePtr, note.length).set(note);
        const ok = exports.wasm_verify_with_policy_note_json(
          bundlePtr,
          bundle.length,
          policyPtr,
          policy.length,
          notePtr,
          note.length,
        );
        if (ok !== 1) return null;
        const outPtr = exports.wasm_result_ptr();
        const outLen = exports.wasm_result_len();
        return new TextDecoder().decode(new Uint8Array(exports.memory.buffer, outPtr, outLen));
      } finally {
        exports.wasm_dealloc(bundlePtr, bundle.length);
        exports.wasm_dealloc(policyPtr, policy.length);
        exports.wasm_dealloc(notePtr, note.length);
      }
    },
  };
}

/**
 * Classifies one verification result into one of the states of §11.11.
 *
 * S8 passes a local result (`{ ok: true, json: verdict }` or
 * `{ ok: false, state, code, detail }`); S11 still imports this helper for its
 * HTTP response shape (`{ ok, status, text, json, headers }`).
 */
export function verifierView(response) {
  if (response && "status" in response) {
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
    if (!response.ok) {
      const detail = String(response.json?.detail ?? response.json?.error ?? response.text ?? "");
      return {
        state: "error",
        code: `HTTP ${response.status}`,
        detail,
        retryAfter: null,
        verdict: null,
      };
    }
  }
  if (response?.ok) {
    const verdict = response.json;
    if (!verdict || typeof verdict.valid !== "boolean" || !Array.isArray(verdict.checks)) {
      return {
        state: "error",
        code: "MALFORMED_VERDICT",
        detail: "the verifier answered without a verdict",
        retryAfter: null,
        verdict: null,
      };
    }
    return { state: "data", code: "", detail: "", retryAfter: null, verdict };
  }
  const state = response?.state === "forbidden" || response?.state === "offline" ? response.state : "error";
  return {
    state,
    code: response?.code ?? "WASM_UNAVAILABLE",
    detail: response?.detail ?? "",
    retryAfter: null,
    verdict: null,
  };
}

/**
 * Builds S8 into the element it returns. Options: `document`, `vocab`,
 * `wasmBytes` (inject the compiled module), `loadVerifier` (inject the loader),
 * `localVerify` (inject a verdict-JSON callback for tests), and `readFile`
 * (injectable for tests; defaults to the File text). There is no API option:
 * S8 never posts a bundle to the gateway, regardless of what the caller passes.
 *
 * Returns `{ element, load, verify, state, verdict, destroy }`: `load(file)`
 * reads and verifies a File, `verify(bundle)` verifies one already-parsed bundle.
 */
export function createPublicVerifier(options = {}) {
  const document = options.document ?? globalThis.document;
  const vocab = options.vocab ?? DEFAULT_VOCAB;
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
  let policyText = "";
  let noteText = "";
  let destroyed = false;
  let verifierPromise = null;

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
    text("verify.subtitle", "No account needed: the bundle is verified locally in your browser."),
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
    text("verify.privacy", "The bundle stays on your device: verification runs in a local WebAssembly module and nothing is sent to the gateway."),
  );

  // Optional trust inputs: the verifier's policy and the D2 checkpoint note.
  // When both are set, the bundle is verified with them (issuer and log keys
  // from the policy, witness cosignatures from the note) instead of relying on
  // the bundle-embedded keys alone.
  const optionalHost = element(document, "div", "nx-verify__optional");
  const policyRow = element(document, "label", "nx-verify__optional-label");
  policyRow.append(
    document.createTextNode(text("verify.policy_label", "Trust policy JSON (optional)")),
  );
  const policyInput = document.createElement("input");
  policyInput.type = "file";
  policyInput.accept = "application/json,.json";
  policyInput.dataset.testid = "verify-policy";
  policyRow.append(policyInput);
  optionalHost.append(policyRow);
  const noteRow = element(document, "label", "nx-verify__optional-label");
  noteRow.append(
    document.createTextNode(text("verify.note_label", "Checkpoint note (optional)")),
  );
  const noteInput = document.createElement("input");
  noteInput.type = "file";
  noteInput.accept = ".txt,.md,text/plain";
  noteInput.dataset.testid = "verify-note";
  noteRow.append(noteInput);
  optionalHost.append(noteRow);

  const stateHost = element(document, "div", "nx-verify__state");
  const resultHost = element(document, "div", "nx-verify__result");
  const live = element(document, "p", "nx-verify__live nx-sr-only");
  live.setAttribute("aria-live", "polite");

  root.append(brand, title, subtitle, dropZone, optionalHost, privacy, stateHost, resultHost, live);

  // ------------------------------------------------------------- the file

  fileInput.addEventListener("change", () => {
    const file = fileInput.files?.[0];
    if (file) void load(file);
  });

  /** Reads an optional file, surfacing read failures instead of silently dropping them. */
  async function readOptional(file, label) {
    if (!file) return { text: "", error: null };
    try {
      return { text: await readFile(file), error: null };
    } catch {
      return {
        text: "",
        error: `${label} ${text("verify.file_unreadable", "could not be read.")}`,
      };
    }
  }

  let optionalNotice = "";
  const optionalNoticeEl = element(document, "p", "nx-field__help");
  optionalNoticeEl.hidden = true;
  optionalNoticeEl.setAttribute("role", "status");
  optionalHost.append(optionalNoticeEl);

  function updateOptionalNotice(message) {
    optionalNotice = message || "";
    optionalNoticeEl.textContent = optionalNotice;
    optionalNoticeEl.hidden = !optionalNotice;
  }

  policyInput.addEventListener("change", async () => {
    const result = await readOptional(policyInput.files?.[0], text("verify.policy_label", "Trust policy JSON"));
    policyText = result.text;
    if (result.error) updateOptionalNotice(result.error);
    else if ((policyText !== "") !== (noteText !== "")) {
      updateOptionalNotice(text("verify.optional_pair_hint", "Attach both Trust policy JSON and Checkpoint note to enable policy and witness quorum verification."));
    } else updateOptionalNotice("");
    if (lastBundle) void verify(lastBundle);
  });
  noteInput.addEventListener("change", async () => {
    const result = await readOptional(noteInput.files?.[0], text("verify.note_label", "Checkpoint note"));
    noteText = result.text;
    if (result.error) updateOptionalNotice(result.error);
    else if ((policyText !== "") !== (noteText !== "")) {
      updateOptionalNotice(text("verify.optional_pair_hint", "Attach both Trust policy JSON and Checkpoint note to enable policy and witness quorum verification."));
    } else updateOptionalNotice("");
    if (lastBundle) void verify(lastBundle);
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

  /** Lazily instantiates the local WASM verifier once per screen. */
  function ensureVerifier() {
    if (!verifierPromise) {
      const loader = options.loadVerifier ?? (() => loadVerifyWasm(options.wasmBytes));
      verifierPromise = Promise.resolve().then(loader);
    }
    return verifierPromise;
  }

  /** Verifies one parsed bundle locally; returns the state name. */
  async function verify(bundle) {
    lastBundle = bundle;
    setState("loading");
    let response;
    try {
      const jsonText = JSON.stringify(bundle);
      const withEvidence = policyText !== "" && noteText !== "";
      let verdictJson;
      if (typeof options.localVerify === "function") {
        verdictJson = await options.localVerify(jsonText);
      } else {
        const verifier = await ensureVerifier();
        verdictJson = withEvidence
          ? verifier.verifyWithPolicyAndNote(jsonText, policyText, noteText)
          : verifier.verifyJson(jsonText);
      }
      if (!verdictJson) {
        response = {
          ok: false,
          code: withEvidence ? "MALFORMED_EVIDENCE" : "MALFORMED_BUNDLE",
          detail: withEvidence
            ? text(
                "verify.malformed_evidence",
                "The bundle, the trust policy or the checkpoint note is not valid JSON or a valid D2 note.",
              )
            : text("verify.malformed_bundle", "The file is not a JSON evidence bundle of the expected shape."),
          state: "error",
        };
      } else {
        let verdict;
        try {
          verdict = JSON.parse(verdictJson);
        } catch {
          response = { ok: false, code: "MALFORMED_VERDICT", detail: "the local verifier answered without a verdict", state: "error" };
        }
        if (verdict) response = { ok: true, json: verdict };
      }
    } catch (error) {
      response = {
        ok: false,
        code: error?.code ?? "WASM_UNAVAILABLE",
        detail:
          error?.detail ||
          text("verify.wasm_unavailable", "Local verification is unavailable. No bundle was sent to the gateway."),
        state: error?.state ?? "error",
      };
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
      for (const id of LOCAL_CHECK_ORDER) {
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
        ? text("verify.done_valid", "Bundle checked locally: every check passed, the issuer is not confirmed.")
        : text("verify.done_invalid", "Bundle checked locally: at least one check failed.");
      return next;
    }
    const block = element(document, "div", "nx-state");
    block.dataset.state = next === "forbidden" ? "forbidden" : next;
    block.setAttribute("role", "status");
    const actions = element(document, "div", "nx-state__actions");
    if (next === "offline") {
      live.textContent = text("verify.wasm_offline", "Local verifier could not be loaded");
      block.append(element(document, "p", "nx-state__title", text("verify.wasm_offline", "Local verifier could not be loaded")));
      block.append(
        element(
          document,
          "p",
          "nx-state__body",
          text("verify.wasm_offline_body", "The verifier module could not be fetched: check the connection and retry. No bundle was sent to the gateway; nothing is cached here as a verdict."),
        ),
      );
      if (lastBundle) actions.append(retryButton());
    } else if (next === "forbidden") {
      live.textContent = text("verify.wasm_blocked", "Local verification is blocked");
      block.append(element(document, "p", "nx-state__title", text("verify.wasm_blocked", "Local verification is blocked")));
      block.append(
        element(
          document,
          "p",
          "nx-state__body",
          text("verify.wasm_blocked_body", "WebAssembly is unavailable or blocked by this browser's policy. No bundle was sent to the gateway."),
        ),
      );
      if (lastBundle) actions.append(retryButton());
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
    // When a trust policy verified the issuer key, report `verified`; otherwise
    // an embedded key only proves consistency (`unknown_issuer`).
    const issuerTrusted = verdict.level === "issuer_trusted" || verdict.issuerTrusted === true;
    const sealState = !verdict.valid ? "invalid" : issuerTrusted ? "verified" : "unknown_issuer";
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
