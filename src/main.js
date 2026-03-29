const { listen } = window.__TAURI__.event;

const statusMessage = document.getElementById("status-message");

function setStatus(msg) {
  if (statusMessage) statusMessage.textContent = msg;
}

window.addEventListener("DOMContentLoaded", async () => {
  await listen("menu-new", () => {
    setStatus("Novo arquivo...");
  });

  await listen("menu-open", () => {
    setStatus("Abrir arquivo...");
  });

  await listen("menu-save", () => {
    setStatus("Salvar arquivo...");
  });
});
