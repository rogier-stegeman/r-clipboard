const day = 24 * 60 * 60 * 1000;
const cacheKey = 'release-check';
const autoKey = 'check-updates-daily';
const dismissedKey = 'dismissed-release';

export async function setupUpdates(popup) {
  const { invoke } = window.__TAURI__.core;
  const installed = await window.__TAURI__.app.getVersion();
  const automatic = document.getElementById('auto-updates');
  const checkButton = document.getElementById('check-updates');
  const status = document.getElementById('update-status');
  const notice = document.getElementById('update-notice');
  const message = document.getElementById('update-message');
  document.getElementById('installed-version').textContent = `r-clipboard v${installed}`;

  let cache = {};
  let dismissed;
  let checking = false;

  function render() {
    const update = cache.latest ? `Update available · v${cache.latest}` : '';
    message.textContent = update;
    notice.classList.toggle('hidden', !automatic.checked || !update || cache.latest === dismissed);
    checkButton.disabled = checking;
    status.textContent = checking ? 'Checking GitHub…'
      : cache.error || update || (cache.checkedAt ? 'You’re up to date.' : '');
  }

  function load() {
    try {
      automatic.checked = localStorage.getItem(autoKey) !== 'false';
      dismissed = localStorage.getItem(dismissedKey);
      const saved = JSON.parse(localStorage.getItem(cacheKey));
      cache = saved?.installed === installed ? saved : {};
    } catch {
      // Webview storage can be disabled. Keep this window's in-memory state.
    }
    render();
  }

  function save(key, value) {
    try {
      localStorage.setItem(key, value);
    } catch {
      // The control still works for the rest of this session.
    }
  }

  async function checkRelease(manual) {
    const age = Date.now() - cache.checkedAt;
    if (!manual && (!automatic.checked || (age >= 0 && age < day))) return;

    checking = true;
    render();
    try {
      const latest = await invoke('check_for_updates');
      cache = { installed, latest, checkedAt: Date.now() };
    } catch (error) {
      // Preserve a previously confirmed update if the network is down.
      cache = { ...cache, installed, error: String(error), checkedAt: Date.now() };
    } finally {
      checking = false;
      save(cacheKey, JSON.stringify(cache));
      render();
    }
  }

  function check(manual = false) {
    if (checking) return;
    // Windows can have a popup per display scale. Recheck the cache after
    // any request from another popup completes.
    if (!navigator.locks) return checkRelease(manual);
    return navigator.locks.request(cacheKey, () => {
      load();
      return checkRelease(manual);
    });
  }

  checkButton.addEventListener('click', () => check(true));
  automatic.addEventListener('change', () => {
    save(autoKey, automatic.checked);
    render();
    if (automatic.checked) check();
  });
  document.getElementById('dismiss-update').addEventListener('click', () => {
    dismissed = cache.latest;
    save(dismissedKey, dismissed);
    render();
  });
  document.querySelectorAll('[data-open-releases]').forEach(button => {
    button.addEventListener('click', async () => {
      try {
        await invoke('open_releases');
      } catch (error) {
        status.textContent = String(error);
        message.textContent = 'Could not open browser';
      }
    });
  });

  window.addEventListener('storage', event => {
    if ([cacheKey, autoKey, dismissedKey].includes(event.key)) load();
  });
  load();
  await popup.listen('window-shown', () => check());
  if (await popup.isVisible()) check();
}
