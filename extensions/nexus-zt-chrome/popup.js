function send(msg) {
  return new Promise((resolve) => {
    chrome.runtime.sendMessage(msg, (resp) => resolve(resp || { ok: false, error: "No response" }));
  });
}

async function refreshStatus() {
  const res = await send({ type: "getStatus" });
  if (!res.ok) {
    document.getElementById("healthVal").textContent = "Offline";
    return;
  }
  const { health, ready, arbiter, errors } = res.data;
  const hTxt = health.ok ? "OK" : `HTTP ${health.status}`;
  const rTxt = ready.ok && ready.json ? (ready.json.ready ? "Ready" : "Degraded") : `HTTP ${ready.status}`;
  document.getElementById("healthVal").textContent = `${hTxt} / ${rTxt}`;

  if (arbiter.ok && arbiter.json) {
    const a = arbiter.json;
    document.getElementById("cacheVal").textContent = `${a.cache_size} / ${(a.cache_hit_ratio * 100).toFixed(1)}%`;
    document.getElementById("netVal").textContent = `${a.network_healthy ? "OK" : "Down"} / ${a.auth_store_ready ? "Auth OK" : "No Auth"}`;
  } else {
    document.getElementById("cacheVal").textContent = `HTTP ${arbiter.status}`;
    document.getElementById("netVal").textContent = "Auth required";
  }

  if (errors.ok && errors.json) {
    document.getElementById("errVal").textContent = `${errors.json.count} (${errors.json.rate_per_second.toFixed(2)}/s)`;
  } else {
    document.getElementById("errVal").textContent = `HTTP ${errors.status}`;
  }
}

document.addEventListener("DOMContentLoaded", async () => {
  const cfg = await send({ type: "getConfig" });
  if (cfg.ok) {
    document.getElementById("gwUrl").value = cfg.data.gatewayUrl;
    document.getElementById("gwToken").value = cfg.data.bearerToken;
  }
  await refreshStatus();

  document.getElementById("openSidePanelBtn").addEventListener("click", async () => {
    const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
    if (tab?.windowId && chrome.sidePanel?.open) {
      await chrome.sidePanel.open({ windowId: tab.windowId });
      window.close();
    }
  });

  document.getElementById("openWebUiBtn").addEventListener("click", async () => {
    const base = document.getElementById("gwUrl").value.trim().replace(/\/+$/, "") || "http://127.0.0.1:3002";
    await chrome.tabs.create({ url: `${base}/ui/` });
  });

  document.getElementById("saveBtn").addEventListener("click", async () => {
    await send({
      type: "saveConfig",
      gatewayUrl: document.getElementById("gwUrl").value.trim(),
      bearerToken: document.getElementById("gwToken").value.trim(),
    });
    await refreshStatus();
  });

  document.getElementById("refreshBtn").addEventListener("click", refreshStatus);

  document.getElementById("captureBtn").addEventListener("click", async () => {
    const userId = document.getElementById("userId").value.trim();
    const res = await send({ type: "captureSession", userId });
    document.getElementById("captureOut").textContent = JSON.stringify(res, null, 2);
  });

  document.getElementById("previewGwBtn").addEventListener("click", async () => {
    const input = document.getElementById("previewIn").value;
    const res = await send({ type: "previewGateway", input });
    document.getElementById("previewOut").textContent = JSON.stringify(res, null, 2);
    await refreshStatus();
  });

  document.getElementById("previewWasmBtn").addEventListener("click", async () => {
    const input = document.getElementById("previewIn").value;
    const res = await send({ type: "previewWasm", input });
    document.getElementById("previewOut").textContent = JSON.stringify(res, null, 2);
  });
});
