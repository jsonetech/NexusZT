// The Chain (DESIGN.md §10.4): the history's spine. A 2px vertical line joins
// the genuinely consecutive records of one log, one node per record. A gap, a
// correction or a cut is drawn (discontinuous node, branch, broken line) AND
// written, so the discontinuity is never colour- or shape-only. With a filter
// active the visible records are no longer adjacent, so the chain degrades to
// loose dots.
//
// Pure render: `renderChain(records, options)` builds a DocumentFragment with
// createElement/createElementNS and textContent only (no HTML strings), so the
// same input always gives the same DOM and nothing can become markup.
//
// Record shape (all fields optional except an identifier):
//   { id, seq, hash, prevHash, logId, corrects, label }
//   - hash/prevHash chain one record to the one before it;
//   - logId separates logs (a record from another log is a cut);
//   - seq is the record number (a jump is a gap);
//   - corrects names a record this one amends (a correction branches off).
//
// Options:
//   current   id of the current record (aria-current="true")
//   filtered  true when a filter hides the adjacency (loose dots)
//   document  the Document to build in (defaults to globalThis.document)
//   vocab(key, fallback)  text resolution for the written notes
//   label     accessible name of the list

/** How one record links to the record before it. */
export const LINK = Object.freeze({
  consecutive: "consecutive",
  gap: "gap",
  correction: "correction",
  cut: "cut",
});

/**
 * The link between `previous` and `record`, both from the same view:
 * - `cut`: another log, or (with adjacent sequence numbers) a prevHash that
 *   does not match the previous hash;
 * - `gap`: the sequence numbers are not adjacent - records are missing, which
 *   also explains a prevHash mismatch;
 * - `correction`: the record corrects an earlier one;
 * - `consecutive`: the hash chain is unbroken and the sequence is adjacent.
 */
export function linkKind(previous, record) {
  if (!previous) return LINK.consecutive;
  if ((record.logId ?? "") !== (previous.logId ?? "")) return LINK.cut;
  const [seq, prevSeq] = [Number(record.seq), Number(previous.seq)];
  if (Number.isFinite(seq) && Number.isFinite(prevSeq) && seq !== prevSeq + 1) return LINK.gap;
  if (record.prevHash && previous.hash && record.prevHash !== previous.hash) return LINK.cut;
  if (record.corrects !== undefined && record.corrects !== null) return LINK.correction;
  return LINK.consecutive;
}

function recordLabel(record, index) {
  if (record.label) return String(record.label);
  if (record.id !== undefined && record.id !== null) return String(record.id);
  if (Number.isFinite(Number(record.seq))) return `#${record.seq}`;
  return `#${index + 1}`;
}

function noteText(link, previous, record, vocab) {
  if (link === LINK.gap) {
    const missing = Number(record.seq) - Number(previous?.seq) - 1;
    const label = vocab("chain.gap", "Gap");
    return Number.isFinite(missing) && missing > 0 ? `${label}: ${missing}` : label;
  }
  if (link === LINK.correction) {
    const label = vocab("chain.correction", "Correction");
    return record.corrects !== undefined ? `${label}: ${record.corrects}` : label;
  }
  if (link === LINK.cut) return vocab("chain.cut", "Chain cut");
  return "";
}

/**
 * The chain of `records` as a DocumentFragment holding one ordered list. With
 * `options.filtered` the list is marked `data-filtered` and no link is drawn:
 * the dots are loose because the records are not known to be adjacent.
 */
export function renderChain(records = [], options = {}) {
  const doc = options.document ?? globalThis.document;
  const vocab = options.vocab ?? ((key, fallback) => fallback ?? key);
  const list = doc.createElement("ol");
  list.className = "nx-chain";
  if (options.label) list.setAttribute("aria-label", options.label);
  if (options.filtered) list.dataset.filtered = "";

  let previous = null;
  records.forEach((record, index) => {
    const link = options.filtered ? LINK.consecutive : linkKind(previous, record);
    const item = doc.createElement("li");
    if (link !== LINK.consecutive) item.dataset.link = link;
    if (options.current !== undefined && record.id !== undefined && record.id === options.current) {
      item.setAttribute("aria-current", "true");
    }
    const head = doc.createElement("span");
    head.className = "nx-chain__record";
    head.textContent = recordLabel(record, index);
    item.append(head);
    if (link !== LINK.consecutive) {
      const note = doc.createElement("span");
      note.className = "nx-chain__note";
      note.textContent = noteText(link, previous, record, vocab);
      item.append(note);
    }
    list.append(item);
    previous = record;
  });

  const fragment = doc.createDocumentFragment();
  fragment.append(list);
  return fragment;
}
