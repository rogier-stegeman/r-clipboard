import { setupUpdates } from './updates.js';

const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const { getCurrentWindow } = window.__TAURI__.window;

// State Variables
let currentTab = 'clipboard';
let historyRevision = null;
let clipItems = [];
let selectedIndex = -1;
let filteredItems = [];

// DOM Elements
let searchInput;
let clipList;
let emptyState;
let clearAllBtn;
let autostartCheckbox;
let tabs;
let tabContents;
let emojiGrid;
let emojiCategories;
let symbolGrid;
let symbolCategories;
let symbolEmptyState;

// Static Emoji Data
const emojiData = {
  "😄 Smileys": ["😀","😃","😄","😁","😆","😅","😂","🤣","😊","😇","🙂","🙃","😉","😌","😍","🥰","😘","😗","😙","😚","😋","😛","😝","😜","🤪","🤨","🧐","🤓","😎","🥸","🤩","🥳","😏","😒","😞","😔","😟","😕","🙁","☹️","😣","😖","😫","😩","🥺","😢","😭","😤","😠","😡","🤬","🤯","😳","🥵","🥶","😱","😨","😰","😥","😓","🤗","🤔","🫣","🤭","🫢","🫡","🤫","🫠","🤥","😶","😐","😑","😬","🫨","🥱","😴","🤤","😪","😵","😵‍💫","🫥","🤐","🥴","🤢","🤮","🤧","😷","🤒","🤕","🤑","🤠","😈","👿","👹","👺","🤡","💩","👻","💀","☠️","👽","👾","🤖","🎃"],
  "👋 People": ["👋","🤚","🖐️","✋","🖖","👌","🤌","🤏","✌️","🤞","🫰","🤟","🤘","🤙","🫵","👈","👉","👆","🖕","👇","☝️","👍","👎","✊","👊","🤛","🤜","👏","🙌","👐","🤲","🤝","🙏","✍️","💅","🤳","💪","🦾","🦿","🦵","🦶","👂","🦻","👃","🧠","🫀","🫁","🦷","🦴","👀","👁️","👅","👄","💋","🩸","👶","👧","🧒","👦","👩","🧑","👨","👩‍🦱","👩‍🦰","👱","👨‍🦰","👵","👴","🧓"],
  "🐱 Animals": ["🐶","🐱","🐭","🐹","🐰","🦊","🐻","🐼","🐻‍❄️","🐨","🐯","🦁","🐮","🐷","🐽","🐸","🐵","🙈","🙉","🙊","🐒","🐔","🐧","🐦","🐤","🐣","🐥","🦆","🦅","🦉","🦇","🐺","🐗","🐴","🦄","🐝","🪱","🐛","🦋","🐌","🐞","🐜","🕷️","🕸️","🦂","🐢","🐍","🦎","🦖","🦕","🐙","🦑","🦞","🦀","🐡","🐠","🐟","🐬","🐳","🐋","🦈","🐊","🐅","🐆","🦓","🦍","🦧","🐘","🐪","🐫","🦒","🦘","🐃","🐂","🐄","🐎","🐖","🐏","🐑","🐐","🐕","🐈","🐓","🦃","🕊️","🐇","🦝","🦥","🐁","🐿️","🦔"],
  "🍏 Food": ["🍏","🍎","🍐","🍊","🍋","🍌","🍉","🍇","🍓","🫐","🍒","🍑","🥭","🍍","🥥","🥝","🍅","🍆","🥑","🥦","🥬","🥒","🌶️","🫑","🧄","🥔","🥕","🌽","🌭","🍔","🍟","🍕","🥪","🥙","🧆","🌮","🌯","🥗","🥘","🍲","🥣","🍳","🧇","🥞","🥓","🥩","🍗","🍖","🦴","🧀","🥐","🥖","🍞","🥯","🍩","🍪","🎂","🍰","🧁","🥧","🍫","🍬","🍭","🍮","🍯","🥛","☕","🍵","🍶","🍾","🍷","🍸","🍹","🍺","🍻","🥂","🥃","🥤","🧋","🧃","🧊"],
  "⚽ Sports": ["⚽","🏀","🏈","⚾","🥎","🎾","🏐","🏉","🥏","🎱","🪀","🏓"," Badminton","🏏","🎿","🏂","🛷","⛳","🏹","🎣","🤿","🥊","🥋"," skateboard","🛼","🚲","🏍️","🛵","🧗","🏃","🚶","🏊","🤽","🚣","🏄","🏇","🏋️","🧘","🎮","🕹️","🎰","🎲","🧩","♟️","🎳","🎯","🎨","🎭","🎪"],
  "🚗 Travel": ["🚗","🚕","🚙","🚌","🚎","🏎️","🚓","🚑","🚒","🚐","🛻","🚚","🚛","🚜","🛵","🚲","🛴","🛹","🛞","🚨","🚔","🚍","🚘","🚖","🚂","🚋","🚝","🚄","🚅","🚈","🚇","🚊","🚉","✈️","🛫","🛬","🛩️","🚁","🛸","🚀","⛵","🛥️","🛳️","⛴️","🚢","⚓","🛟","🛶","🗻","🌋","🏔️","🏕️","🏖️","🏜️","🏝️","🏞️","🏟️","🏛️","🛖","🏠","🏡","🏢","🏰","🗼","🎡","🎢","🎠","⛲"]
};

