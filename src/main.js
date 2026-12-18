const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const { getCurrentWindow } = window.__TAURI__.window;

// State Variables
let currentTab = 'clipboard';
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

// Static Emoji Data
const emojiData = {
  "😄 Smileys": ["😀","😃","😄","😁","😆","😅","😂","🤣","😊","😇","🙂","🙃","😉","😌","😍","🥰","😘","😗","😙","😚","😋","😛","😝","😜","🤪","🤨","🧐","🤓","😎","🥸","🤩","🥳","😏","😒","😞","😔","😟","😕","🙁","☹️","😣","😖","😫","😩","🥺","😢","😭","😤","😠","😡","🤬","🤯","😳","🥵","🥶","😱","😨","😰","😥","😓","🤗","🤔","🫣","🤭","🫢","🫡","🤫","🫠","🤥","😶","😐","😑","😬","🫨","🥱","😴","🤤","😪","😵","😵‍💫","🫥","🤐","🥴","🤢","🤮","🤧","😷","🤒","🤕","🤑","🤠","😈","👿","👹","👺","🤡","💩","👻","💀","☠️","👽","👾","🤖","🎃"],
  "👋 People": ["👋","🤚","🖐️","✋","🖖","👌","🤌","🤏","✌️","🤞","🫰","🤟","🤘","🤙","🫵","👈","👉","👆","🖕","👇","☝️","👍","👎","✊","👊","🤛","🤜","👏","🙌","👐","🤲","🤝","🙏","✍️","💅","🤳","💪","🦾","🦿","🦵","🦶","👂","🦻","👃","🧠","🫀","🫁","🦷","🦴","👀","👁️","👅","👄","💋","🩸","👶","👧","🧒","👦","👩","🧑","👨","👩‍🦱","👩‍🦰","👱","👨‍🦰","👵","👴","🧓"],
  "🐱 Animals": ["🐶","🐱","🐭","🐹","🐰","🦊","🐻","🐼","🐻‍❄️","🐨","🐯","🦁","🐮","🐷","🐽","🐸","🐵","🙈","🙉","🙊","🐒","🐔","🐧","🐦","🐤","🐣","🐥","🦆","🦅","🦉","🦇","🐺","🐗","🐴","🦄","🐝","🪱","🐛","🦋","🐌","🐞","🐜","🕷️","🕸️","🦂","🐢","🐍","🦎","🦖","🦕","🐙","🦑","🦞","🦀","🐡","🐠","🐟","🐬","🐳","🐋","🦈","🐊","🐅","🐆","🦓","🦍","🦧","🐘","🐪","🐫","🦒","🦘","🐃","🐂","🐄","🐎","🐖","🐏","🐑","🐐","🐕","🐈","🐓","🦃","🕊️","🐇","🦝","🦥","🐁","🐿️","🦔"],
  "🍏 Food": ["🍏","🍎","🍐","🍊","🍋","🍌","🍉","🍇","🍓","🫐","🍒","🍑","🥭","🍍","🥥","🥝","🍅","🍆","🥑","🥦","🥬","🥒","🌶️","🫑","🧄","🥔","🥕","🌽","🌭","🍔","🍟","🍕","🥪","🥙","🧆","🌮","🌯","🥗","🥘","🍲","🥣","🍳","🧇","🥞","🥓","🥩","🍗","🍖","🦴","🧀","🥐","🥖","🍞","🥯","🍩","🍪","🎂","🍰","🧁","🥧","🍫","🍬","🍭","🍮","🍯","🥛","☕","🍵","🍶","🍾","🍷","🍸","🍹","🍺","🍻","🥂","🥃","🥤","🧋","🧃","🧊"],
  "⚽ Sports": ["⚽","🏀","🏈","⚾","🥎","🎾","🏐","🏉","🥏","🎱","🪀","🏓"," Badminton","🏏","🎿","🏂","🛷","⛳","🏹","🎣","🤿","🥊","🥋"," skateboard","🛼","🚲","🏍️","🛵","🧗","🏃","🚶","🏊","🤽","🚣","🏄","🏇","🏋️","🧘","🎮","🕹️","🎰","🎲","🧩","♟️","🎳","🎯","🎨","🎭","🎪"],
  "🚗 Travel": ["🚗","🚕","🚙","🚌","🚎","🏎️","🚓","🚑","🚒","🚐","🛻","🚚","🚛","🚜","🛵","🚲","🛴","🛹","🛞","🚨","🚔","🚍","🚘","🚖","🚂","🚋","🚝","🚄","🚅","🚈","🚇","🚊","🚉","✈️","🛫","🛬","🛩️","🚁","🛸","🚀","⛵","🛥️","🛳️","⛴️","🚢","⚓","🛟","🛶","🗻","🌋","🏔️","🏕️","🏖️","🏜️","🏝️","🏞️","🏟️","🏛️","🛖","🏠","🏡","🏢","🏰","🗼","🎡","🎢","🎠","⛲"]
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

// Helper: Format UNIX timestamp in a premium human-readable format
function formatTime(timestamp) {
  const date = new Date(timestamp);
  const now = new Date();
  
  if (date.toDateString() === now.toDateString()) {
    return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  }
  
  const yesterday = new Date(now);
  yesterday.setDate(now.getDate() - 1);
  if (date.toDateString() === yesterday.toDateString()) {
    return 'Yesterday ' + date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  }
  
  return date.toLocaleDateString([], { month: 'short', day: 'numeric' }) + ' ' + date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
}

// Load and render Clipboard History
async function loadHistory() {
  try {
    clipItems = await invoke('get_history');
    applyFilter();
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
  }
}

// Render Clipboard items
function renderClipboardList() {
  clipList.innerHTML = '';
  
  if (filteredItems.length === 0) {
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
    
    let bodyContent = '';
    let typeBadgeText = '';
    
    if (item.type === 'text') {
      bodyContent = `<div class="clip-content">${escapeHTML(item.content)}</div>`;
      typeBadgeText = 'Text';
    } else if (item.type === 'image') {
      bodyContent = `<div class="clip-content"><img class="clip-image-preview" data-img-id="${item.id}" alt="Loading image..." /></div>`;
      typeBadgeText = `${item.width || '?'}×${item.height || '?'} Image`;
    }
    
    card.innerHTML = `
      ${bodyContent}
      <div class="clip-footer">
        <div class="clip-meta">
          <span class="clip-time">${formatTime(item.timestamp)}</span>
          <span class="clip-type-badge">${typeBadgeText}</span>
        </div>
        <div class="clip-actions">
          <button class="action-btn pin-btn" title="${item.pinned ? 'Unpin' : 'Pin'}" data-action="pin">
            <svg class="icon" viewBox="0 0 24 24" width="14" height="14">
              <path fill="currentColor" d="M16 12V4h1V2H7v2h1v8l-2 2v2h5.2v6h1.6v-6H18v-2l-2-2z"/>
            </svg>
          </button>
          <button class="action-btn delete-btn" title="Delete" data-action="delete">
            <svg class="icon" viewBox="0 0 24 24" width="14" height="14">
              <path fill="currentColor" d="M6 19c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4z"/>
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
  });
  
  // Load images asynchronously
  document.querySelectorAll('img[data-img-id]').forEach(async (img) => {
    const id = Number(img.dataset.imgId);
    try {
      const b64 = await invoke('get_image_base64', { id });
      img.src = b64;
    } catch (e) {
      console.error("Failed to load image preview:", e);
      img.alt = "Failed to load image";
    }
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

async function loadDesktopStatus() {
  try {
    const [shortcut, autoPaste] = await invoke('desktop_status');
    document.getElementById('toggle-shortcut').textContent = shortcut || 'App launcher';
    document.getElementById('selection-action').textContent = autoPaste ? 'Paste' : 'Copy';
    document.getElementById('selection-guide').textContent = autoPaste
      ? 'Select and paste item'
      : 'Copy item, then paste manually';
  } catch (err) {
    console.error("Error checking desktop integration:", err);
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
  if (tabId === 'clipboard') {
    searchInput.placeholder = 'Search clipboard...';
    searchInput.classList.remove('hidden');
    searchInput.focus();
    loadHistory();
  } else if (tabId === 'emojis') {
    searchInput.placeholder = 'Search emojis...';
    searchInput.classList.remove('hidden');
    searchInput.focus();
    renderEmojiCategories();
    renderEmojiGrid();
  } else if (tabId === 'settings') {
    searchInput.classList.add('hidden');
    loadAutostart();
  }
}

// Keyboard Navigation & Shortcuts
function handleKeyboard(e) {
  // Focus Search input on '/' if not already focused
  if (e.key === '/' && document.activeElement !== searchInput) {
    e.preventDefault();
    searchInput.focus();
    searchInput.select();
    return;
  }
  
  // Close on Escape
  if (e.key === 'Escape') {
    getCurrentWindow().hide();
    return;
  }
  
  // Tab Switch shortcuts: Ctrl + 1/2/3
  if ((e.ctrlKey || e.metaKey) && ['1', '2', '3'].includes(e.key)) {
    e.preventDefault();
    if (e.key === '1') switchTab('clipboard');
    if (e.key === '2') switchTab('emojis');
    if (e.key === '3') switchTab('settings');
    return;
  }
  
  // Handle list navigation in Clipboard History
  if (currentTab === 'clipboard' && filteredItems.length > 0) {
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
  emptyState = document.getElementById('empty-state');
  clearAllBtn = document.getElementById('clear-all-btn');
  autostartCheckbox = document.getElementById('autostart-checkbox');
  tabs = document.querySelectorAll('.tab-btn');
  tabContents = document.querySelectorAll('.tab-content');
  emojiGrid = document.getElementById('emoji-grid');
  emojiCategories = document.getElementById('emoji-categories');
  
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
  
  // Global keyboard shortcuts
  window.addEventListener('keydown', handleKeyboard);
  
  // Listen for backend updates
  listen('history-updated', () => {
    loadHistory();
  });

  listen('shortcut-registered', loadDesktopStatus);
  loadDesktopStatus();

  // This is the reliable hook to focus the search input on every popup
  listen('window-shown', () => {
    loadHistory();
    searchInput.focus();
    searchInput.select();
  });
  
  // The storage mode is fixed for the lifetime of the app.
  try {
    const persistent = await invoke('is_history_persistent');
    document.getElementById('storage-warning').classList.toggle('hidden', persistent);
  } catch (error) {
    console.error("Error checking clipboard storage:", error);
  }

  // Initial load
  loadHistory();
});
