// Modular Monolith Demo - Frontend JavaScript

// API base path
const API_BASE = '';

// DOM Elements
const greetingSelect = document.getElementById('greeting-select');
const worldSelect = document.getElementById('world-select');
const greetingText = document.getElementById('greeting-text');
const worldText = document.getElementById('world-text');
const addGreetingForm = document.getElementById('add-greeting-form');
const addWorldForm = document.getElementById('add-world-form');
const newGreetingInput = document.getElementById('new-greeting');
const newWorldInput = document.getElementById('new-world');

// State
let greetings = [];
let worlds = [];

// Initialize
async function init() {
    await loadGreetings();
    await loadWorlds();
    updateMessage();
    setupEventListeners();
}

// API Functions
async function loadGreetings() {
    try {
        const response = await fetch(`${API_BASE}/api/greetings`);
        if (!response.ok) throw new Error('Failed to load greetings');
        greetings = await response.json();
        updateGreetingSelect();
    } catch (error) {
        console.error('Error loading greetings:', error);
        greetingSelect.innerHTML = '<option value="">Error loading greetings</option>';
    }
}

async function loadWorlds() {
    try {
        const response = await fetch(`${API_BASE}/api/worlds`);
        if (!response.ok) throw new Error('Failed to load worlds');
        worlds = await response.json();
        updateWorldSelect();
    } catch (error) {
        console.error('Error loading worlds:', error);
        worldSelect.innerHTML = '<option value="">Error loading worlds</option>';
    }
}

async function addGreeting(text) {
    try {
        const response = await fetch(`${API_BASE}/api/greetings`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ text }),
        });
        if (!response.ok) throw new Error('Failed to add greeting');
        await loadGreetings();
        newGreetingInput.value = '';
    } catch (error) {
        console.error('Error adding greeting:', error);
        alert('Failed to add greeting');
    }
}

async function addWorld(name) {
    try {
        const response = await fetch(`${API_BASE}/api/worlds`, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify({ name }),
        });
        if (!response.ok) throw new Error('Failed to add world');
        await loadWorlds();
        newWorldInput.value = '';
    } catch (error) {
        console.error('Error adding world:', error);
        alert('Failed to add world');
    }
}

// UI Update Functions
function updateGreetingSelect() {
    greetingSelect.innerHTML = '<option value="" disabled selected>Choose a greeting...</option>';
    greetings.forEach((greeting) => {
        const option = document.createElement('option');
        option.value = greeting.id;
        option.textContent = greeting.text;
        greetingSelect.appendChild(option);
    });
}

function updateWorldSelect() {
    worldSelect.innerHTML = '<option value="" disabled selected>Choose a world...</option>';
    worlds.forEach((world) => {
        const option = document.createElement('option');
        option.value = world.id;
        option.textContent = world.name;
        worldSelect.appendChild(option);
    });
}

function updateMessage() {
    const selectedGreeting = greetings.find((g) => g.id === greetingSelect.value);
    const selectedWorld = worlds.find((w) => w.id === worldSelect.value);

    if (selectedGreeting && selectedWorld) {
        greetingText.textContent = selectedGreeting.text;
        worldText.textContent = selectedWorld.name;
    } else {
        greetingText.textContent = '';
        worldText.textContent = '';
    }
}

// Event Listeners
function setupEventListeners() {
    greetingSelect.addEventListener('change', updateMessage);
    worldSelect.addEventListener('change', updateMessage);

    addGreetingForm.addEventListener('submit', (e) => {
        e.preventDefault();
        const text = newGreetingInput.value.trim();
        if (text) {
            addGreeting(text);
        }
    });

    addWorldForm.addEventListener('submit', (e) => {
        e.preventDefault();
        const name = newWorldInput.value.trim();
        if (name) {
            addWorld(name);
        }
    });
}

// Start the app
init();
