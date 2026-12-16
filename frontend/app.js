// Frontend of TestingIA: pure presentation. All business logic lives in the
// server's Greeting and World modules; this script only calls the module APIs
// and renders the results.

const greetingSelect = document.getElementById("greeting-select");
const worldSelect = document.getElementById("world-select");
const messageElement = document.getElementById("message");
const errorElement = document.getElementById("error");
const addGreetingForm = document.getElementById("add-greeting-form");
const addWorldForm = document.getElementById("add-world-form");

let greetings = [];
let worlds = [];
let selectedGreetingId = null;
let selectedWorldId = null;

function showError(text) {
  errorElement.textContent = text;
  errorElement.hidden = false;
}

function hideError() {
  errorElement.hidden = true;
}

async function fetchJson(url, options) {
  const response = await fetch(url, options);
  if (!response.ok) {
    const detail = await response.text();
    throw new Error(`${response.status}: ${detail}`);
  }
  return response.json();
}

function fillSelect(select, items, getLabel, selectedId, onPick) {
  select.innerHTML = "";
  for (const item of items) {
    const option = document.createElement("option");
    option.value = String(item.id);
    option.textContent = getLabel(item);
    select.appendChild(option);
  }
  if (selectedId !== null) {
    select.value = String(selectedId);
  }
  select.onchange = () => onPick(Number(select.value));
}

function renderMessage() {
  const greeting = greetings.find((g) => g.id === selectedGreetingId);
  const world = worlds.find((w) => w.id === selectedWorldId);
  if (!greeting || !world) {
    messageElement.textContent = "—";
    return;
  }
  messageElement.textContent = `${greeting.text}, ${world.name}!`;
}

async function loadGreetings() {
  greetings = await fetchJson("/api/greetings");
  if (!greetings.some((g) => g.id === selectedGreetingId)) {
    selectedGreetingId = greetings.length > 0 ? greetings[0].id : null;
  }
  fillSelect(
    greetingSelect,
    greetings,
    (greeting) => greeting.text,
    selectedGreetingId,
    (id) => {
      selectedGreetingId = id;
      renderMessage();
    }
  );
  renderMessage();
}

async function loadWorlds() {
  worlds = await fetchJson("/api/worlds");
  if (!worlds.some((w) => w.id === selectedWorldId)) {
    selectedWorldId = worlds.length > 0 ? worlds[0].id : null;
  }
  fillSelect(
    worldSelect,
    worlds,
    (world) => world.name,
    selectedWorldId,
    (id) => {
      selectedWorldId = id;
      renderMessage();
    }
  );
  renderMessage();
}

addGreetingForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  hideError();
  const input = document.getElementById("new-greeting");
  try {
    await fetchJson("/api/greetings", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ text: input.value }),
    });
    input.value = "";
    await loadGreetings();
  } catch (error) {
    showError(`Could not add greeting — ${error.message}`);
  }
});

addWorldForm.addEventListener("submit", async (event) => {
  event.preventDefault();
  hideError();
  const input = document.getElementById("new-world");
  try {
    await fetchJson("/api/worlds", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ name: input.value }),
    });
    input.value = "";
    await loadWorlds();
  } catch (error) {
    showError(`Could not add world — ${error.message}`);
  }
});

(async function init() {
  try {
    await Promise.all([loadGreetings(), loadWorlds()]);
  } catch (error) {
    showError(`Could not reach the server — ${error.message}`);
  }
})();