// Static Symbol Data: [glyph, searchable name/keywords]
const symbolData = {
  "Punct": [
    ["—", "em dash"], ["–", "en dash"], ["…", "ellipsis"], ["•", "bullet"],
    ["·", "middle dot"], ["‘", "left single quote"], ["’", "right single quote"],
    ["“", "left double quote"], ["”", "right double quote"], ["«", "left guillemet"],
    ["»", "right guillemet"], ["‹", "single left guillemet"], ["›", "single right guillemet"],
    ["‚", "low single quote"], ["„", "low double quote"], ["′", "prime feet minutes"],
    ["″", "double prime inches seconds"], ["†", "dagger"], ["‡", "double dagger"],
    ["§", "section"], ["¶", "pilcrow paragraph"], ["¡", "inverted exclamation"],
    ["¿", "inverted question"], ["※", "reference mark"], ["‾", "overline"],
    ["‰", "per mille"], ["‱", "basis point per myriad"]
  ],
  "Currency": [
    ["$", "dollar"], ["€", "euro"], ["£", "pound sterling"], ["¥", "yen yuan"],
    ["¢", "cent"], ["₹", "rupee"], ["₩", "won"], ["₽", "ruble"],
    ["₺", "lira"], ["₪", "shekel"], ["₫", "dong"], ["₱", "peso"],
    ["฿", "baht"], ["₴", "hryvnia"], ["₦", "naira"], ["₡", "colon"],
    ["₣", "franc"], ["₿", "bitcoin"], ["¤", "currency sign"]
  ],
  "Arrows": [
    ["←", "left arrow"], ["→", "right arrow"], ["↑", "up arrow"], ["↓", "down arrow"],
    ["↔", "left right arrow"], ["↕", "up down arrow"], ["↖", "up left arrow"],
    ["↗", "up right arrow"], ["↘", "down right arrow"], ["↙", "down left arrow"],
    ["⇐", "double left arrow"], ["⇒", "double right arrow"], ["⇑", "double up arrow"],
    ["⇓", "double down arrow"], ["⇔", "double left right arrow iff"], ["⇕", "double up down arrow"],
    ["↵", "return enter"], ["↩", "hook left arrow"], ["↪", "hook right arrow"],
    ["↺", "counterclockwise refresh undo"], ["↻", "clockwise refresh redo"],
    ["⇄", "swap left right"], ["⇅", "swap up down"], ["➔", "heavy right arrow"],
    ["➜", "heavy round right arrow"], ["➤", "arrowhead"]
  ],
  "Math": [
    ["±", "plus minus"], ["∓", "minus plus"], ["×", "multiply times"], ["÷", "divide"],
    ["≠", "not equal neq"], ["≈", "approximately equal"], ["≡", "identical equivalent"],
    ["≤", "less than or equal leq"], ["≥", "greater than or equal geq"],
    ["≪", "much less than"], ["≫", "much greater than"], ["∞", "infinity"],
    ["√", "square root"], ["∛", "cube root"], ["∑", "summation sum"], ["∏", "product"],
    ["∫", "integral"], ["∂", "partial derivative"], ["∆", "delta increment"],
    ["∇", "nabla gradient"], ["∈", "element of"], ["∉", "not element of"],
    ["∋", "contains"], ["⊂", "subset"], ["⊃", "superset"],
    ["⊆", "subset equal"], ["⊇", "superset equal"], ["∪", "union"], ["∩", "intersection"],
    ["∅", "empty set null"], ["∀", "for all"], ["∃", "exists"],
    ["¬", "not negation"], ["∧", "logical and"], ["∨", "logical or"],
    ["⊕", "xor direct sum"], ["∴", "therefore"], ["∵", "because"],
    ["∝", "proportional"], ["∠", "angle"], ["⊥", "perpendicular"], ["∥", "parallel"],
    ["°", "degree"], ["¼", "one quarter"], ["½", "one half"], ["¾", "three quarters"],
    ["⅓", "one third"], ["⅔", "two thirds"], ["⁰", "superscript 0"],
    ["¹", "superscript 1"], ["²", "superscript 2"], ["³", "superscript 3"]
  ],
  "Greek": [
    ["α", "alpha"], ["β", "beta"], ["γ", "gamma"], ["δ", "delta"], ["ε", "epsilon"],
    ["ζ", "zeta"], ["η", "eta"], ["θ", "theta"], ["ι", "iota"], ["κ", "kappa"],
    ["λ", "lambda"], ["μ", "mu micro"], ["ν", "nu"], ["ξ", "xi"], ["ο", "omicron"],
    ["π", "pi"], ["ρ", "rho"], ["σ", "sigma"], ["τ", "tau"], ["υ", "upsilon"],
    ["φ", "phi"], ["χ", "chi"], ["ψ", "psi"], ["ω", "omega"],
    ["Α", "capital alpha"], ["Β", "capital beta"], ["Γ", "capital gamma"],
    ["Δ", "capital delta"], ["Θ", "capital theta"], ["Λ", "capital lambda"],
    ["Ξ", "capital xi"], ["Π", "capital pi"], ["Σ", "capital sigma"],
    ["Φ", "capital phi"], ["Ψ", "capital psi"], ["Ω", "capital omega ohm"]
  ],
  "Misc": [
    ["©", "copyright"], ["®", "registered"], ["™", "trademark"], ["℠", "service mark"],
    ["№", "numero number"], ["✓", "check mark"], ["✔", "heavy check mark"],
    ["✗", "ballot x cross"], ["✘", "heavy ballot x"], ["★", "black star"], ["☆", "white star"],
    ["♪", "eighth note music"], ["♫", "beamed notes music"],
    ["⌘", "command mac"], ["⌥", "option alt"], ["⇧", "shift"], ["⌃", "control ctrl"],
    ["⌫", "backspace delete"], ["⎋", "escape esc"], ["⇥", "tab"], ["␣", "space"],
    ["♥", "heart"], ["♠", "spade"], ["♣", "club"], ["♦", "diamond"],
    ["─", "box horizontal"], ["│", "box vertical"], ["┌", "box top left"],
    ["┐", "box top right"], ["└", "box bottom left"], ["┘", "box bottom right"],
    ["├", "box tee right"], ["┤", "box tee left"], ["┬", "box tee down"],
    ["┴", "box tee up"], ["┼", "box cross"],
    ["░", "light shade"], ["▒", "medium shade"], ["▓", "dark shade"], ["█", "full block"]
  ]
};

