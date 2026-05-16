import { readTextFile, writeTextFile, exists, BaseDirectory } from '@tauri-apps/api/fs';
import { appDataDir } from '@tauri-apps/api/path';
import { invoke } from '@tauri-apps/api/tauri';
import { register } from '@tauri-apps/api/globalShortcut';

let notes = [];
let zIndexCounter = 10;

const appEl = document.getElementById('app');

async function loadNotes() {
  try {
    const hasData = await exists('notes.json', { dir: BaseDirectory.AppData });
    if (hasData) {
      const data = await readTextFile('notes.json', { dir: BaseDirectory.AppData });
      notes = JSON.parse(data);
    } else {
      notes = [{
        id: Date.now().toString(),
        title: 'New Note',
        content: 'Welcome to Desktop Notes!',
        x: 100,
        y: 100,
        width: 250,
        height: 200,
        color: 'default',
        pinned: false,
        zIndex: zIndexCounter
      }];
    }
  } catch (err) {
    console.error("Failed to load notes:", err);
    notes = [];
  }
  renderNotes();
}

async function saveNotes() {
  try {
    await writeTextFile('notes.json', JSON.stringify(notes), { dir: BaseDirectory.AppData });
  } catch (err) {
    console.error("Failed to save notes:", err);
  }
}

function createNote() {
  zIndexCounter++;
  const newNote = {
    id: Date.now().toString(),
    title: 'New Note',
    content: '',
    x: window.innerWidth / 2 - 125,
    y: window.innerHeight / 2 - 100,
    width: 250,
    height: 200,
    color: 'default',
    pinned: false,
    zIndex: zIndexCounter
  };
  notes.push(newNote);
  saveNotes();
  renderNotes();
}

function deleteNote(id) {
  notes = notes.filter(n => n.id !== id);
  saveNotes();
  renderNotes();
}

function updateNote(id, updates) {
  const note = notes.find(n => n.id === id);
  if (note) {
    Object.assign(note, updates);
    saveNotes();
  }
}

function renderNotes() {
  appEl.innerHTML = '';
  notes.forEach(noteData => {
    const noteEl = document.createElement('div');
    noteEl.className = 'note';
    noteEl.id = `note-${noteData.id}`;
    noteEl.style.left = `${noteData.x}px`;
    noteEl.style.top = `${noteData.y}px`;
    noteEl.style.width = `${noteData.width}px`;
    noteEl.style.height = `${noteData.height}px`;
    noteEl.style.zIndex = noteData.zIndex || 1;

    const header = document.createElement('div');
    header.className = 'note-header';
    
    const title = document.createElement('input');
    title.className = 'note-title';
    title.value = noteData.title;
    title.addEventListener('input', (e) => {
      updateNote(noteData.id, { title: e.target.value });
    });

    const actions = document.createElement('div');
    actions.className = 'note-actions';

    const btnAdd = document.createElement('button');
    btnAdd.className = 'note-btn btn-add';
    btnAdd.title = 'New Note';
    btnAdd.onclick = createNote;

    const btnClose = document.createElement('button');
    btnClose.className = 'note-btn btn-close';
    btnClose.title = 'Delete Note';
    btnClose.onclick = () => deleteNote(noteData.id);

    actions.appendChild(btnAdd);
    actions.appendChild(btnClose);

    header.appendChild(title);
    header.appendChild(actions);

    const content = document.createElement('textarea');
    content.className = 'note-content';
    content.value = noteData.content;
    content.addEventListener('input', (e) => {
      updateNote(noteData.id, { content: e.target.value });
    });

    noteEl.appendChild(header);
    noteEl.appendChild(content);

    let isDragging = false;
    let startX, startY, initialX, initialY;

    header.addEventListener('mousedown', (e) => {
      if (e.target.tagName.toLowerCase() === 'input' || e.target.tagName.toLowerCase() === 'button') return;
      isDragging = true;
      startX = e.clientX;
      startY = e.clientY;
      initialX = noteData.x;
      initialY = noteData.y;
      
      zIndexCounter++;
      noteEl.style.zIndex = zIndexCounter;
      updateNote(noteData.id, { zIndex: zIndexCounter });
    });

    window.addEventListener('mousemove', (e) => {
      if (!isDragging) return;
      const dx = e.clientX - startX;
      const dy = e.clientY - startY;
      const newX = initialX + dx;
      const newY = initialY + dy;
      
      noteEl.style.left = `${newX}px`;
      noteEl.style.top = `${newY}px`;
    });

    window.addEventListener('mouseup', (e) => {
      if (isDragging) {
        isDragging = false;
        const rect = noteEl.getBoundingClientRect();
        updateNote(noteData.id, { x: rect.left, y: rect.top });
      }
    });

    let resizeTimeout;
    new window.ResizeObserver((entries) => {
      clearTimeout(resizeTimeout);
      resizeTimeout = setTimeout(() => {
        for (let entry of entries) {
          if (entry.target === noteEl) {
            const rect = entry.target.getBoundingClientRect();
            updateNote(noteData.id, { width: rect.width, height: rect.height });
          }
        }
      }, 500);
    }).observe(noteEl);

    noteEl.addEventListener('mousedown', () => {
      if (noteEl.style.zIndex != zIndexCounter) {
        zIndexCounter++;
        noteEl.style.zIndex = zIndexCounter;
        updateNote(noteData.id, { zIndex: zIndexCounter });
      }
    });

    appEl.appendChild(noteEl);
  });
}

function updateRegions() {
  const regions = notes.map(n => ({
    x: Math.round(n.x),
    y: Math.round(n.y),
    width: Math.round(n.width),
    height: Math.round(n.height)
  }));
  invoke('update_regions', { regions }).catch(() => {});
}

async function registerHotkeys() {
  try {
    await register('CommandOrControl+N', () => {
      createNote();
    });
  } catch (e) {
    console.error("Failed to register global hotkey:", e);
  }
}

document.addEventListener('DOMContentLoaded', () => {
  invoke('init_app').then(() => {
    loadNotes();
    registerHotkeys();
    setInterval(updateRegions, 100);
  }).catch(console.error);
});
