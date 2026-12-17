/**
 * Greeting module panel.
 *
 * Owns everything the UI needs about greetings: loading the list from the
 * module's API, rendering the choices, adding a new greeting, and reporting
 * the current choice upward through the `onGreetingChosen` callback.
 * It never touches the other module.
 */

export function mountGreetingPanel(container, onGreetingChosen) {
  container.innerHTML = `
    <h2>Greeting</h2>
    <ul class="choices"></ul>
    <form>
      <input type="text" name="text" placeholder="New greeting" aria-label="New greeting" />
      <button type="submit">Add greeting</button>
    </form>
    <p class="error" hidden></p>
  `;

  const listElement = container.querySelector('.choices');
  const form = container.querySelector('form');
  const input = container.querySelector('input');
  const errorElement = container.querySelector('.error');

  let selectedId = null;

  function choose(greeting) {
    selectedId = greeting.id;
    onGreetingChosen(greeting);
  }

  function render(greetings) {
    listElement.replaceChildren();
    for (const greeting of greetings) {
      const item = document.createElement('li');
      const label = document.createElement('label');
      const radio = document.createElement('input');
      radio.type = 'radio';
      radio.name = 'greeting';
      radio.checked = greeting.id === selectedId;
      radio.addEventListener('change', () => choose(greeting));
      label.append(radio, document.createTextNode(` ${greeting.text}`));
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
      const response = await fetch('/api/greetings');
      if (!response.ok) {
        throw new Error(`the server answered ${response.status}`);
      }
      const greetings = await response.json();
      render(greetings);
      const chosen = greetings.find((g) => g.id === selectedId) ?? greetings[0];
      if (chosen) {
        choose(chosen);
      }
    } catch (error) {
      showError(`Could not load the greetings: ${error.message}`);
    }
  }

  form.addEventListener('submit', async (event) => {
    event.preventDefault();
    const text = input.value.trim();
    if (!text) {
      return;
    }
    errorElement.hidden = true;
    try {
      const response = await fetch('/api/greetings', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ text }),
      });
      if (!response.ok) {
        throw new Error(`the server answered ${response.status}`);
      }
      const greeting = await response.json();
      input.value = '';
      selectedId = greeting.id;
      await reload();
    } catch (error) {
      showError(`Could not add the greeting: ${error.message}`);
    }
  });

  await reload();
}
