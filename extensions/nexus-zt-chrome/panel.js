function send(msg) {
  return new Promise((resolve) => {
    chrome.runtime.sendMessage(msg, (resp) => resolve(resp || { ok: false, error: "No response" }));
  });
}

async function refreshAll() {
  const [statusRes, metricsRes] = await Promise.all([
    send({ type: "getStatus" }),
    send({ type: "getMetrics" }),
  ]);

  if (statusRes.ok) {
    const { health, ready, arbiter, errors } = statusRes.data;
    document.getElementById("statusPre").textContent = JSON.stringify(
      { health: health.json || health.status, ready: ready.json || ready.status, arbiter: arbiter.json || arbiter.status },
      null,
      2
    );
    document.getElementById("errorsPre").textContent = JSON.stringify(errors.json || errors, null, 2);
  } else {
    document.getElementById("statusPre").textContent = statusRes.error;
  }

  if (metricsRes.ok) {
    document.getElementById("metricsPre").textContent = metricsRes.data.text || `HTTP ${metricsRes.data.status}`;
  } else {
    document.getElementById("metricsPre").textContent = metricsRes.error;
  }
}

document.addEventListener("DOMContentLoaded", () => {
  document.getElementById("reloadBtn").addEventListener("click", refreshAll);
  refreshAll();
});
