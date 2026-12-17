/**
 * World module panel.
 *
 * Owns everything the UI needs about worlds: loading the list from the
 * module's API, rendering the choices, adding a new world, and reporting
 * the current choice upward through the `onWorldChosen` callback.
 * It never touches the other module.
 */

export function mountWorldPanel(container, onWorldChosen) {
  container.innerHTML = `
    <h2>World</h2>
    <ul class="choices"></ul>
    <form>
      <input type="text" name="name" placeholder="New world" aria-label="New world" />
      <button type="submit">Add world</button>
    </form>
    <p class="error" hidden></p>
  `;

  const listElement = container.querySelector('.choices');
  const form = container.querySelector('form');
  const input = container.querySelector('input');
  const errorElement = container.querySelector('.error');

  let selectedId = null;

  function choose(world) {
    selectedId = world.id;
    onWorldChosen(world);
  }

  function render(worlds) {
    listElement.replaceChildren();
    for (const world of worlds) {
      const item = document.createElement('li');
      const label = document.createElement('label');
      const radio = document.createElement('input');
      radio.type = 'radio';
      radio.name = 'world';
      radio.checked = world.id === selectedId;
      radio.addEventListener('change', () => choose(world));
      label.append(radio, document.createTextNode(` ${world.name}`));
      item.append(label);
      listElement.append(item);
    }
  }

  function showError(message) {
    errorElement.textContent = message;
    errorElement.hidden = false;
  }

  async function reload() {
    errorElement.hidden = true;
    try {
      const response = await fetch('/api/worlds');
      if (!response.ok) {
        throw new Error(`the server answered ${response.status}`);
      }
      const worlds = await response.json();
      render(worlds);
      const chosen = worlds.find((w) => w.id === selectedId) ?? worlds[0];
      if (chosen) {
        choose(chosen);
      }
    } catch (error) {
      showError(`Could not load the worlds: ${error.message}`);
    }
  }

  form.addEventListener('submit', async (event) => {
    event.preventDefault();
    const name = input.value.trim();
    if (!name) {
      return;
    }
    errorElement.hidden = true;
    try {
      const response = await fetch('/api/worlds', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ name }),
      });
      if (!response.ok) {
        throw new Error(`the server answered ${response.status}`);
      }
      const world = await response.json();
      input.value = '';
      selectedId = world.id;
      await reload();
    } catch (error) {
      showError(`Could not add the world: ${error.message}`);
    }
  });

  await reload();
}
