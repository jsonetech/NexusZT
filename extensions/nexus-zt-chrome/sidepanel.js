function send(msg) {
  return new Promise((resolve) => {
    chrome.runtime.sendMessage(msg, (resp) => resolve(resp || { ok: false, error: "No response" }));
  });
}

function switchPane(name) {
  document.querySelectorAll(".tab-btn").forEach((b) => b.classList.toggle("active", b.dataset.pane === name));
  document.querySelectorAll(".pane").forEach((p) => p.classList.toggle("active", p.id === `pane-${name}`));
}

async function refreshOverview() {
  const res = await send({ type: "getOverview" });
  document.getElementById("spOverviewOut").textContent = JSON.stringify(res, null, 2);
}

async function checkPendingSelection() {
  const { pendingSelection } = await chrome.storage.local.get("pendingSelection");
  if (!pendingSelection) return;
  await chrome.storage.local.remove("pendingSelection");
  await chrome.action.setBadgeText({ text: "" });
  if (pendingSelection.action === "toon") {
    switchPane("toon");
    document.getElementById("spToonIn").value = pendingSelection.text;
    const res = await send({ type: "previewWasm", input: pendingSelection.text });
    document.getElementById("spToonOut").textContent = JSON.stringify(res, null, 2);
  } else {
    switchPane("chat");
    document.getElementById("spChatPrompt").value = pendingSelection.text;
  }
}

document.addEventListener("DOMContentLoaded", async () => {
  document.querySelectorAll(".tab-btn").forEach((btn) => {
    btn.addEventListener("click", () => switchPane(btn.dataset.pane));
  });

  document.getElementById("spRefreshBtn").addEventListener("click", refreshOverview);
  document.getElementById("spToggleArbiterBtn").addEventListener("click", async () => {
    const res = await send({ type: "toggleArbiter" });
    document.getElementById("spOverviewOut").textContent = JSON.stringify(res, null, 2);
  });

  document.getElementById("spChatSendBtn").addEventListener("click", async () => {
    const userId = document.getElementById("spChatUser").value.trim();
    const prompt = document.getElementById("spChatPrompt").value;
    const res = await send({ type: "chatCompletion", userId, prompt, useArbiter: true, preprocessStructured: true });
    document.getElementById("spChatOut").textContent = JSON.stringify(res, null, 2);
  });

  document.getElementById("spChatLocalBtn").addEventListener("click", async () => {
    const prompt = document.getElementById("spChatPrompt").value;
    const out = document.getElementById("spChatOut");
    if (!("LanguageModel" in self)) {
      out.textContent = "Chrome LanguageModel API is not available in this browser.";
      return;
    }
    let session = null;
    try {
      const avail = await self.LanguageModel.availability();
      if (avail === "unavailable") {
        out.textContent = "LanguageModel is unavailable on this device.";
        return;
      }
      out.textContent = "";
      out.setAttribute("aria-busy", "true");
      session = await self.LanguageModel.create();
      for await (const chunk of session.promptStreaming(prompt)) {
        out.append(chunk);
      }
    } catch (err) {
      out.textContent = err instanceof Error ? err.message : String(err);
    } finally {
      out.setAttribute("aria-busy", "false");
      session?.destroy();
    }
  });

  document.getElementById("spToonWasmBtn").addEventListener("click", async () => {
    const input = document.getElementById("spToonIn").value;
    const res = await send({ type: "previewWasm", input });
    document.getElementById("spToonOut").textContent = JSON.stringify(res, null, 2);
  });

  document.getElementById("spToonGwBtn").addEventListener("click", async () => {
    const input = document.getElementById("spToonIn").value;
    const res = await send({ type: "previewGateway", input });
    document.getElementById("spToonOut").textContent = JSON.stringify(res, null, 2);
  });

  document.getElementById("spCapBtn").addEventListener("click", async () => {
    const userId = document.getElementById("spCapUser").value.trim();
    const accountId = document.getElementById("spCapAccount").value.trim();
    const res = await send({ type: "captureSession", userId, accountId });
    document.getElementById("spCapOut").textContent = JSON.stringify(res, null, 2);
  });

  await refreshOverview();
  await checkPendingSelection();
});
