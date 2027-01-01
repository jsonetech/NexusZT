// Thin vanilla-JS Conversation view switcher (Chat vs Trajectory) mirroring
// `nexus-harness-core::conversation`. Strictly textContent-only (zero innerHTML).

function makeEl(doc, tag, className, text) {
  const el = doc.createElement(tag);
  if (className) el.className = className;
  if (typeof text === "string") el.textContent = text;
  return el;
}

/**
 * Render either the `chat` view (messages + tool calls) or the `trajectory` view
 * (all durable events including timings, attempts, and SHA-256 chain digests).
 */
export function renderConversationTarget(container, snapshot, target = "chat") {
  const doc = container.ownerDocument;
  container.replaceChildren();
  const snap = snapshot || {};

  if (target === "trajectory") {
    const items = Array.isArray(snap.trajectory) ? snap.trajectory : [];
    if (items.length === 0) {
      container.appendChild(makeEl(doc, "p", "mono artex-state artex-empty", "No trajectory events recorded."));
      return;
    }
    const table = makeEl(doc, "table", "artex-tasks-table");
    const thead = makeEl(doc, "thead");
    const hr = makeEl(doc, "tr");
    for (const h of ["Seq", "Turn/Step", "Kind", "Correlation", "Digest"]) {
      hr.appendChild(makeEl(doc, "th", "", h));
    }
    thead.appendChild(hr);
    table.appendChild(thead);
    const tbody = makeEl(doc, "tbody");
    for (const e of items) {
      const tr = makeEl(doc, "tr");
      tr.appendChild(makeEl(doc, "td", "mono", String(e.seq ?? "")));
      tr.appendChild(makeEl(doc, "td", "mono", `${e.turn ?? 0}/${e.step ?? 0}`));
      tr.appendChild(makeEl(doc, "td", "artex-badge", String(e.kind ?? "")));
      tr.appendChild(makeEl(doc, "td", "mono", String(e.correlation_id ?? "")));
      tr.appendChild(makeEl(doc, "td", "mono", String(e.digest ?? "").slice(0, 12)));
      tbody.appendChild(tr);
    }
    table.appendChild(tbody);
    container.appendChild(table);
    return;
  }

  const nodes = Array.isArray(snap.chat_nodes) ? snap.chat_nodes : [];
  if (nodes.length === 0) {
    container.appendChild(makeEl(doc, "p", "mono artex-state artex-empty", "No chat nodes assembled."));
    return;
  }
  for (const n of nodes) {
    const card = makeEl(doc, "article", `agent-chat-card agent-chat-role-${n.role || "system"}`);
    const head = makeEl(doc, "div", "agent-chat-card-head");
    head.appendChild(makeEl(doc, "span", "artex-badge", String(n.role ?? "system")));
    head.appendChild(makeEl(doc, "span", "mono", ` t${n.turn ?? 0}s${n.step ?? 0} ${String(n.digest ?? "").slice(0, 10)}`));
    card.appendChild(head);
    card.appendChild(makeEl(doc, "pre", "agent-chat-card-body", String(n.text ?? "")));
    container.appendChild(card);
  }
}
