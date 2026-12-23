// The bundle upload widget (capability bundle.verify): the public verifier of
// S8 (DESIGN.md §13) as a home widget - a drop zone, the privacy note and the
// verdict under the Seal `lg`, with the checks one by one and the detail
// collapsible (DESIGN.md §12).
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only.
//
// The screen it wraps is ui/layout/verify.js: the widget passes the manifest's
// config (accept, maxSizeMb, showDetails) through and owns nothing else. The
// bundle is sent to this gateway's POST /v1/verify through ctx.api.verifyBundle
// and is not stored; the widget never claims a green state the verifier did not
// return (an embedded key proves consistency, not the issuer).

import { createPublicVerifier } from "../../layout/verify.js";

export function mount(container, ctx = {}) {
  const config = ctx.config ?? {};
  const verifier = createPublicVerifier({
    document: container.ownerDocument,
    vocab: ctx.vocab,
    api: ctx.api ?? {},
    accept: config.accept,
    maxSizeMb: config.maxSizeMb,
    showDetails: config.showDetails,
  });
  container.append(verifier.element);

  return {
    elements: { root: verifier.element },
    load: (file) => verifier.load(file),
    verify: (bundle) => verifier.verify(bundle),
    state: () => verifier.state(),
    verdict: () => verifier.verdict(),
    file: () => verifier.file(),
    destroy() {
      verifier.destroy();
      container.replaceChildren();
    },
  };
}