// Helper: Escape HTML string to prevent injection
function escapeHTML(str) {
  if (!str) return '';
  return str.replace(/&/g, '&amp;')
            .replace(/</g, '&lt;')
            .replace(/>/g, '&gt;')
            .replace(/"/g, '&quot;')
            .replace(/'/g, '&#039;');
}

// Keep the full timestamp available for older entries without widening the row.
function formatTime(date) {
  if (date.toDateString() === new Date().toDateString()) {
    return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  }
  return date.toLocaleDateString([], { month: 'short', day: 'numeric' });
}

function clipIcon(type, path) {
  return `<svg class="icon clip-icon ${type}" viewBox="0 0 24 24" aria-hidden="true"><path d="${path}" /></svg>`;
}

function textIcon(text) {
  const value = text.trim();
  if (/^#(?:[a-f0-9]{3}|[a-f0-9]{6})$/i.test(value)) {
    return `<span class="color-swatch" style="background-color: ${value}"></span>`;
  }
  if (/^https?:\/\//i.test(value)) {
    return clipIcon('link', 'M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7L12 5m2 6a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7L12 19');
  }
  if (/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(value)) {
    return clipIcon('email', 'M4 5h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V7q0-2 2-2zm-1 2 9 6 9-6');
  }
  if (/^(?:git|npm|npx|pnpm|yarn|cargo|docker|sudo|curl)\s/.test(value)) {
    return clipIcon('command', 'm4 6 6 6-6 6m9 0h7');
  }
  return clipIcon('text', 'M3 6h18M3 12h13M3 18h10');
}

// Each popup catches up independently when shown. An unchanged revision
// keeps its existing rows, scroll position and decoded thumbnails.
async function loadHistory(resetFilter = false) {
  if (currentTab !== 'clipboard') return;
  try {
    const snapshot = await invoke('get_history', { revision: historyRevision });
    if (currentTab !== 'clipboard') return;
    if (snapshot && (historyRevision === null || snapshot.revision > historyRevision)) {
      historyRevision = snapshot.revision;
      clipItems = snapshot.items;
      applyFilter();
    } else if (resetFilter) {
      applyFilter();
    }
  } catch (error) {
    console.error("Error loading history:", error);
  }
}

// Apply Search Filter and Render
function applyFilter() {
  const query = searchInput.value.toLowerCase().trim();
  
  if (currentTab === 'clipboard') {
    if (query === "") {
      filteredItems = [...clipItems];
    } else {
      filteredItems = clipItems.filter(item => {
        if (item.type === 'text' && item.content) {
          return item.content.toLowerCase().includes(query);
        }
        return false;
      });
    }
    
    renderClipboardList();
  } else if (currentTab === 'emojis') {
    renderEmojiGrid(query);
  } else if (currentTab === 'symbols') {
    renderSymbolGrid(query);
  }
}

// Only decode one full-size PNG at a time. Leaving the overscan area
// cancels queued requests and releases loaded thumbnails.
let previewObserver;
const pendingPreviews = new Set();
let loadingPreview = false;

async function loadPreviews() {
  if (loadingPreview) return;
  loadingPreview = true;
  try {
    for (const img of pendingPreviews) {
      if (!document.hasFocus()) break;
      try {
        const src = await invoke('get_image_thumbnail', { id: Number(img.dataset.imgId) });
        if (!pendingPreviews.has(img)) continue;
        img.src = src;
        await img.decode();
        if (pendingPreviews.has(img)) img.classList.add('loaded');
      } catch (error) {
        if (pendingPreviews.has(img)) console.error('Failed to load image preview:', error);
      }
      pendingPreviews.delete(img);
    }
  } finally {
    loadingPreview = false;
  }
}

function observePreviews(entries) {
  for (const { target, isIntersecting } of entries) {
    if (isIntersecting) {
      pendingPreviews.add(target);
    } else {
      pendingPreviews.delete(target);
      target.classList.remove('loaded');
      target.removeAttribute('src');
    }
  }
  loadPreviews();
}

// Render Clipboard items
function renderClipboardList() {
  previewObserver.disconnect();
  previewObserver.takeRecords();
  pendingPreviews.clear();
  clipList.innerHTML = '';
  document.getElementById('history-count').textContent = filteredItems.length;
  
  if (filteredItems.length === 0) {
    document.getElementById('empty-message').textContent = searchInput.value.trim()
      ? 'No matching clips'
      : 'Clipboard history is empty';
    emptyState.classList.remove('hidden');
    clipList.classList.add('hidden');
    selectedIndex = -1;
    return;
  }
  
  emptyState.classList.add('hidden');
  clipList.classList.remove('hidden');
  
  filteredItems.forEach((item, index) => {
    const card = document.createElement('div');
    card.className = 'clip-card';
    card.dataset.id = item.id;
    card.dataset.index = index;
    
    if (item.pinned) {
      card.classList.add('pinned');
    }
    if (index === selectedIndex) {
      card.classList.add('selected');
    }
    
    const date = new Date(item.timestamp);
    const isImage = item.type === 'image';
    const preview = isImage
      ? `<img class="clip-image-preview" data-img-id="${item.id}" alt="" />`
      : textIcon(item.content);
    const content = isImage
      ? `Image <span class="clip-size">${item.width} × ${item.height}</span>`
      : escapeHTML(item.content);

    card.innerHTML = `
      ${preview}
      <div class="clip-content" title="${date.toLocaleString()}">${content}</div>
      <div class="clip-meta">
        <time datetime="${date.toISOString()}">${formatTime(date)}</time>
        <div class="clip-actions">
          <button class="action-btn pin-btn" title="${item.pinned ? 'Unpin' : 'Pin'}" data-action="pin">
            <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M7 3h10m-9 0v7l-3 4v1h14v-1l-3-4V3m-4 12v6" />
            </svg>
          </button>
          <button class="action-btn delete-btn" title="Delete" data-action="delete">
            <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M3 6h18m-12 0V3h6v3m-10 0 1 13q0 2 2 2h8q2 0 2-2l1-13m-9 4v7m4-7v7" />
            </svg>
          </button>
        </div>
      </div>
    `;

    // Select on mouse click
    card.addEventListener('mousedown', (e) => {
      // If clicking button, don't trigger select
      if (e.target.closest('.action-btn')) return;
      selectIndex(index);
      pasteSelected();
    });
    
    // Button clicks
    card.querySelector('[data-action="pin"]').addEventListener('mousedown', (e) => {
      e.stopPropagation();
      togglePin(item.id);
    });
    
    card.querySelector('[data-action="delete"]').addEventListener('mousedown', (e) => {
      e.stopPropagation();
      deleteItem(item.id);
    });
    
    clipList.appendChild(card);
    if (isImage) previewObserver.observe(card.querySelector('.clip-image-preview'));
  });
}

// Select specific item index
function selectIndex(index) {
  if (index < 0 || index >= filteredItems.length) return;
  
  const cards = clipList.querySelectorAll('.clip-card');
  if (selectedIndex >= 0 && selectedIndex < cards.length) {
    cards[selectedIndex].classList.remove('selected');
  }
  
  selectedIndex = index;
  if (selectedIndex >= 0 && selectedIndex < cards.length) {
    const activeCard = cards[selectedIndex];
    activeCard.classList.add('selected');
    activeCard.scrollIntoView({ block: 'nearest' });
  }
}

// Paste selected item
async function pasteSelected() {
  if (selectedIndex < 0 || selectedIndex >= filteredItems.length) return;
  const item = filteredItems[selectedIndex];
  try {
    await invoke('select_item', { id: item.id });
  } catch (err) {
    console.error("Paste error:", err);
  }
}

// Toggle pin item
async function togglePin(id) {
  try {
    await invoke('toggle_pin', { id });
  } catch (err) {
    console.error("Pin error:", err);
  }
}

// Delete specific item
async function deleteItem(id) {
  try {
    await invoke('delete_item', { id });
  } catch (err) {
    console.error("Delete error:", err);
  }
}

// Clear all unpinned items
async function clearAll() {
  try {
    await invoke('clear_all');
  } catch (err) {
    console.error("Clear error:", err);
  }
}

// Load and render Emoji Grid
let activeEmojiCategory = Object.keys(emojiData)[0];

function renderEmojiCategories() {
  emojiCategories.innerHTML = '';
  Object.keys(emojiData).forEach(cat => {
    const btn = document.createElement('button');
    btn.className = `cat-btn ${cat === activeEmojiCategory ? 'active' : ''}`;
    btn.textContent = cat.split(' ')[0]; // Show icon only or short name
    btn.title = cat;
    btn.addEventListener('mousedown', () => {
      activeEmojiCategory = cat;
      renderEmojiCategories();
      renderEmojiGrid();
    });
    emojiCategories.appendChild(btn);
  });
}

function renderEmojiGrid(query = '') {
  emojiGrid.innerHTML = '';
  
  let emojisToRender = [];
  if (query) {
    // Search emojis in all categories
    Object.entries(emojiData).forEach(([cat, list]) => {
      // Filter list or if category matches query, include all
      if (cat.toLowerCase().includes(query)) {
        emojisToRender.push(...list);
      } else {
        // Simple filter of emojis themselves if match (usually queries match categories better unless input is exact emoji)
        list.forEach(emoji => {
          if (emoji.includes(query)) {
            emojisToRender.push(emoji);
          }
        });
      }
    });
  } else {
    emojisToRender = emojiData[activeEmojiCategory] || [];
  }
  
  emojisToRender.forEach(emoji => {
    const btn = document.createElement('button');
    btn.className = 'emoji-item';
    btn.textContent = emoji;
    btn.addEventListener('mousedown', async () => {
      try {
        await invoke('select_emoji', { text: emoji });
      } catch (err) {
        console.error("Emoji paste error:", err);
      }
    });
    emojiGrid.appendChild(btn);
  });
}

// Load and render Symbol Grid
let activeSymbolCategory = Object.keys(symbolData)[0];

function renderSymbolCategories() {
  symbolCategories.innerHTML = '';
  Object.keys(symbolData).forEach(cat => {
    const btn = document.createElement('button');
    btn.className = `cat-btn ${cat === activeSymbolCategory ? 'active' : ''}`;
    btn.textContent = cat;
    btn.title = cat;
    btn.addEventListener('mousedown', () => {
      activeSymbolCategory = cat;
      searchInput.value = '';
      renderSymbolCategories();
      renderSymbolGrid();
    });
    symbolCategories.appendChild(btn);
  });
}

function renderSymbolGrid(query = '') {
  symbolGrid.innerHTML = '';

  let symbolsToRender = [];
  if (query) {
    Object.entries(symbolData).forEach(([cat, list]) => {
      if (cat.toLowerCase().includes(query)) {
        symbolsToRender.push(...list);
      } else {
        list.forEach(entry => {
          const [symbol, name] = entry;
          if (symbol.includes(query) || name.toLowerCase().includes(query)) {
            symbolsToRender.push(entry);
          }
        });
      }
    });
  } else {
    symbolsToRender = symbolData[activeSymbolCategory] || [];
  }

  symbolEmptyState.classList.toggle('hidden', symbolsToRender.length > 0);
  symbolGrid.classList.toggle('hidden', symbolsToRender.length === 0);

  symbolsToRender.forEach(([symbol, name]) => {
    const btn = document.createElement('button');
    btn.className = 'symbol-item';
    btn.textContent = symbol;
    btn.title = `${symbol} — ${name}`;
    btn.setAttribute('aria-label', `${name} (${symbol})`);
    btn.addEventListener('mousedown', async () => {
      try {
        await invoke('select_emoji', { text: symbol });
      } catch (err) {
        console.error("Symbol paste error:", err);
      }
    });
    symbolGrid.appendChild(btn);
  });
}

async function loadDesktopStatus() {
  try {
    const [shortcut, autoPaste, editable] = await invoke('desktop_status');
    const input = document.getElementById('shortcut-input');
    input.value = shortcut || '';
    input.disabled = !editable;
    document.querySelector('#shortcut-form button').hidden = !editable;
    document.getElementById('shortcut-help').textContent = editable
      ? 'Type a combination such as Super+V or Ctrl+Shift+V.'
      : 'Manage this shortcut in your desktop settings.';
    document.getElementById('toggle-shortcut').textContent = shortcut || 'App launcher';
    document.getElementById('selection-action').textContent = autoPaste ? 'Paste' : 'Copy';
    document.getElementById('selection-guide').textContent = autoPaste
      ? 'Select and paste item'
      : 'Copy item, then paste manually';
  } catch (err) {
    console.error("Error checking desktop integration:", err);
  }
}

async function saveShortcut(event) {
  event.preventDefault();
  const button = event.currentTarget.querySelector('button');
  const help = document.getElementById('shortcut-help');
  const input = document.getElementById('shortcut-input');
  const value = input.value.split('+').map(part => {
    const key = part.trim().toLowerCase();
    return key.charAt(0).toUpperCase() + key.slice(1);
  }).join('+');
  button.disabled = true;
  try {
    await invoke('set_shortcut', { value });
    await loadDesktopStatus();
    help.textContent = 'Shortcut saved.';
  } catch (error) {
    help.textContent = String(error);
  } finally {
    button.disabled = false;
  }
}

// Autostart Status
async function loadAutostart() {
  try {
    const enabled = await invoke('get_autostart_status');
    autostartCheckbox.checked = enabled;
  } catch (err) {
    console.error("Error fetching autostart status:", err);
  }
}

async function toggleAutostart(enabled) {
  autostartCheckbox.disabled = true;
  try {
    await invoke('toggle_autostart', { enabled });
  } catch (err) {
    autostartCheckbox.checked = !enabled;
    console.error("Error setting autostart:", err);
  } finally {
    autostartCheckbox.disabled = false;
  }
}

function setupItemPadding() {
  const slider = document.getElementById('item-padding');
  const output = document.getElementById('padding-value');

  function applyPadding() {
    clipList.style.setProperty('--item-padding', `${slider.value}px`);
    output.value = `${slider.value} px`;
    slider.setAttribute('aria-valuetext', output.value);
  }

  try {
    slider.value = localStorage.getItem('item-padding') ?? slider.defaultValue;
  } catch (error) {
    console.warn('Could not load item padding:', error);
  }
  applyPadding();

  function updatePadding() {
    applyPadding();
    try {
      localStorage.setItem('item-padding', slider.value);
    } catch (error) {
      console.warn('Could not save item padding:', error);
    }
  }

  slider.addEventListener('input', updatePadding);
  window.addEventListener('storage', (event) => {
    if (event.key === 'item-padding') {
      slider.value = event.newValue ?? slider.defaultValue;
      applyPadding();
    }
  });
  document.querySelectorAll('.padding-presets button').forEach(button => {
    button.addEventListener('click', () => {
      slider.value = slider[button.dataset.padding];
      updatePadding();
    });
  });
}

// Switch Tabs
function switchTab(tabId) {
  currentTab = tabId;
  
  // Update buttons
  tabs.forEach(btn => {
    if (btn.dataset.tab === tabId) {
      btn.classList.add('active');
    } else {
      btn.classList.remove('active');
    }
  });
  
  // Update view containers
  tabContents.forEach(content => {
    if (content.id === `tab-${tabId}`) {
      content.classList.add('active');
    } else {
      content.classList.remove('active');
    }
  });
  
  // Custom focus rules and default initializations
  searchInput.value = '';
  document.querySelector('.search-wrapper').classList.toggle('hidden', tabId === 'settings');
  document.querySelector('.settings-title').classList.toggle('hidden', tabId !== 'settings');
  if (tabId === 'clipboard') {
    searchInput.placeholder = 'Search clipboard...';
    searchInput.setAttribute('aria-label', 'Search clipboard');
    searchInput.focus();
    loadHistory(true);
  } else if (tabId === 'emojis') {
    searchInput.placeholder = 'Search emojis...';
    searchInput.setAttribute('aria-label', 'Search emojis');
    searchInput.focus();
    renderEmojiCategories();
    renderEmojiGrid();
  } else if (tabId === 'symbols') {
    searchInput.placeholder = 'Search symbols...';
    searchInput.setAttribute('aria-label', 'Search symbols');
    searchInput.focus();
    renderSymbolCategories();
    renderSymbolGrid();
  } else if (tabId === 'settings') {
    loadAutostart();
    loadDesktopStatus();
  }
}

// Keyboard Navigation & Shortcuts
function handleKeyboard(e) {
  if (e.target.id === 'shortcut-input' && e.key !== 'Escape') return;
  // Focus Search input on '/' if not already focused
  if (e.key === '/' && document.activeElement !== searchInput) {
    e.preventDefault();
    searchInput.focus();
    searchInput.select();
    return;
  }
  
  // Close on Escape
  if (e.key === 'Escape') {
    invoke('hide_popup');
    return;
  }
  
  // Tab Switch shortcuts: Ctrl + 1/2/3/4
  if ((e.ctrlKey || e.metaKey) && ['1', '2', '3', '4'].includes(e.key)) {
    e.preventDefault();
    if (e.key === '1') switchTab('clipboard');
    if (e.key === '2') switchTab('emojis');
    if (e.key === '3') switchTab('symbols');
    if (e.key === '4') switchTab('settings');
    return;
  }
  
  // Handle list navigation in Clipboard History
  if (currentTab === 'clipboard' && filteredItems.length > 0 && !e.target.closest?.('#update-notice')) {
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      let nextIndex = selectedIndex + 1;
      if (nextIndex >= filteredItems.length) nextIndex = 0;
      selectIndex(nextIndex);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      let prevIndex = selectedIndex - 1;
      if (prevIndex < 0) prevIndex = filteredItems.length - 1;
      selectIndex(prevIndex);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      pasteSelected();
    } else if (e.key === 'Delete' || e.key === 'Backspace') {
      // Only delete item if search input is not active
      if (document.activeElement !== searchInput && selectedIndex >= 0) {
        e.preventDefault();
        const item = filteredItems[selectedIndex];
        deleteItem(item.id);
      }
    } else if (e.key === 'p' || e.key === 'P' || e.key === ' ') {
      // Space or 'p' pins/unpins (only when search input is not focused)
      if (document.activeElement !== searchInput && selectedIndex >= 0) {
        e.preventDefault();
        const item = filteredItems[selectedIndex];
        togglePin(item.id);
      }
    }
  }
}

// App Initialization
window.addEventListener('DOMContentLoaded', async () => {
  searchInput = document.getElementById('search-input');
  clipList = document.getElementById('clip-list');
  previewObserver = new IntersectionObserver(observePreviews, {
    root: clipList,
    rootMargin: '150px 0px'
  });
  window.addEventListener('focus', loadPreviews);
  emptyState = document.getElementById('empty-state');
  clearAllBtn = document.getElementById('clear-all-btn');
  autostartCheckbox = document.getElementById('autostart-checkbox');
  tabs = document.querySelectorAll('.tab-btn');
  tabContents = document.querySelectorAll('.tab-content');
  emojiGrid = document.getElementById('emoji-grid');
  emojiCategories = document.getElementById('emoji-categories');
  symbolGrid = document.getElementById('symbol-grid');
  symbolCategories = document.getElementById('symbol-categories');
  symbolEmptyState = document.getElementById('symbol-empty-state');
  setupItemPadding();
  
  // Tab click listeners
  tabs.forEach(btn => {
    btn.addEventListener('click', () => switchTab(btn.dataset.tab));
  });
  
  // Search keyup and input
  searchInput.addEventListener('input', applyFilter);
  
  // Clear all button listener
  clearAllBtn.addEventListener('click', clearAll);
  
  // Autostart checkbox listener
  autostartCheckbox.addEventListener('change', (e) => {
    toggleAutostart(e.target.checked);
  });
  
  document.getElementById('shortcut-form').addEventListener('submit', saveShortcut);

  // Global keyboard shortcuts
  window.addEventListener('keydown', handleKeyboard);
  
  const popup = getCurrentWindow();
  setupUpdates(popup).catch(error => console.error('Update checks unavailable:', error));
  await popup.listen('history-updated', () => {
    loadHistory();
  });

  listen('shortcut-registered', loadDesktopStatus);
  loadDesktopStatus();

  await popup.listen('window-shown', async () => {
    if (currentTab === 'settings') {
      loadAutostart();
      return;
    }
    searchInput.focus();
    searchInput.select();
    await loadHistory();
    loadPreviews();
  });
  
  // The storage mode is fixed for the lifetime of the app.
  try {
    const persistent = await invoke('is_history_persistent');
    document.getElementById('storage-warning').classList.toggle('hidden', persistent);
  } catch (error) {
    console.error("Error checking clipboard storage:", error);
  }

  // A new popup can be shown before its event listeners are registered.
  if (await popup.isVisible()) loadHistory();
});
